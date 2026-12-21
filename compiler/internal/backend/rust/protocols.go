package rust

import (
	"slices"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

func baseFunc(f *ir.Func) *ir.Func {
	if f.Origin != nil {
		return f.Origin
	}
	return f
}
func (e *emitter) funcName(f *ir.Func) string {
	if _, ok := f.Owner.(*ir.Iterator); ok {
		if f.Name == "[iterator]" {
			return "zr_iterator"
		}
		return "next"
	}
	if n := e.protocolNames[baseFunc(f)]; n != "" {
		return n
	}
	return e.symbolName(f)
}
func (e *emitter) genericParams(ps []*ir.TypeParam) string {
	if len(ps) == 0 {
		return ""
	}
	var xs []string
	for _, p := range ps {
		if p.Numeric {
			xs = append(xs, "const "+ident(p.Name)+": usize")
			continue
		}
		bounds := []string{"::std::clone::Clone", "'static"}
		if e.lentParams[p] {
			bounds = bounds[1:]
		}
		if e.exclusiveParams[p] {
			// &mut T no implementa Clone ni exige que el préstamo sea 'static.
			bounds = nil
		}
		if e.usesTasks {
			bounds = append(bounds, "Send", "Sync")
		}
		if e.sharedParams[p] {
			shared := "crate::zr_rt::SharedValue"
			if e.usesTasks {
				shared += "<Storage: Send + Sync>"
			}
			bounds = append(bounds, shared)
		}
		for _, c := range p.Constraints {
			if c.List != nil {
				continue
			}
			if c.Interface != nil {
				bounds = append(bounds, e.declarationName(c.Interface))
				continue
			}
			switch c.Name {
			case "Ordered":
				bounds = append(bounds, "::std::cmp::PartialOrd")
			case "Equatable":
				bounds = append(bounds, "::std::cmp::PartialEq")
			case "UTF":
				bound := "crate::" + e.textModule + "::Utf"
				if e.usesErasedUTF {
					bound += "<View: crate::" + e.textModule + "::ErasedSource> + crate::" + e.textModule + "::ErasedSource"
				}
				bounds = append(bounds, bound)
			case "Stringable":
				bounds = append(bounds, "::std::fmt::Display")
			case "Iterator":
				bounds = append(bounds, "crate::"+e.iteratorRuntime+"Next<Item = "+e.rustType(c.Elem, false)+">")
			case "Iterable":
				bounds = append(bounds, "crate::"+e.iteratorRuntime+"IterableTrait<"+e.rustType(c.Elem, false)+">")
			}
		}
		bounds = append(bounds, e.typeListBounds(p)...)
		name := ident(p.Name)
		if len(bounds) != 0 {
			name += ": " + strings.Join(bounds, " + ")
		}
		xs = append(xs, name)
	}
	return "<" + strings.Join(xs, ", ") + ">"
}
func (e *emitter) structType(st *ir.Struct) string {
	if ir.IsHandleType(st) {
		return e.handleType(st)
	}
	if ir.IsAtomic(st) {
		return "::zrrt::atomic::Atomic<" + e.rustType(st.Args[0], false) + ">"
	}
	if st.RustPath != "" {
		if st.RustPublic != "" {
			return nativePath(st.RustPublic)
		}
		return nativePath(st.RustPath)
	}
	base, args := st.Base, st.Args
	if base == nil {
		base = st
		for _, p := range st.TypeParams {
			args = append(args, p)
		}
	}
	name := e.declarationName(base)
	var xs []string
	if ir.ContainsExclusive(base) {
		lifetime := e.argLifetime
		if lifetime == "" {
			lifetime = "'_"
		}
		xs = append(xs, lifetime)
	}
	for _, a := range args {
		xs = append(xs, e.rustType(a, false))
	}
	if len(xs) > 0 {
		name += "<" + strings.Join(xs, ", ") + ">"
	}
	return name
}
func (e *emitter) ownerParams(t ir.Type) []*ir.TypeParam {
	if st, ok := t.(*ir.Struct); ok {
		if st.Base != nil {
			st = st.Base
		}
		return st.TypeParams
	}
	return nil
}
func (e *emitter) iteratorSupport() {
	n := e.iteratorRuntime
	bounds := ""
	if e.usesTasks {
		bounds = " + Send + Sync"
	}
	e.line("")
	e.line("pub(crate) trait %sNext: ::std::iter::Iterator {", n)
	e.line("    fn zr_step(&mut self) -> (Self::Item, bool);")
	e.line("}")
	e.line("trait %sCursor<T>: 'static%s {", n, bounds)
	e.line("    fn step_cursor(&mut self) -> (T, bool);")
	e.line("    fn copy_cursor(&self) -> ::std::boxed::Box<dyn %sCursor<T>>;", n)
	e.line("}")
	e.line("impl<T: 'static, I: %sNext<Item = T> + ::std::clone::Clone + 'static%s> %sCursor<T> for I {", n, bounds, n)
	e.line("    fn step_cursor(&mut self) -> (T, bool) { self.zr_step() }")
	e.line("    fn copy_cursor(&self) -> ::std::boxed::Box<dyn %sCursor<T>> { ::std::boxed::Box::new(self.clone()) }", n)
	e.line("}")
	e.line("pub(crate) struct %sIterator<T: 'static>(::std::boxed::Box<dyn %sCursor<T>>);", n, n)
	e.line("impl<T: 'static> ::std::clone::Clone for %sIterator<T> { fn clone(&self) -> Self { Self(self.0.copy_cursor()) } }", n)
	e.line("impl<T: 'static> ::std::iter::Iterator for %sIterator<T> {", n)
	e.line("    type Item = T;")
	e.line("    fn next(&mut self) -> ::std::option::Option<T> {")
	e.line("        let (value, done) = self.zr_step();")
	e.line("        if done { ::std::option::Option::None } else { ::std::option::Option::Some(value) }")
	e.line("    }")
	e.line("}")
	e.line("impl<T: 'static> %sNext for %sIterator<T> {", n, n)
	e.line("    fn zr_step(&mut self) -> (T, bool) { self.0.step_cursor() }")
	e.line("}")
	e.line("trait %sNativeCursor<T>: 'static%s {", n, bounds)
	e.line("    fn step_native(&mut self) -> ::std::option::Option<T>;")
	e.line("    fn copy_native(&self) -> ::std::boxed::Box<dyn %sNativeCursor<T>>;", n)
	e.line("}")
	e.line("impl<T: 'static, I: ::std::iter::Iterator<Item = T> + ::std::clone::Clone + 'static%s> %sNativeCursor<T> for I {", bounds, n)
	e.line("    fn step_native(&mut self) -> ::std::option::Option<T> { ::std::iter::Iterator::next(self) }")
	e.line("    fn copy_native(&self) -> ::std::boxed::Box<dyn %sNativeCursor<T>> { ::std::boxed::Box::new(self.clone()) }", n)
	e.line("}")
	e.line("pub(crate) struct %sTraversal<T: 'static>(::std::boxed::Box<dyn %sNativeCursor<T>>);", n, n)
	e.line("impl<T: 'static> ::std::clone::Clone for %sTraversal<T> { fn clone(&self) -> Self { Self(self.0.copy_native()) } }", n)
	e.line("impl<T: 'static> ::std::iter::Iterator for %sTraversal<T> {", n)
	e.line("    type Item = T;")
	e.line("    fn next(&mut self) -> ::std::option::Option<T> { self.0.step_native() }")
	e.line("}")
	e.line("pub(crate) trait %sIterableTrait<T: 'static> { fn zr_iterator(&self) -> %sTraversal<T>; }", n, n)
	e.line("pub(crate) struct %sIterable<T: 'static>(%s<dyn ::std::ops::Fn() -> %sTraversal<T>%s>);", n, e.iterablePointer(), n, bounds)
	e.line("impl<T: 'static> ::std::clone::Clone for %sIterable<T> { fn clone(&self) -> Self { Self(self.0.clone()) } }", n)
	e.line("impl<T: 'static> %sIterableTrait<T> for %sIterable<T> { fn zr_iterator(&self) -> %sTraversal<T> { (self.0)() } }", n, n, n)
	e.line("impl<T: ::std::clone::Clone + 'static%s> %sIterableTrait<T> for ::std::vec::Vec<T> { fn zr_iterator(&self) -> %sTraversal<T> { %sTraversal(::std::boxed::Box::new(self.clone().into_iter())) } }", bounds, n, n, n)
}
func (e *emitter) iterablePointer() string {
	if e.usesTasks {
		return "::std::sync::Arc"
	}
	return "::std::rc::Rc"
}

func usesIteratorStep(fn *ir.Func) bool {
	if fn.Name != "next" || fn.Origin != nil || fn.Module != nil {
		return false
	}
	switch t := fn.Owner.(type) {
	case *ir.Iterator:
		return !t.Iterable && !t.Traversal
	case *ir.TypeParam:
		return t.Has("Iterator")
	}
	return false
}

func (e *emitter) extension(f *ir.Func) {
	trait := e.extensions[f]
	ps := f.ReceiverParams
	if !f.ConditionalReceiver {
		ps = append(append([]*ir.TypeParam{}, e.ownerParams(f.Owner)...), ps...)
	}
	generic := e.genericParams(ps)
	var args []string
	for _, p := range ps {
		args = append(args, ident(p.Name))
	}
	applied := ""
	if len(args) > 0 {
		applied = "<" + strings.Join(args, ", ") + ">"
	}
	old := e.inTraitImpl
	e.inTraitImpl = true
	e.line("")
	e.line("pub(crate) trait %s%s {", trait, generic)
	e.ind++
	e.line("%s;", e.fnSignature(f))
	if clone := e.checkedClones[f]; clone != nil {
		e.line("%s;", e.fnSignature(clone))
	}
	e.ind--
	e.line("}")
	if iface, ok := f.Owner.(*ir.Interface); ok {
		target := e.fresh()
		bound := " + ?Sized"
		if f.Receiver.Mode == "*" {
			bound = ""
		}
		e.line("impl<%s: %s%s> %s for %s {", target, e.declarationName(iface), bound, trait, target)
	} else {
		e.line("impl%s %s%s for %s {", generic, trait, applied, e.rustType(f.Owner, false))
	}
	e.ind++
	e.fn(f)
	e.ind--
	e.line("}")
	e.inTraitImpl = old
}
func (e *emitter) extensionPath(f *ir.Func) string {
	f = baseFunc(f)
	name := e.extensions[f]
	if f.Module != e.current {
		prefix := "crate::"
		if m := e.modules[f.Module]; m != "" {
			prefix += m + "::"
		}
		name = prefix + name
	}
	return name
}
func (e *emitter) fnSignature(f *ir.Func) string {
	if ir.ContainsExclusive(f.Ret) {
		e.argLifetime = argLifetime
		defer func() { e.argLifetime = "" }()
	}
	var ps []string
	var ifaceBounds []string
	if f.Receiver != nil {
		switch {
		case f.Receiver.Type.Kind() == ir.KEnum && ir.IsCopy(f.Receiver.Type) && !f.Extension:
			if e.hoisted[f.Receiver] {
				ps = append(ps, "mut self")
			} else {
				ps = append(ps, "self")
			}
		case f.Receiver.Mode == "&":
			ps = append(ps, "&mut self")
		case f.Receiver.Mode == "*":
			mut := ""
			if f.Receiver.Reassigned || e.hoisted[f.Receiver] {
				mut = "mut "
			}
			ps = append(ps, mut+"self")
		default:
			ps = append(ps, "&self")
		}
	}
	for _, p := range f.Params {
		mut := ""
		if p.Reassigned && (p.Mode == "*" || ir.IsCopy(p.Type)) || p.Mode == "*" && e.hoisted[p] {
			mut = "mut "
		}
		typ := e.paramType(p)
		if _, ok := p.Type.(*ir.Function); ok && !p.Generic {
			typ = e.functionParamType(p, true)
		}
		if i, ok := p.Type.(*ir.Interface); ok && i != ir.UTF && !ir.IsMemoryInterface(i) && p.Mode != "*" {
			bound, t := e.interfaceGeneric(p)
			ifaceBounds = append(ifaceBounds, bound)
			typ = t
		}
		ps = append(ps, mut+ident(p.Name)+": "+typ)
	}
	generic := e.genericParams(f.TypeParams)
	if e.argLifetime != "" && (f.Extension || !ir.ContainsExclusive(f.Owner)) {
		generic = prependLifetimes(generic, []string{e.argLifetime})
	}
	ret := ""
	if f.Ret != ir.Void {
		ret = " -> " + e.rustType(f.Ret, false)
		if ft, ok := f.Ret.(*ir.Function); ok && f.ReturnsAwaitable {
			ret = " -> " + e.awaitableBox(ft, ft.Mode, f.ReturnsAwaitableSend, false)
		}
		borrow := f.CursorBorrow
		if f.MemoryBorrow != nil && !f.MemoryBorrow.SystemMemory {
			borrow = f.MemoryBorrow
		}
		if borrow != nil {
			lifetime := "'zr"
			if borrow.Static {
				lifetime = "'static"
			}
			if f.MemoryBorrow != nil {
				ret = " -> " + e.memoryType(f.Ret, lifetime)
			} else {
				ret = " -> " + e.cursorType(ir.LazyCursorElem(f.Ret), lifetime)
			}
			for _, source := range borrow.Sources {
				index := source
				if f.Receiver != nil {
					index++
				}
				if index >= 0 && index < len(ps) {
					if f.MemoryBorrow != nil && source >= 0 && f.Params[source].Mode == "*" {
						ps[index] = strings.Replace(ps[index], "'_", "'zr", 1)
					} else {
						ps[index] = strings.Replace(ps[index], "&", "&'zr ", 1)
					}
				}
			}
			if !borrow.Static || f.MemoryBorrow == nil {
				generic = prependLifetimes(generic, []string{"'zr"})
			}
		} else if f.ReturnBorrow != nil {
			ret, generic = e.viewSignature(f, ps, generic)
		}
	}
	vis := visibility(f.Vis)
	if e.inTraitImpl {
		vis = ""
	}
	if len(ifaceBounds) > 0 {
		if generic != "" {
			generic = strings.TrimSuffix(generic, ">") + ", " + strings.Join(ifaceBounds, ", ") + ">"
		} else {
			generic = "<" + strings.Join(ifaceBounds, ", ") + ">"
		}
	}
	name := e.funcName(f)
	if f.Name == "main" && f.Owner == nil && f.Module == e.root && e.usesRuntime {
		name = "zr_main"
	}
	if ir.FuncWaits(f) {
		vis += "async "
	}
	return vis + "fn " + name + generic + "(" + strings.Join(ps, ", ") + ")" + ret + e.methodBounds(f)
}
func (e *emitter) traitProtocols(owner ir.Type, fs []*ir.Func) {
	methods := map[string]*ir.Func{}
	for _, f := range fs {
		if f.Owner == owner && !f.Extension {
			methods[f.Name] = f
		}
	}
	params := e.genericParams(e.ownerParams(owner))
	typ := e.rustType(owner, false)
	impl := func(trait string) { e.line(""); e.line("impl%s %s for %s {", params, trait, typ); e.ind++ }
	end := func() { e.ind--; e.line("}") }
	if f := methods["[text]"]; f != nil && !ir.FuncWaits(f) {
		impl("::std::fmt::Display")
		e.line("fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { write!(f, \"{}\", self.%s()) }", e.funcName(f))
		end()
	}
	eq, lt := methods["[==]"], methods["[<]"]
	_, enum := owner.(*ir.Enum)
	if eq != nil || lt != nil && !enum {
		impl("::std::cmp::PartialEq")
		if eq != nil {
			e.line("fn eq(&self, other: &Self) -> bool { self.%s(%s) }", e.funcName(eq), e.comparisonArg(eq))
		} else {
			e.line("fn eq(&self, other: &Self) -> bool { !self.%s(%s) && !other.%s(self) }", e.funcName(lt), e.comparisonArg(lt), e.funcName(lt))
		}
		end()
	}
	if lt != nil {
		impl("::std::cmp::PartialOrd")
		e.line("fn partial_cmp(&self, other: &Self) -> ::std::option::Option<::std::cmp::Ordering> {")
		e.ind++
		e.line("if self.%s(%s) { ::std::option::Option::Some(::std::cmp::Ordering::Less) }", e.funcName(lt), e.comparisonArg(lt))
		e.line("else if other.%s(%s) { ::std::option::Option::Some(::std::cmp::Ordering::Greater) }", e.funcName(lt), strings.ReplaceAll(e.comparisonArg(lt), "other", "self"))
		e.line("else { ::std::option::Option::Some(::std::cmp::Ordering::Equal) }")
		e.ind--
		e.line("}")
		e.line("fn lt(&self, other: &Self) -> bool { self.%s(%s) }", e.funcName(lt), e.comparisonArg(lt))
		e.line("fn gt(&self, other: &Self) -> bool { other.%s(%s) }", e.funcName(lt), strings.ReplaceAll(e.comparisonArg(lt), "other", "self"))
		e.line("fn le(&self, other: &Self) -> bool { !other.%s(%s) }", e.funcName(lt), strings.ReplaceAll(e.comparisonArg(lt), "other", "self"))
		e.line("fn ge(&self, other: &Self) -> bool { !self.%s(%s) }", e.funcName(lt), e.comparisonArg(lt))
		end()
	}
	traits := map[string]string{"[+]": "Add", "[-]": "Sub", "[*]": "Mul", "[/]": "Div", "[%]": "Rem"}
	// Preserve source order for deterministic output.
	for _, f := range fs {
		trait := traits[f.Name]
		if f.Owner != owner || trait == "" || f.Extension || len(f.Params) != 1 {
			continue
		}
		rhs := e.rustType(f.Params[0].Type, false)
		impl("::std::ops::" + trait + "<" + rhs + ">")
		e.line("type Output = %s;", e.rustType(f.Ret, false))
		e.line("fn %s(self, mut other: %s) -> Self::Output { self.%s(%s) }", strings.ToLower(trait), rhs, e.funcName(f), e.rawArgument("other", f.Params[0]))
		end()
	}
	for _, pair := range [][3]string{{"[-u]", "Neg", "neg"}, {"[!]", "Not", "not"}} {
		if f := methods[pair[0]]; f != nil {
			impl("::std::ops::" + pair[1])
			e.line("type Output = %s;", e.rustType(f.Ret, false))
			e.line("fn %s(self) -> Self::Output { self.%s() }", pair[2], e.funcName(f))
			end()
		}
	}
	if f := methods["[dispose]"]; f != nil && !f.ExplicitCleanupOnly {
		impl("::std::ops::Drop")
		var checks []string
		if st, ok := owner.(*ir.Struct); ok {
			if e.splitDisposable(st) {
				checks = append(checks, "self."+e.sharedNames[structBase(st)][3]+".is_some()")
			}
			if fields := e.completeFields(st, "self"); fields != "" {
				checks = append(checks, fields)
			}
		}
		if len(checks) > 0 {
			e.line("fn drop(&mut self) { if %s { self.%s(); } }", strings.Join(checks, " && "), e.funcName(f))
		} else {
			e.line("fn drop(&mut self) { self.%s(); }", e.funcName(f))
		}
		end()
	}
	next := methods["next"]
	if elem := ir.NextElement(next); elem != nil {
		impl("::std::iter::Iterator")
		e.line("type Item = %s;", e.rustType(elem, false))
		e.line("fn next(&mut self) -> ::std::option::Option<Self::Item> {")
		e.ind++
		e.line("let (value, done) = crate::%sNext::zr_step(self);", e.iteratorRuntime)
		e.line("if done { %s } else { %s(value) }", e.none, e.some)
		e.ind--
		e.line("}")
		end()
		impl("crate::" + e.iteratorRuntime + "Next")
		recv := "self"
		if enum && ir.IsCopy(owner) {
			recv = "*self"
		}
		e.line("fn zr_step(&mut self) -> (Self::Item, bool) { <%s>::%s(%s) }", typ, e.funcName(next), recv)
		end()
	}
	if f := methods["[iterator]"]; f != nil && ir.LazyCursorElem(f.Ret) == nil {
		elem := iteratorElement(f.Ret)
		if elem != nil {
			impl("crate::" + e.iteratorRuntime + "IterableTrait<" + e.rustType(elem, false) + ">")
			code := "crate::" + e.iteratorRuntime + "Traversal(::std::boxed::Box::new(self." + e.funcName(f) + "()))"
			e.line("fn zr_iterator(&self) -> crate::%sTraversal<%s> { %s }", e.iteratorRuntime, e.rustType(elem, false), code)
			end()
			life := "<'a>"
			if params != "" {
				life = "<'a, " + params[1:]
			}
			e.line("impl%s ::std::iter::IntoIterator for &'a %s {", life, typ)
			e.ind++
			e.line("type Item = %s;", e.rustType(elem, false))
			e.line("type IntoIter = crate::%sTraversal<Self::Item>;", e.iteratorRuntime)
			e.line("fn into_iter(self) -> Self::IntoIter { %s }", code)
			e.ind--
			e.line("}")
		}
	}
}
func iteratorElement(t ir.Type) ir.Type {
	if t, ok := t.(*ir.Iterator); ok {
		return t.Elem
	}
	if t, ok := t.(*ir.Array); ok {
		return t.Elem
	}
	if st, ok := t.(*ir.Struct); ok {
		return st.IteratorElem
	}
	return nil
}
func (e *emitter) rawArgument(value string, p *ir.Var) string {
	if p.Mode == "*" || ir.IsCopy(p.Type) && p.Type.Kind() != ir.KStruct && !p.Generic {
		return value
	}
	if p.Mode == "&" {
		return "&mut " + value
	}
	return "&" + value
}
func (e *emitter) protocolBinary(x *ir.Binary, c ctx) string {
	if x.Op == "==" || x.Op == "!=" {
		left, lok := x.X.(*ir.SharedAccess)
		right, rok := x.Y.(*ir.SharedAccess)
		// The keys may alias at runtime even if they differ in the IR.
		if lok && rok && left.Type() == right.Type() && slices.Equal(left.Fields, right.Fields) {
			lr, lok := left.Key.Type().(*ir.Ref)
			rr, rok := right.Key.Type().(*ir.Ref)
			if lok && rok && lr.Elem == rr.Elem {
				return e.sharedEquality(x, left, right, c)
			}
		}
	}
	return e.protocolBinaryDirect(x, c)
}

// Aliased keys compare through the protocol while borrowing their storage once.
func (e *emitter) sharedEquality(x *ir.Binary, left, right *ir.SharedAccess, c ctx) string {
	leftHeld, hasLeft := e.sharedHeld(left)
	rightHeld, hasRight := e.sharedHeld(right)
	lk := &ir.Var{Name: e.fresh("eq_key"), Type: left.Key.Type()}
	rk := &ir.Var{Name: e.fresh("eq_key"), Type: right.Key.Type()}
	code := "{ let " + lk.Name + " = (" + e.expr(left.Key, natural) + ").clone(); "
	code += "let " + rk.Name + " = (" + e.expr(right.Key, natural) + ").clone(); "
	l, r := *left, *right
	l.Key, r.Key = &ir.VarRef{Var: lk}, &ir.VarRef{Var: rk}
	comparison := *x
	comparison.X, comparison.Y = &l, &r
	old := e.sharedLocks
	defer func() { e.sharedLocks = old }()

	code += "if ::std::sync::Arc::ptr_eq(&" + lk.Name + ".inner, &" + rk.Name + ".inner) { "
	place := leftHeld
	if !hasLeft {
		place = rightHeld
		if !hasRight {
			guard := e.fresh("eq_guard")
			code += "let " + guard + " = " + e.sharedAcquire(&l) + "; "
			place = "(*" + guard + ")"
		}
	}
	view := e.fresh("eq_view")
	code += "let " + view + " = &(" + place + "); "
	e.sharedLocks = append(append([]sharedGuard{}, old...), sharedGuard{&l, view}, sharedGuard{&r, view})
	code += e.protocolBinaryDirect(&comparison, c)
	code += " } else { "

	e.sharedLocks = append([]sharedGuard{}, old...)
	if hasLeft {
		view := e.fresh("eq_view")
		code += "let " + view + " = &(" + leftHeld + "); "
		e.sharedLocks = append(e.sharedLocks, sharedGuard{&l, view})
	}
	if hasRight {
		view := e.fresh("eq_view")
		code += "let " + view + " = &(" + rightHeld + "); "
		e.sharedLocks = append(e.sharedLocks, sharedGuard{&r, view})
	}
	code += e.protocolBinaryDirect(&comparison, c)
	return code + " } }"
}

func (e *emitter) protocolBinaryDirect(x *ir.Binary, c ctx) string {
	l, r := e.temp(), e.temp()
	fn := x.Protocol
	// Borrow syntax operands once in source order, before choosing the receiver.
	code := "{ let " + l + " = &" + e.postfixBase(x.X) + "; "
	param := fn.Params[0]
	actual := r
	if param.Mode == "*" {
		code += "let " + r + " = " + e.expr(x.Y, owned) + "; "
	} else if param.Mode == "&" && (!ir.IsCopy(param.Type) || param.Type.Kind() == ir.KStruct || param.Generic) {
		code += "let " + r + " = &mut " + e.place(x.Y) + "; "
	} else {
		code += "let " + r + " = &" + e.postfixBase(x.Y) + "; "
		if ir.IsCopy(param.Type) && param.Type.Kind() != ir.KStruct && !param.Generic {
			actual = "*" + r
		}
	}
	recv, arg := l, r
	if x.Op == ">" || x.Op == "<=" {
		recv, arg = r, l
		actual = arg
	}

	value := recv + "." + e.funcName(fn) + "(" + actual + ")"
	if x.Op == "!=" || x.Op == "<=" || x.Op == ">=" {
		value = "!" + value
	}
	code += value + " }"
	if x.Type() == ir.String {
		return adapt(code, c, false)
	}
	if c == view && ir.IsOwned(x.Type()) {
		return "&(" + code + ")"
	}
	return code
}
func (e *emitter) protocolAssign(target ir.Expr, fn *ir.Func, value ir.Expr) {
	indices, place := e.placeCode(target)
	rhs, result := e.temp(), e.temp()
	e.line("{ %slet %s = %s; let %s = (%s).%s(%s); %s = %s; }", indices, rhs, e.argument(value, fn.Params[0]), result, place, e.funcName(fn), rhs, place, result)
}

func (e *emitter) iteratorValue(x *ir.IteratorValue, c ctx) string {
	n := "crate::" + e.iteratorRuntime
	value := e.expr(x.X, owned)
	code := ""
	if x.T.Iterable {
		v := e.temp()
		code = "{ let " + v + " = " + value + "; " + n + "Iterable(" + e.iterablePointer() + "::new(move || " + n + "IterableTrait::zr_iterator(&" + v + "))) }"
	} else {
		code = n + "Iterator(::std::boxed::Box::new(" + value + "))"
	}
	if c == view {
		return "&(" + code + ")"
	}
	return code
}

func (e *emitter) comparisonArg(f *ir.Func) string {
	p := f.Params[0]
	if ir.IsCopy(p.Type) && p.Type.Kind() != ir.KStruct && !p.Generic {
		return "*other"
	}
	return "other"
}
