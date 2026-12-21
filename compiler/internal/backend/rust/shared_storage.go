package rust

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"strings"
)

func structBase(st *ir.Struct) *ir.Struct {
	if st.Base != nil {
		return st.Base
	}
	return st
}
func (e *plan) splitDisposable(st *ir.Struct) bool {
	return e.sharedStructs[structBase(st)] && structBase(st).Protocols["[dispose]"] != nil
}
func (e *emitter) sharedStructName(st *ir.Struct, index int) string {
	base := structBase(st)
	name := e.sharedNames[base][index]
	if base.Module != e.current {
		name = "crate::" + e.modules[base.Module] + "::" + name
		name = strings.ReplaceAll(name, "::::", "::")
	}
	args := st.Args
	if st.Base == nil {
		for _, p := range st.TypeParams {
			args = append(args, p)
		}
	}
	var names []string
	for _, p := range args {
		names = append(names, e.rustType(p, false))
	}
	if len(names) > 0 {
		name += "<" + strings.Join(names, ", ") + ">"
	}
	return name
}
func rustCtor(name string) string { return strings.Replace(name, "<", "::<", 1) }
func (e *emitter) sharedStructLiteral(st *ir.Struct, fields string) string {
	if e.splitDisposable(st) {
		return rustCtor(e.structType(st)) + " { " + e.sharedNames[structBase(st)][3] + ": ::std::option::Option::Some(" + rustCtor(e.sharedStructName(st, 2)) + " { " + fields + " }) }"
	}
	return rustCtor(e.structType(st)) + " { " + fields + " }"
}
func (e *emitter) sharedStructDeclaration(st *ir.Struct, derive string) {
	name, typ := e.declarationName(st), e.structType(st)
	generic := e.genericParams(st.TypeParams)
	backing := e.sharedStructName(st, 2)
	if ir.IsCloneable(st) {
		e.line("#[derive(%s)]", derive)
	}
	e.line("%sstruct %s%s { pub(crate) %s: ::std::option::Option<%s> }", visibility(st.Vis), name, generic, e.sharedNames[st][3], backing)
	e.line("impl%s ::std::ops::Deref for %s {", generic, typ)
	e.line("    type Target = %s;", backing)
	e.line("    fn deref(&self) -> &Self::Target { self.%s.as_ref().unwrap() }", e.sharedNames[st][3])
	e.line("}")
	e.line("impl%s ::std::ops::DerefMut for %s {", generic, typ)
	e.line("    fn deref_mut(&mut self) -> &mut Self::Target { self.%s.as_mut().unwrap() }", e.sharedNames[st][3])
	e.line("}")
	if ir.IsCloneable(st) {
		e.line("#[derive(%s)]", derive)
	}
	vis := visibility(st.Vis)
	if vis == "" {
		vis = "pub(crate) "
	}
	e.line("%sstruct %s%s {", vis, e.sharedNames[st][2], generic)
	e.ind++
	for _, f := range st.Fields {
		e.line("%s%s: %s,", visibility(f.Vis), ident(f.Name), e.fieldType(st, f))
	}
	e.ind--
	e.line("}")
}
func (e *emitter) sharedStructStorage(st *ir.Struct) {
	if !e.sharedStructs[structBase(st)] {
		return
	}
	if len(st.Fields) == 0 {
		e.sharedLeaf(e.structType(st), e.genericParams(st.TypeParams))
		return
	}
	n := e.sharedNames[st]
	typ, generic := e.structType(st), e.genericParams(st.TypeParams)
	storage, held := e.sharedStructName(st, 0), e.sharedStructName(st, 1)
	heldLifetime := strings.Replace(held, "<", "<'a, ", 1)
	if !strings.Contains(held, "<") {
		heldLifetime += "<'a>"
	}
	heldGeneric := strings.Replace(generic, "<", "<'a, ", 1)
	if generic == "" {
		heldGeneric = "<'a>"
	}
	e.line("pub(crate) struct %s%s {", n[0], generic)
	e.ind++
	for _, f := range st.Fields {
		e.line("pub(crate) %s: <%s as crate::zr_rt::SharedValue>::Storage,", ident(f.Name), e.rustType(f.Type, false))
	}
	e.ind--
	e.line("}")
	e.line("pub(crate) struct %s%s {", n[1], heldGeneric)
	e.ind++
	for _, f := range st.Fields {
		e.line("%s: <<%s as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::Held<'a>,", ident(f.Name), e.rustType(f.Type, false))
	}
	e.ind--
	e.line("}")
	e.line("impl%s crate::zr_rt::SharedValue for %s { type Storage = %s; }", generic, typ, storage)
	e.line("impl%s crate::zr_rt::Storage for %s {", generic, storage)
	e.ind++
	e.line("type Value = %s;", typ)
	e.line("type Held<'a> = %s where Self: 'a;", heldLifetime)
	var counts []string
	for _, f := range st.Fields {
		counts = append(counts, "<<"+e.rustType(f.Type, false)+" as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::PIECES")
	}
	e.line("const PIECES: usize = %s;", strings.Join(counts, " + "))
	e.line("fn new_at(mut value: Self::Value, next: &mut usize) -> Self {")
	e.ind++
	pattern := typ
	if e.splitDisposable(st) {
		pattern = e.sharedStructName(st, 2)
		e.line("let value = value.%s.take().unwrap();", e.sharedNames[st][3])
	}
	var fields []string
	for _, f := range st.Fields {
		fields = append(fields, ident(f.Name))
	}
	e.line("let %s { %s } = value;", rustCtor(pattern), strings.Join(fields, ", "))
	e.line("Self {")
	e.ind++
	for _, f := range st.Fields {
		name := ident(f.Name)
		value := name
		if e.movableField(st, f) {
			value += ".unwrap()"
		}
		e.line("%s: crate::zr_rt::Storage::new_at(%s, next),", name, value)
	}
	e.ind--
	e.line("}")
	e.ind--
	e.line("}")
	e.line("fn into_value(self) -> Self::Value {")
	e.ind++
	fields = nil
	for _, f := range st.Fields {
		name := ident(f.Name)
		fields = append(fields, name+": "+e.fieldValue(st, f, "crate::zr_rt::Storage::into_value(self."+name+")"))
	}
	e.line("%s", e.sharedStructLiteral(st, strings.Join(fields, ", ")))
	e.ind--
	e.line("}")
	e.line("fn first_id(&self) -> usize { crate::zr_rt::Storage::first_id(&self.%s) }", ident(st.Fields[0].Name))
	e.line("fn lock(&self, name: &'static str, explicit: bool) -> ::std::result::Result<Self::Held<'_>, ::std::string::String> {")
	e.ind++
	e.line("::std::result::Result::Ok(%s {", n[1])
	e.ind++
	for _, f := range st.Fields {
		e.line("%s: crate::zr_rt::Storage::lock(&self.%s, name, explicit)?,", ident(f.Name), ident(f.Name))
	}
	e.ind--
	e.line("})")
	e.ind--
	e.line("}")
	e.ind--
	e.line("}")
	e.line("impl%s crate::zr_rt::Held for %s {", heldGeneric, heldLifetime)
	e.ind++
	e.line("type Value = %s;", typ)
	e.line("fn take(&mut self) -> Self::Value {")
	e.ind++
	fields = nil
	for _, f := range st.Fields {
		name := ident(f.Name)
		fields = append(fields, name+": "+e.fieldValue(st, f, "crate::zr_rt::Held::take(&mut self."+name+")"))
	}
	e.line("%s", e.sharedStructLiteral(st, strings.Join(fields, ", ")))
	e.ind--
	e.line("}")
	e.line("fn put(&mut self, mut value: Self::Value) {")
	e.ind++
	if e.splitDisposable(st) {
		e.line("let value = value.%s.take().unwrap();", e.sharedNames[st][3])
	}
	fields = nil
	for _, f := range st.Fields {
		fields = append(fields, ident(f.Name))
	}
	e.line("let %s { %s } = value;", rustCtor(pattern), strings.Join(fields, ", "))
	for _, f := range st.Fields {
		name := ident(f.Name)
		value := name
		if e.movableField(st, f) {
			value += ".unwrap()"
		}
		e.line("crate::zr_rt::Held::put(&mut self.%s, %s);", name, value)
	}
	e.ind--
	e.line("}")
	e.ind--
	e.line("}")
}
func (e *emitter) sharedLeaf(typ, generic string) {
	if e.usesRefs {
		e.line("impl%s crate::zr_rt::SharedValue for %s { type Storage = crate::zr_rt::Leaf<Self>; }", generic, typ)
	}
}

