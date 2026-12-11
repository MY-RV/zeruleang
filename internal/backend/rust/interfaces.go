package rust

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"strings"
)

func (e *emitter) interfaceClone(i *ir.Interface) string {
	if n := e.interfaceClones[i]; n != "" {
		return n
	}
	n := e.fresh()
	e.interfaceClones[i] = n
	return n
}
func selfMethod(f *ir.Func) bool {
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

func (e *emitter) selfResultMethod(f *ir.Func) string {
	f = baseFunc(f)
	if e.selfResultMethods[f] == "" {
		e.selfResultMethods[f] = e.generatedName("__zr_self_result")
	}
	return e.selfResultMethods[f]
}

func (e *emitter) interfaceCallReceiver(call *ir.Call, iface *ir.Interface) string {
	mode := call.Func.Receiver.Mode
	if mode == "*" && call.ErasedSelfResult == nil && selfMethod(call.Func) {
		if clone, ok := call.Receiver.(*ir.Clone); ok {
			receiver := e.selfArgumentValue(&ir.SelfArgument{X: clone, Interface: iface})
			return "::std::boxed::Box::new(" + receiver + ")"
		}
	}
	return e.interfaceArgument(call.Receiver, &ir.Var{Type: iface, Mode: mode})
}

func (e *emitter) trait(i *ir.Interface) {
	name := e.declarationName(i)
	clone := e.interfaceClone(i)
	e.line("")
	bounds := "'static"
	if e.usesTasks {
		bounds += " + Send + Sync"
	}
	e.line("pub(crate) trait %s: %s {", name, bounds)
	e.ind++
	e.line("fn %s(&self) -> ::std::boxed::Box<dyn %s>;", clone, name)
	e.line("fn %s(&self) -> Self where Self: Sized;", e.interfaceTypedClone(i))
	e.line("fn %s(&self) -> &dyn %s;", e.interfaceView(i, false), name)
	e.line("fn %s(&mut self) -> &mut dyn %s;", e.interfaceView(i, true), name)
	for _, f := range i.Methods {
		args := []string{interfaceReceiver(f)}
		for _, p := range f.Params {
			args = append(args, ident(p.Name)+": "+e.paramType(p))
		}
		ret := ""
		if f.Ret != ir.Void {
			ret = " -> " + e.rustType(f.Ret, false)
		}
		bound := ""
		if selfMethod(f) {
			bound = " where Self: Sized"
		}
		e.line("fn %s(%s)%s%s;", e.funcName(f), strings.Join(args, ", "), ret, bound)
		if ir.ErasableSelfResult(f) {
			e.line("fn %s(%s) -> %s;", e.selfResultMethod(f), strings.Join(args, ", "), e.rustType(ir.SubstituteSelf(f.Ret, i), false))
		}
	}
	e.ind--
	e.line("}")
	e.line("impl ::std::clone::Clone for ::std::boxed::Box<dyn %s> {", name)
	e.ind++
	e.line("fn clone(&self) -> Self { self.%s() }", clone)
	e.ind--
	e.line("}")
	e.interfaceBox(i)
}
func (e *emitter) traitImpl(st ir.Type, i *ir.Interface, funcs []*ir.Func) {
	name := e.declarationName(i)
	clone := e.interfaceClone(i)
	e.line("")
	e.line("impl%s %s for %s {", e.genericParams(implementationParams(st)), name, e.rustType(st, false))
	e.ind++
	e.line("fn %s(&self) -> ::std::boxed::Box<dyn %s> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }", clone, name)
	e.line("fn %s(&self) -> Self { ::std::clone::Clone::clone(self) }", e.interfaceTypedClone(i))
	e.line("fn %s(&self) -> &dyn %s { self }", e.interfaceView(i, false), name)
	e.line("fn %s(&mut self) -> &mut dyn %s { self }", e.interfaceView(i, true), name)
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
		if want.Receiver.Mode == "*" || st.Kind() == ir.KEnum && ir.IsCopy(st) && !got.Extension {
			receiver = "*self"
		}
		values := []string{receiver}
		for n, p := range got.Params {
			signature := p
			value := ident(p.Name)
			if ir.HasSelf(want.Params[n].Type) {
				signature = want.Params[n]
				if signature.Mode == "" && ir.IsCopy(p.Type) && p.Type.Kind() != ir.KStruct && !p.Generic {
					value = "*" + value
				}
			}
			if p.Generic && p.Mode == "" && !ir.HasSelf(want.Params[n].Type) && ir.IsCopy(p.Type) && p.Type.Kind() != ir.KStruct {
				value = "&" + value
			}
			args = append(args, ident(p.Name)+": "+e.paramType(signature))
			values = append(values, value)
		}
		ret := ""
		if got.Ret != ir.Void {
			ret = " -> " + e.rustType(got.Ret, false)
		}
		ownerName := e.rustType(st, false)
		if strings.Contains(ownerName, "<") {
			ownerName = "<" + ownerName + ">"
		}
		callee := ownerName + "::" + e.funcName(got)
		if got.Extension {
			callee = e.extensionPath(got) + "::" + e.funcName(got)
		}
		e.line("fn %s(%s)%s { %s(%s) }", e.funcName(want), strings.Join(args, ", "), ret, callee, strings.Join(values, ", "))
		if ir.ErasableSelfResult(want) {
			call := callee + "(" + strings.Join(values, ", ") + ")"
			result := e.selfResult(call, want.Ret, i)
			e.line("fn %s(%s) -> %s { %s }", e.selfResultMethod(want), strings.Join(args, ", "), e.rustType(ir.SubstituteSelf(want.Ret, i), false), result)
		}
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
			return "&(" + e.copyExpr(value.X) + ")"
		}
		if ir.IsCopy(value.X.Type()) && value.X.Type().Kind() != ir.KStruct {
			if p.Mode == "&" {
				return "&mut " + e.place(value.X)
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
		return "::std::convert::AsMut::<dyn " + e.declarationName(p.Type.(*ir.Interface)) + ">::as_mut(&mut (" + place + "))"
	}
	return "::std::convert::AsRef::<dyn " + e.declarationName(p.Type.(*ir.Interface)) + ">::as_ref(" + e.expr(x, view) + ")"
}
func (e *emitter) interfaceGeneric(p *ir.Var, sized bool) (string, string) {
	i := p.Type.(*ir.Interface)
	name := e.fresh()
	bound := e.declarationName(i)
	if !sized {
		bound += " + ?Sized"
	}
	mark := "&"
	if p.Mode == "&" {
		mark = "&mut "
	}
	return name + ": " + bound, mark + name
}

func (e *emitter) interfaceView(i *ir.Interface, mutable bool) string {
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
func (e *emitter) selfResult(code string, t ir.Type, i *ir.Interface) string {
	if t == ir.Self {
		return "(::std::boxed::Box::new(" + code + ") as ::std::boxed::Box<dyn " + e.declarationName(i) + ">)"
	}
	switch t := t.(type) {
	case *ir.Group:
		return e.selfResult(code, ir.TupleOf(t.Types...), i)
	case *ir.Optional:
		n := e.fresh()
		return "(" + code + ").map(|" + n + "| " + e.selfResult(n, t.Elem, i) + ")"
	case *ir.Array:
		n := e.fresh()
		return "(" + code + ").into_iter().map(|" + n + "| " + e.selfResult(n, t.Elem, i) + ").collect::<" + e.vectorType + "<_>>()"
	case *ir.Tuple:
		names := []string{}
		values := []string{}
		for _, t := range t.Elems {
			n := e.fresh()
			names = append(names, n)
			values = append(values, e.selfResult(n, t, i))
		}
		return "{ let " + tupleCode(names) + " = " + code + "; " + tupleCode(values) + " }"
	}
	return code
}

func (e *emitter) interfaceTypedClone(i *ir.Interface) string {
	if name := e.interfaceTypedClones[i]; name != "" {
		return name
	}
	name := e.fresh()
	e.interfaceTypedClones[i] = name
	return name
}
func (e *emitter) selfArgumentValue(x *ir.SelfArgument) string {
	source := x.X
	for {
		clone, ok := source.(*ir.Clone)
		if !ok {
			break
		}
		source = clone.X
	}
	return e.declarationName(x.Interface) + "::" + e.interfaceTypedClone(x.Interface) + "(" + e.interfaceArgument(source, &ir.Var{Type: x.Interface}) + ")"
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
	for _, f := range i.Methods {
		if selfMethod(f) {
			return
		}
	}
	name := e.declarationName(i)
	e.line("impl %s for ::std::boxed::Box<dyn %s> {", name, name)
	e.ind++
	e.line("fn %s(&self) -> ::std::boxed::Box<dyn %s> { %s::%s(&**self) }", e.interfaceClone(i), name, name, e.interfaceClone(i))
	e.line("fn %s(&self) -> Self { ::std::clone::Clone::clone(self) }", e.interfaceTypedClone(i))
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
		ret := ""
		if f.Ret != ir.Void {
			ret = " -> " + e.rustType(f.Ret, false)
		}
		e.line("fn %s(%s)%s { %s::%s(%s) }", e.funcName(f), strings.Join(args, ", "), ret, name, e.funcName(f), strings.Join(values, ", "))
	}
	e.ind--
	e.line("}")
}
