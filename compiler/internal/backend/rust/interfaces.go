package rust

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"strings"
)

func (e *emitter) interfaceClone(i *ir.Interface) string {
	i = interfaceBase(i)
	if n := e.interfaceClones[i]; n != "" {
		return n
	}
	n := e.fresh()
	e.interfaceClones[i] = n
	return n
}
func interfaceReceiver(f *ir.Func) string {
	switch f.Receiver.Mode {
	case "&":
		return "&mut self"
	case "*":
		return "self: ::std::boxed::Box<Self>"
	default:
		return "&self"
	}
}

func (e *emitter) interfaceSignature(f *ir.Func, args []string) (string, string) {
	generic, ret := e.interfaceResult(f, args)
	if ir.FuncWaits(f) {
		return e.waitingSignature(f, args, generic, ret)
	}
	return generic, ret
}

func (e *emitter) interfaceResult(f *ir.Func, args []string) (string, string) {
	if f.ReturnBorrow != nil {
		ret, generic := e.viewSignature(f, args, "", ir.FuncWaits(f))
		if projectedGenericResult(f) {
			typ := e.rustType(f.Ret, false)
			ret = " -> ::std::result::Result<&" + viewLifetime(f.ReturnBorrow, f.ReturnBorrow) + " " + typ + ", " + typ + ">"
		}
		return generic, ret
	}
	if f.Ret == ir.Void {
		return "", ""
	}
	return "", " -> " + e.rustType(f.Ret, false)
}

// A signature with one borrowed input can carry a view or an owned result.
// At an ambiguous boundary the callable returns an independent value.
func (e *emitter) adaptBorrowedResult(code string, t ir.Type, have, want *ir.BorrowResult) string {
	if g, ok := t.(*ir.Group); ok {
		safe := have.ForSignature(want)
		return e.adaptGroupViews(e.adaptGroupViews(code, g, have, safe), g, safe, want)
	}
	if want != nil && have != nil && have.ForSignature(want) == nil {
		return "::std::result::Result::Err(" + e.adaptBorrowedResult(code, t, have, nil) + ")"
	}
	if want == nil {
		if have == nil {
			return code
		}
		if have.Mixed {
			return e.mixedView(code, t, owned, false)
		}
		return e.ownView(code, t)
	}
	if have == nil {
		return "::std::result::Result::Err(" + code + ")"
	}
	if have.Mixed {
		return code
	}
	return "::std::result::Result::Ok(" + code + ")"
}

