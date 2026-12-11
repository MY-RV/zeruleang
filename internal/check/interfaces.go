package check

import (
	"fmt"
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func substituteSelf(t, self ir.Type) ir.Type {
	if t == ir.Self {
		return self
	}
	switch t := t.(type) {
	case *ir.Yield:
		return ir.YieldOf(substituteSelf(t.Elem, self))
	case *ir.Async:
		return ir.AsyncOf(substituteSelf(t.Elem, self))
	case *ir.Function:
		ps := make([]*ir.Var, len(t.Params))
		for i, p := range t.Params {
			q := *p
			q.Type = substituteSelf(p.Type, self)
			ps[i] = &q
		}
		return ir.FunctionOf(ps, substituteSelf(t.Ret, self), t.Mode)
	case *ir.Array:
		return ir.ArrayOf(substituteSelf(t.Elem, self))
	case *ir.Optional:
		return ir.OptionalOf(substituteSelf(t.Elem, self))
	case *ir.Group:
		ts := make([]ir.Type, len(t.Types))
		for n, e := range t.Types {
			ts[n] = substituteSelf(e, self)
		}
		return ir.GroupOf(t.Names, ts)
	case *ir.Tuple:
		ts := []ir.Type{}
		for _, e := range t.Elems {
			ts = append(ts, substituteSelf(e, self))
		}
		return ir.TupleOf(ts...)
	}
	return t
}
func (c *checker) interfaceSignatures(i *ir.Interface, d *syntax.InterfaceDecl) {
	c.allowSelf = true
	defer func() { c.allowSelf = false }()
	if c.methods[i] == nil {
		c.methods[i] = map[string]*ir.Func{}
	}
	for _, m := range d.Methods {
		if c.methods[i][m.Name] != nil {
			c.errf(m.Pos, "método %s repetido en %s", m.Name, i.Name)
			continue
		}
		if m.Receiver != "" {
			c.errf(m.Pos, "en una interface escribe método(…), sin tipo receptor")
			continue
		}
		f := &ir.Func{Protocol: m.Protocol, Name: m.Name, Owner: i, Module: i.Module, Vis: i.Vis, Ret: ir.Void, Receiver: &ir.Var{Name: "this", Type: i, Param: true}}
		if m.Ret != nil {
			f.Ret = c.resolveType(m.Ret)
		}
		c.signature(f, m)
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
			c.errf(p, "%s no cumple UTF; usa text, utf16 o utf32", st)
		}
		return false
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
			c.errf(p, "%s no cumple %s: %s", st.String(), i.Name, fmt.Sprintf(s, a...))
		}
		return false
	}
	if source, ok := st.(*ir.Interface); ok {
		if source != i {
			return fail("usa el mismo contrato o pasa el tipo concreto")
		}
		for _, f := range i.Methods {
			if methodSelf(f) {
				return fail("todavía no: una interface dinámica con Self como tipo genérico; pasa el tipo concreto")
			}
		}
		return true
	}
	if tp, ok := st.(*ir.TypeParam); ok {
		for _, b := range tp.Constraints {
			if b.Interface == i {
				return true
			}
		}
		return fail("agrega %s a sus constraints", i.Name)
	}
	if i.Explicit {
		declared := false
		owner, ok := st.(*ir.Struct)
		if !ok {
			return fail("una interface explícita solo se declara en un struct")
		}
		for _, d := range owner.Interfaces {
			if d == i {
				declared = true
			}
		}
		if !declared {
			return fail("declárala en struct %s: %s", st.String(), i.Name)
		}
	}
	var selected []*ir.Func
	for _, expected := range i.Methods {
		base := st
		if owner, ok := st.(*ir.Struct); ok && owner.Base != nil {
			base = owner.Base
		}
		got := c.methods[base][expected.Name]
		if got != nil && base != st {
			got = c.specializeOwner(got, st)
		}
		if got == nil {
			if ext := c.method(st, expected.Name, false); ext != nil && ext.Extension {
				return fail("una extensión no hace que %s cumpla %s: declara el método junto al tipo", st.String(), i.Name)
			}
			return fail("falta el método %s()", expected.Name)
		}
		if got.Associated || got.Receiver == nil {
			return fail("%s() necesita un método de instancia", expected.Name)
		}
		if got.Receiver.Mode != "" {
			return fail("%s() necesita receptor prestado", expected.Name)
		}
		rank := map[string]int{"prv": -1, "loc": 0, "itn": 1, "pub": 2}
		if got.Vis == "prv" || rank[got.Vis] < rank[i.Vis] {
			return fail("%s() tiene visibilidad %s; necesita al menos %s", expected.Name, got.Vis, i.Vis)
		}
		if len(got.Params) != len(expected.Params) || got.Ret != substituteSelf(expected.Ret, selfType(st)) {
			return fail("firma incompatible de %s(); revisa parámetros y retorno", expected.Name)
		}
		for n, param := range expected.Params {
			if got.Params[n].Type != substituteSelf(param.Type, selfType(st)) || got.Params[n].Mode != param.Mode {
				return fail("firma incompatible de %s(); revisa parámetros y marcas", expected.Name)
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
	if instance, ok := st.(*ir.Struct); ok && instance.Base != nil {
		if c.conforms(instance.Base, i, p, false) {
			return true
		}
	}
	for _, s := range i.Implementors {
		if s == st {
			for n, old := range i.MethodSets[st] {
				if n >= len(selected) || methodOrigin(old) != methodOrigin(selected[n]) {
					return fail("las extensiones visibles eligen implementaciones distintas; usa otro contrato")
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
		if !c.conforms(owner, iface, syntax.Pos{}, false) {
			continue
		}
		if chosen != nil && chosen != methods[name] {
			c.methodAmbiguities[key] = true
			return nil
		}
		chosen = methods[name]
	}
	return chosen
}
func staticInterface(x ir.Expr) bool {
	if _, ok := x.(*ir.InterfaceValue); ok {
		return true
	}
	if r, ok := x.(*ir.VarRef); ok {
		return r.Var.Param && r.Var.Mode == ""
	}
	return false
}

func methodSelf(f *ir.Func) bool {
	if ir.HasSelf(f.Ret) {
		return true
	}
	for _, p := range f.Params {
		if ir.HasSelf(p.Type) {
			return true
		}
	}
	return false
}
func (c *checker) requireConcrete(v *ir.Var) {
	if v == nil || c.fn == nil {
		return
	}
	for n, p := range c.fn.Params {
		if p == v {
			if c.fn.StaticSelf == nil {
				c.fn.StaticSelf = map[int]bool{}
			}
			if !c.fn.StaticSelf[n] {
				c.fn.StaticSelf[n] = true
				c.concreteChanged = true
			}
		}
	}
}

// selfArgument preserves the concrete receiver type instead of erasing it into
// interface storage while building a container requested by a Self signature.
func (c *checker) selfArgument(e syntax.Expr, want ir.Type, recv ir.Expr) ir.Expr {
	if want == ir.Self {
		x := c.expr(e, recv.Type())
		c.assignable(x, recv.Type(), e.ExprPos())
		source := x
		for {
			clone, ok := source.(*ir.Clone)
			if !ok {
				break
			}
			source = clone.X
		}
		v, path := place(source)
		rv, rpath := place(recv)
		if v == nil || v != rv || path != rpath {
			c.errf(e.ExprPos(), "Self exige el mismo tipo concreto; usa el mismo receptor o clone del receptor")
			return bad
		}
		i, ok := recv.Type().(*ir.Interface)
		if !ok {
			return bad
		}
		return &ir.SelfArgument{X: x, Interface: i}
	}
	switch want := want.(type) {
	case *ir.Optional:
		if _, ok := unparen(e).(*syntax.NilLit); ok {
			return &ir.Nil{T: want}
		}
		return &ir.Some{X: c.selfArgument(e, want.Elem, recv)}
	case *ir.Array:
		if a, ok := unparen(e).(*syntax.ArrayLit); ok {
			out := &ir.ArrayLit{T: want}
			for _, e := range a.Elems {
				out.Elems = append(out.Elems, c.selfArgument(e, want.Elem, recv))
			}
			return out
		}
	case *ir.Tuple:
		if tuple, ok := unparen(e).(*syntax.TupleExpr); ok && len(tuple.Elems) == len(want.Elems) {
			out := &ir.TupleValue{}
			for n, e := range tuple.Elems {
				out.Elems = append(out.Elems, c.selfArgument(e, want.Elems[n], recv))
			}
			return out
		}
	default:
		x := c.expr(e, want)
		c.assignable(x, want, e.ExprPos())
		return c.consumeCall(x, "el argumento", e.ExprPos())
	}
	c.errf(e.ExprPos(), "todavía no: contenedores Self sin prueba del tipo concreto; usa un literal con el mismo receptor")
	return bad
}

func (c *checker) constraintMethod(tp *ir.TypeParam, iface *ir.Interface, name string) *ir.Func {
	for _, expected := range iface.Methods {
		if expected.Name != name {
			continue
		}
		f := *expected
		f.Origin = expected
		f.Owner = tp
		f.Ret = substituteSelf(expected.Ret, tp)
		f.Params = nil
		f.Receiver = &ir.Var{Name: "this", Type: tp, Param: true, Generic: true}
		for _, old := range expected.Params {
			p := *old
			p.Type = substituteSelf(p.Type, tp)
			_, p.Generic = p.Type.(*ir.TypeParam)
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
			if slot.group != nil {
				slot.group = substituteSelf(slot.group, tp).(*ir.Group)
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
