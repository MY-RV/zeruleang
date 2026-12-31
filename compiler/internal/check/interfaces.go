package check

import (
	"fmt"
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func (c *checker) interfaceSignatures(i *ir.Interface, d *syntax.InterfaceDecl) {
	if c.methods[i] == nil {
		c.methods[i] = map[string]*ir.Func{}
	}
	for _, m := range d.Methods {
		if c.methods[i][m.Name] != nil {
			c.errf(m.Pos, "duplicate method %s in %s", m.Name, i.Name)
			continue
		}
		if m.Receiver != "" {
			c.errf(m.Pos, "in an interface, write method(…) without a receiver type")
			continue
		}
		f := &ir.Func{Protocol: m.Protocol, Name: m.Name, Owner: i, Module: i.Module, Vis: i.Vis, Ret: ir.Void, Receiver: &ir.Var{Name: "this", Type: i, Mode: m.ReceiverMark, Param: true}}
		if m.Ret != nil {
			if c.borrowedResultType(m.Ret) {
				f.Ret = c.paramType(m.Ret)
			} else {
				f.Ret = c.resolveType(m.Ret)
			}
		}
		c.signature(f, m)
		if c.borrowedResultType(m.Ret) || implicitViewType(f.Ret) && !ir.IsMemoryInterface(i) {
			f.ReturnBorrow, f.CopyBorrowResult = ir.SignatureBorrow(f.Receiver, f.Params)
		} else if group := c.groupSyntax(m.Ret); group != nil && f.Ret.Kind() == ir.KGroup {
			fields := make([]*ir.BorrowResult, len(group.Fields))
			for i, field := range group.Fields {
				if c.borrowedResultType(field.Type) || implicitViewType(f.Ret.(*ir.Group).Types[i]) {
					fields[i], f.CopyBorrowResult = ir.SignatureBorrow(f.Receiver, f.Params)
				}
			}
			f.ReturnBorrow = groupReturn(fields)
		}
		if f.Protocol {
			c.protocolSignature(f, m.Pos)
		}
		i.Methods = append(i.Methods, f)
		c.methods[i][m.Name] = f
	}
}

type conformanceKey struct {
	concrete ir.Type
	contract *ir.Interface
}
type methodKey struct {
	owner ir.Type
	name  string
}

func (c *checker) conforms(st ir.Type, i *ir.Interface, p syntax.Pos, report bool) bool {
	if i == ir.UTF {
		if ir.IsText(st) {
			return true
		}
		if report {
			c.errf(p, "%s does not satisfy UTF; use text, utf16, or utf32", st)
		}
		return false
	}
	if i.Lockeable || i.LockArg != nil {
		if st == ir.LockType && i.LockArg == nil {
			i.LockKeys = true
			return true
		}
		if ir.HandleName(st) == "RefLock" {
			arg := st.(*ir.Struct).Args[0]
			if i.LockArg == nil || i.LockArg == arg {
				if arg.Kind() == ir.KExclusive {
					i.LockWrite = true
				} else {
					i.LockRead = true
				}
				return true
			}
		}
	}
	key := conformanceKey{st, i}
	if c.conformanceActive == nil {
		c.conformanceActive = map[conformanceKey]bool{}
	}
	if c.conformanceActive[key] {
		return false
	}
	c.conformanceActive[key] = true
	defer delete(c.conformanceActive, key)
	fail := func(s string, a ...any) bool {
		if report {
			c.errf(p, "%s does not satisfy %s: %s", st.String(), i, fmt.Sprintf(s, a...))
		}
		return false
	}
	if source, ok := st.(*ir.Interface); ok {
		if source != i {
			return fail("use the same contract or pass the concrete type")
		}
		return true
	}
	if tp, ok := st.(*ir.TypeParam); ok {
		for _, b := range tp.Constraints {
			if b.Interface == i {
				return true
			}
		}
		return fail("add %s to its constraints", i)
	}
	if i.Explicit {
		declared := false
		owner, ok := st.(*ir.Struct)
		if !ok {
			return fail("an explicit interface can only be declared on a struct")
		}
		for _, d := range owner.Interfaces {
			if d == i {
				declared = true
			}
		}
		if !declared {
			return fail("declare it on struct %s: %s", st.String(), i)
		}
	}
	var selected []*ir.Func
	for _, expected := range c.interfaceMethods(i) {
		base := st
		if owner, ok := st.(*ir.Struct); ok && owner.Base != nil {
			base = owner.Base
		}
		got := c.methods[base][expected.Name]
		if got != nil && got.ConditionalReceiver {
			got = nil
		}
		if got != nil && base != st {
			got = c.specializeOwner(got, st)
		}
		if got == nil {
			if ext := c.method(st, expected.Name, false); ext != nil && (ext.Extension || ext.ConditionalReceiver) {
				return fail("an extension does not make %s satisfy %s; declare the method alongside the type", st.String(), i)
			}
			return fail("missing method %s()", expected.Name)
		}
		if got.Associated || got.Receiver == nil {
			return fail("%s() needs an instance method", expected.Name)
		}
		if got.UnsafeLevel > expected.UnsafeLevel {
			if expected.UnsafeLevel == ir.UnsafeNone {
				return fail("%s() is marked unsafe; the contract needs a safe method", expected.Name)
			}
			return fail("%s() is marked unsafe %q; the contract allows up to level %q", expected.Name, got.UnsafeLevel, expected.UnsafeLevel)
		}
		if got.Receiver.Mode != expected.Receiver.Mode {
			if expected.Receiver.Mode == "" {
				return fail("%s() needs a borrowed receiver; remove the mark before the type", expected.Name)
			}
			return fail("%s() needs a receiver marked %s; put that mark before the type", expected.Name, expected.Receiver.Mode)
		}
		rank := map[string]int{"prv": -1, "loc": 0, "itn": 1, "pub": 2}
		minimum := i.Vis
		if i.Explicit && i.LockArg == nil {
			minimum = "loc"
		}
		if rank[got.Vis] < rank[minimum] {
			return fail("%s() has visibility %s; it needs at least %s", expected.Name, got.Vis, minimum)
		}
		if len(got.Params) != len(expected.Params) || got.Ret != expected.Ret || got.ReturnBorrow != nil && got.ReturnBorrow.Mutable {
			return fail("incompatible signature for %s(); check parameters and return type", expected.Name)
		}
		for n, param := range expected.Params {
			if got.Params[n].Type != param.Type || got.Params[n].Mode != param.Mode {
				return fail("incompatible signature for %s(); check parameters and marks", expected.Name)
			}
		}
		selected = append(selected, got)
		if got.Module != c.module {
			c.signatureVisible(got, p)
		}
	}
	if _, ok := st.(*ir.TypeParam); ok {
		return true
	}
	if !ir.IsMemoryInterface(i) {
		c.syncClone(st, p)
	}
	if instance, ok := st.(*ir.Struct); ok && instance.Base != nil {
		if c.genericConformance(instance, i, p) {
			return true
		}
	}
	for _, s := range i.Implementors {
		if s == st {
			for n, old := range i.MethodSets[st] {
				if n >= len(selected) || methodOrigin(old) != methodOrigin(selected[n]) {
					return fail("visible extensions select different implementations; use another contract")
				}
			}
			return true
		}
	}
	if i.MethodSets == nil {
		i.MethodSets = map[ir.Type][]*ir.Func{}
	}
	i.MethodSets[st] = selected
	i.Implementors = append(i.Implementors, st)
	return true
}

func (c *checker) interfaceExtension(owner ir.Type, name string) *ir.Func {
	key := methodKey{owner, name}
	if c.methodAmbiguities == nil {
		c.methodAmbiguities = map[methodKey]bool{}
	}
	delete(c.methodAmbiguities, key)
	var chosen *ir.Func
	for target, methods := range c.extensions {
		iface, ok := target.(*ir.Interface)
		if !ok || target == owner || methods[name] == nil {
			continue
		}
		candidate := methods[name]
		if len(candidate.ReceiverParams) != 0 {
			// El receptor de interfaz ya se resuelve como extensión directa.
			if _, direct := owner.(*ir.Interface); direct {
				continue
			}
			sub := map[*ir.TypeParam]ir.Type{}
			c.inferInterfaceArgs(iface, owner, sub)
			if len(sub) != len(candidate.ReceiverParams) {
				continue
			}
			candidate = c.specialize(candidate, sub)
			iface = candidate.Owner.(*ir.Interface)
		}
		if !c.conforms(owner, iface, syntax.Pos{}, false) {
			continue
		}
		if chosen != nil && chosen != candidate {
			c.methodAmbiguities[key] = true
			return nil
		}
		chosen = candidate
	}
	return chosen
}
func (c *checker) constraintMethod(tp *ir.TypeParam, iface *ir.Interface, name string) *ir.Func {
	for _, expected := range c.interfaceMethods(iface) {
		if expected.Name != name {
			continue
		}
		f := *expected
		f.Origin = expected
		f.Owner = tp
		f.Params = nil
		f.Receiver = &ir.Var{Name: "this", Type: tp, Mode: expected.Receiver.Mode, Param: true, Generic: true}
		for _, old := range expected.Params {
			p := *old
			p.Generic = old.Generic || p.Type.Kind() == ir.KTypeParam
			f.Params = append(f.Params, &p)
		}
		offset := 0
		for _, old := range c.slots[expected] {
			slot := old
			slot.vars = nil
			for range old.vars {
				slot.vars = append(slot.vars, f.Params[offset])
				offset++
			}
			c.slots[&f] = append(c.slots[&f], slot)
		}
		return &f
	}
	return nil
}

func methodOrigin(f *ir.Func) *ir.Func {
	if f.Origin != nil {
		return f.Origin
	}
	return f
}