// Only types that actually back a ref need a split representation. Propagate
// the corresponding generic obligations through instantiations and calls;
// unrelated structs and generic code retain their ordinary representation.
func (e *plan) planShared(types map[ir.Type]bool, calls []*ir.Func) {
	e.sharedStructs = map[*ir.Struct]bool{}
	e.sharedParams = map[*ir.TypeParam]bool{}
	if !e.usesRefs {
		return
	}
	changed := false
	var require func(ir.Type)
	require = func(t ir.Type) {
		switch t := t.(type) {
		case *ir.TypeParam:
			if !e.sharedParams[t] {
				e.sharedParams[t] = true
				changed = true
			}
		case *ir.Ref:
			require(t.Elem)
		case *ir.Struct:
			base := structBase(t)
			if !e.sharedStructs[base] {
				e.sharedStructs[base] = true
				changed = true
				for _, f := range base.Fields {
					require(f.Type)
				}
			}
			for i, arg := range t.Args {
				if i < len(base.TypeParams) && e.sharedParams[base.TypeParams[i]] {
					require(arg)
				}
			}
		}
	}
	for t := range types {
		if r, ok := t.(*ir.Ref); ok {
			require(r.Elem)
		}
	}
	for changed {
		changed = false
		for t := range types {
			if st, ok := t.(*ir.Struct); ok {
				base := structBase(st)
				for i, arg := range st.Args {
					if i < len(base.TypeParams) && e.sharedParams[base.TypeParams[i]] {
						require(arg)
					}
				}
			}
		}
		for _, fn := range calls {
			base := baseFunc(fn)
			for i, arg := range fn.TypeArgs {
				if i < len(base.TypeParams) && e.sharedParams[base.TypeParams[i]] {
					require(arg)
				}
			}
		}
	}
}