func (e *emitter) trait(i *ir.Interface) {
	name := e.interfaceType(i)
	clone := e.interfaceClone(i)
	e.line("")
	bounds := "'static"
	if e.usesTasks || e.globalTypes[i] {
		bounds += " + Send + Sync"
	} else if i == e.errorInterface && e.usesErrorRaise {
		bounds += " + Send"
	}
	cloneBound := ""
	if i.LockKeys {
		// LockKey presta los destinos de la llamada. Solo los receptores
		// independientes pueden producir una caja propia.
		bounds = strings.TrimPrefix(strings.TrimPrefix(bounds, "'static"), " + ")
		cloneBound = " where Self: 'static"
	}
	if bounds != "" {
		bounds = ": " + bounds
	}
	e.line("pub(crate) trait %s%s%s {", e.declarationName(i), e.genericParams(i.TypeParams), bounds)
	e.ind++
	e.line("fn %s(&self) -> ::std::boxed::Box<dyn %s>%s;", clone, name, cloneBound)
	e.line("fn %s(&self) -> &dyn %s;", e.interfaceView(i, false), name)
	e.line("fn %s(&mut self) -> &mut dyn %s;", e.interfaceView(i, true), name)
	if i == e.errorInterface && e.usesDefer {
		e.line("fn __zr_report(&self) -> ::std::string::String { %s }", e.syncErrorMessage())
	}
	for _, f := range i.Methods {
		args := []string{interfaceReceiver(f)}
		for _, p := range f.Params {
			args = append(args, ident(p.Name)+": "+e.paramType(p))
		}
		generic, ret := e.interfaceSignature(f, args)
		e.line("fn %s(%s)%s;", e.funcName(f)+generic, strings.Join(args, ", "), ret)
	}
	e.ind--
	e.line("}")
	e.line("impl%s ::std::clone::Clone for ::std::boxed::Box<dyn %s> {", e.genericParams(i.TypeParams), name)
	e.ind++
	e.line("fn clone(&self) -> Self { self.%s() }", clone)
	e.ind--
	e.line("}")
	e.interfaceBox(i)
	if i.LockRead {
		e.nativeLockImpl(i, "RefLock")
	}
	if i.LockWrite {
		e.nativeLockImpl(i, "WriteLock")
	}
	if i.LockKeys {
		e.nativeLockImpl(i, "LockKey")
	}
}
func (e *emitter) traitImpl(st ir.Type, i *ir.Interface, funcs []*ir.Func) {
	name := e.interfaceType(i)
	generics := e.genericParams(implementationParams(st))
	where := ""
	if i == e.errorInterface && e.usesErrorRaise && !e.usesTasks && generics != "" {
		where = " where Self: Send"
	}
	e.line("")
	e.line("impl%s %s for %s%s {", generics, name, e.rustType(st, false), where)
	e.ind++
	if !ir.IsMemoryInterface(i) {
		e.line("fn %s(&self) -> ::std::boxed::Box<dyn %s> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }", e.interfaceClone(i), name)
		e.line("fn %s(&self) -> &dyn %s { self }", e.interfaceView(i, false), name)
		e.line("fn %s(&mut self) -> &mut dyn %s { self }", e.interfaceView(i, true), name)
	}
	for _, want := range i.Methods {
		var got *ir.Func
		for n, candidate := range i.Methods {
			if candidate == want && n < len(i.MethodSets[st]) {
				got = i.MethodSets[st][n]
			}
		}
		if got == nil {
			continue
		}
		args := []string{interfaceReceiver(want)}
		receiver := "self"
		if want.Receiver.Mode == "*" || st.Kind() == ir.KEnum && ir.IsCopy(st) && !got.Extension && got.Receiver.Mode != "&" {
			receiver = "*self"
		}
		values := []string{receiver}
		for n, p := range got.Params {
			typ, value := e.interfaceParam(want.Params[n], p)
			args = append(args, ident(p.Name)+": "+typ)
			values = append(values, value)
		}
		generic, ret := e.interfaceSignature(want, args)
		ownerName := e.rustType(st, false)
		if strings.Contains(ownerName, "<") {
			ownerName = "<" + ownerName + ">"
		}
		if got.Extension {
			ownerName = e.extensionPath(got)
		}
		call := e.interfaceCall(want, got, ownerName, values)
		e.line("fn %s(%s)%s { %s }", e.funcName(want)+generic, strings.Join(args, ", "), ret, call)
	}
	e.ind--
	e.line("}")
}
func (e *emitter) interfaceArgument(x ir.Expr, p *ir.Var) string {
	if value, ok := x.(*ir.InterfaceValue); ok {
		original := *p
		original.Type = value.X.Type()
		if p.Mode == "*" {
			return e.expr(x, owned)
		}
		if value.X.Type() == ir.String && p.Mode == "" {
			switch source := value.X.(type) {
			case *ir.VarRef:
				if !source.Var.Borrowed && (!source.Var.Param || source.Var.Mode == "*") {
					return "&" + e.varName(source.Var)
				}
			case *ir.FieldRef, *ir.Index:
				return "&(" + e.readPlace(value.X) + ")"
			}
			return "&(" + e.expr(value.X, owned) + ")"
		}
		if ir.IsCopy(value.X.Type()) && value.X.Type().Kind() != ir.KStruct {
			if p.Mode == "&" {
				return e.argument(value.X, &original)
			}
			return "&(" + e.expr(value.X, natural) + ")"
		}
		return e.argument(value.X, &original)
	}
	if p.Mode == "*" {
		return e.expr(x, owned)
	}
	if ref, ok := x.(*ir.VarRef); ok && ref.Var == e.receiver && ref.Var.Mode == "*" {
		if p.Mode == "&" {
			return "&mut self"
		}
		return "&self"
	}
	if ref, ok := x.(*ir.VarRef); ok && ref.Var.Param && ref.Var.Mode != "*" {
		if p.Mode == "&" {
			return "&mut *" + e.varName(ref.Var)
		}
		return e.varName(ref.Var)
	}
	if p.Mode == "&" {
		place := e.place(x)
		if ref, ok := x.(*ir.VarRef); ok && ref.Var.Borrowed {
			place = "*" + place
		}
		return "::std::convert::AsMut::<dyn " + e.interfaceType(p.Type.(*ir.Interface)) + ">::as_mut(&mut (" + place + "))"
	}
	if ref, ok := x.(*ir.VarRef); ok && ref.Var.IsView || returnedInterfaceView(x) {
		return e.expr(x, view)
	}
	return "::std::convert::AsRef::<dyn " + e.interfaceType(p.Type.(*ir.Interface)) + ">::as_ref(" + e.expr(x, view) + ")"
}
func returnedInterfaceView(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.Call:
		return x.Func.ReturnBorrow != nil
	case *ir.Invoke:
		return x.T.ReturnBorrow != nil
	}
	return false
}