func (e *emitter) disposableView(x ir.Expr) (string, bool) {
	for parent, name := range e.disposableViews {
		if ir.SameSharedKey(parent, x) {
			return name, true
		}
	}
	return "", false
}

// A wrapper's DerefMut borrows the whole wrapper. Borrow its backing fields
// once when a call needs disjoint sibling fields, just as ordinary struct fields.
func (e *emitter) disposableCall(call *ir.Call, c ctx) (string, bool) {
	type borrow struct {
		parent  ir.Expr
		count   int
		mutable bool
	}
	var parents []borrow
	add := func(parent ir.Expr, mutable bool) {
		if _, ok := e.disposableView(parent); ok {
			return
		}
		for i := range parents {
			if ir.SameSharedKey(parents[i].parent, parent) {
				parents[i].count++
				parents[i].mutable = parents[i].mutable || mutable
				return
			}
		}
		parents = append(parents, borrow{parent, 1, mutable})
	}
	var visit func(ir.Expr, bool)
	visit = func(x ir.Expr, mutable bool) {
		switch x := x.(type) {
		case *ir.FieldRef:
			visit(x.X, mutable)
			if st, ok := x.X.Type().(*ir.Struct); ok && e.splitDisposable(st) {
				add(x.X, mutable)
			}
		case *ir.SharedAccess:
			typ := x.Key.Type().(*ir.Ref).Elem
			for i, f := range x.Fields {
				if st, ok := typ.(*ir.Struct); ok && e.splitDisposable(st) {
					parent := &ir.SharedAccess{Key: x.Key, Fields: x.Fields[:i], T: typ}
					if _, held := e.sharedHeld(parent); held {
						add(parent, mutable)
					}
				}
				typ = f.Type
			}
		case *ir.Index:
			visit(x.X, mutable)
		}
	}
	if call.Receiver != nil && call.Func.Receiver != nil && call.Func.Receiver.Mode != "*" {
		visit(call.Receiver, call.Func.Receiver.Mode == "&")
	}
	for i, arg := range call.Args {
		if call.Func.Params[i].Mode != "*" {
			visit(arg, call.Func.Params[i].Mode == "&")
		}
	}
	var needed []borrow
	for _, p := range parents {
		if p.count > 1 && p.mutable {
			needed = append(needed, p)
		}
	}
	if len(needed) == 0 {
		return "", false
	}
	code := e.buffered(func() {
		e.line("{")
		e.ind++
		old := e.disposableViews
		e.disposableViews = map[ir.Expr]string{}
		for p, n := range old {
			e.disposableViews[p] = n
		}
		for _, p := range needed {
			name := e.fresh("fields_view")
			st := p.parent.Type().(*ir.Struct)
			e.line("let %s = (%s).%s.as_mut().unwrap();", name, e.place(p.parent), e.sharedNames[structBase(st)][3])
			e.disposableViews[p.parent] = name
		}
		e.line("%s", e.expr(call, owned))
		e.disposableViews = old
		e.ind--
		e.line("}")
	})
	return e.valueAdapt(strings.TrimSpace(code), call.Type(), c), true
}