func (e *emitter) interfaceGeneric(p *ir.Var) (string, string) {
	i := p.Type.(*ir.Interface)
	name := e.fresh()
	bound := e.interfaceType(i) + " + ?Sized"
	mark := "&"
	if p.Mode == "&" {
		mark = "&mut "
	}
	return name + ": " + bound, mark + name
}

func (e *emitter) interfaceView(i *ir.Interface, mutable bool) string {
	i = interfaceBase(i)
	names, ok := e.interfaceViews[i]
	if !ok {
		names = [2]string{e.fresh(), e.fresh()}
		e.interfaceViews[i] = names
	}
	if mutable {
		return names[1]
	}
	return names[0]
}
func implementationParams(t ir.Type) []*ir.TypeParam {
	var out []*ir.TypeParam
	seen := map[*ir.TypeParam]bool{}
	var walk func(ir.Type)
	walk = func(t ir.Type) {
		switch t := t.(type) {
		case *ir.TypeParam:
			if !seen[t] {
				seen[t] = true
				out = append(out, t)
			}
		case *ir.Function:
			for _, p := range t.Params {
				walk(p.Type)
			}
			walk(t.Ret)
		case *ir.Async:
			walk(t.Elem)
		case *ir.Array:
			walk(t.Elem)
		case *ir.Optional:
			walk(t.Elem)
		case *ir.Tuple:
			for _, e := range t.Elems {
				walk(e)
			}
		case *ir.Struct:
			if t.Base == nil {
				for _, p := range t.TypeParams {
					walk(p)
				}
			} else {
				for _, a := range t.Args {
					walk(a)
				}
			}
		}
	}
	walk(t)
	return out
}

func (e *emitter) interfaceBox(i *ir.Interface) {
	name := e.interfaceType(i)
	e.line("impl%s %s for ::std::boxed::Box<dyn %s> {", e.genericParams(i.TypeParams), name, name)
	e.ind++
	e.line("fn %s(&self) -> ::std::boxed::Box<dyn %s> { %s::%s(&**self) }", e.interfaceClone(i), name, rustCtor(name), e.interfaceClone(i))
	e.line("fn %s(&self) -> &dyn %s { &**self }", e.interfaceView(i, false), name)
	e.line("fn %s(&mut self) -> &mut dyn %s { &mut **self }", e.interfaceView(i, true), name)
	for _, f := range i.Methods {
		args := []string{interfaceReceiver(f)}
		receiver := "&**self"
		switch f.Receiver.Mode {
		case "&":
			receiver = "&mut **self"
		case "*":
			receiver = "*self"
		}
		values := []string{receiver}
		for _, p := range f.Params {
			args = append(args, ident(p.Name)+": "+e.paramType(p))
			values = append(values, ident(p.Name))
		}
		generic, ret := e.interfaceSignature(f, args)
		e.line("fn %s(%s)%s { %s::%s(%s) }", e.funcName(f)+generic, strings.Join(args, ", "), ret, rustCtor(name), e.funcName(f), strings.Join(values, ", "))
	}
	e.ind--
	e.line("}")
}

func (e *emitter) interfaceValue(x *ir.InterfaceValue, c ctx) string {
	if x.Interface == ir.UTF {
		if c == view {
			return e.utfView(x)
		}
		return e.utfOwned(x.X)
	}
	code := "::std::boxed::Box::new(" + e.expr(x.X, owned) + ")"
	if ir.IsError(x.Interface) {
		return e.valueAdapt("("+code+" as "+e.errorName()+")", x.Type(), c)
	}
	return code
}

func (e *scanState) scanInterface(t *ir.Interface) {
	if !t.Lockeable {
		e.reserved.names[t.Name] = true
	}
	if t.Base != nil {
		e.usesGenericUTF = e.usesGenericUTF || instantiatedErasedUTF(t.Base.TypeParams, t.Args)
		e.scanType(t.Base)
	}
	for _, a := range t.Args {
		e.scanType(a)
	}
	for _, p := range t.TypeParams {
		e.scanType(p)
	}
	for _, f := range t.Methods {
		e.reserved.names[f.Name] = true
		e.scanType(f.Ret)
		for _, p := range f.Params {
			e.scanType(p.Type)
		}
	}
}
