package rust

import (
	"slices"

	"github.com/my-rv/zeruleang/internal/ir"
)

func stringableMethod(f *ir.Func) bool {
	p, ok := f.Owner.(*ir.TypeParam)
	return ok && p.StringMethod == f
}

// Un límite que solo recibe tipos síncronos sigue usando Display. Cuando
// espera, el trait es estático y no necesita borrar el tipo del futuro.
func (p *plan) planStringable() {
	var include func(ir.Type)
	include = func(t ir.Type) {
		if st, ok := t.(*ir.Struct); ok && st.Base != nil {
			t = st.Base
		}
		if p.textTypes[t] {
			return
		}
		p.textTypes[t] = true
		switch t := t.(type) {
		case *ir.Optional:
			include(t.Elem)
		case *ir.TypeParam:
			for arg := range p.program.Stringable[t.StringMethod] {
				include(arg)
			}
			for _, member := range t.ListMembers() {
				include(member)
			}
		}
	}
	for method, types := range p.program.Stringable {
		if !ir.FuncWaits(method) {
			continue
		}
		if p.stringable == "" {
			p.stringable = p.reserved.generatedName("ZrStringable")
			p.stringify = p.reserved.generatedName("__zr_to_text")
			p.textTypes = map[ir.Type]bool{}
		}
		p.protocolNames[method] = p.stringify
		for t := range types {
			include(t)
		}
	}
}

func (e *emitter) stringableBody(f *ir.Func) {
	text := "self.to_string()"
	if f != nil && ir.FuncWaits(f) {
		text = e.adaptBorrowedResult("self."+e.funcName(f)+"().await", ir.String, f.ReturnBorrow, nil)
	}
	e.line("async fn %s(&self) -> %s { %s }", e.stringify, e.stringType, text)
}

func (e *emitter) stringableSupport() {
	if e.stringable == "" {
		return
	}
	output := "impl ::std::future::Future<Output = " + e.stringType + ">"
	if e.sendText {
		output += " + Send"
	}
	e.line("")
	e.line("pub(crate) trait %s { fn %s(&self) -> %s; }", e.stringable, e.stringify, output)
	// Un impl general para Display se solaparía con Option<T>. Los structs
	// y enums emiten su impl en el módulo que declara el protocolo.
	var display []string
	optional := false
	for t := range e.textTypes {
		if ir.IsError(t) && e.errorWaits() {
			e.line("impl %s for %s {", e.stringable, e.rustType(t, false))
			e.ind++
			e.stringableBody(e.errorInterface.Methods[0])
			e.ind--
			e.line("}")
			continue
		}
		switch t.(type) {
		case *ir.Struct, *ir.Enum, *ir.TypeParam:
		case *ir.Optional:
			optional = true
		default:
			display = append(display, e.rustType(t, false))
		}
	}
	slices.Sort(display)
	for _, typ := range slices.Compact(display) {
		e.line("impl %s for %s {", e.stringable, typ)
		e.ind++
		e.stringableBody(nil)
		e.ind--
		e.line("}")
	}
	if optional {
		e.line("impl<T: %s + Sync> %s for ::std::option::Option<T> {", e.stringable, e.stringable)
		e.line("    async fn %s(&self) -> %s { match self { ::std::option::Option::Some(x) => x.%s().await, ::std::option::Option::None => %s::from(\"nil\") } }", e.stringify, e.stringType, e.stringify, e.stringType)
		e.line("}")
	}
}

func (e *emitter) stringifyExpr(x *ir.Stringify, c ctx) string {
	if e.formatGenerics && stringableMethod(x.Method) {
		return adapt(e.compositeText(x.X, ir.FuncWaits(x.Method), nil), c, false)
	}
	kind := x.Method.Owner.Kind()
	waits := ir.FuncWaits(x.Method)
	if !waits && (ir.IsError(x.Method.Owner) || stringableMethod(x.Method) || kind != ir.KInterface && kind != ir.KTypeParam) {
		return e.printable(x.X)
	}
	if optional, ok := x.X.Type().(*ir.Optional); ok {
		name := e.fresh()
		v := &ir.Var{Name: name, Type: optional.Elem, Borrowed: true}
		_, v.Generic = optional.Elem.(*ir.TypeParam)
		value := e.expr(&ir.Call{Func: x.Method, Receiver: &ir.VarRef{Var: v}}, owned)
		if waits {
			code := "match (" + e.expr(x.X, view) + ").as_ref() { " + e.some + "(" + name + ") => " + value + ", " + e.none + " => " + e.stringType + "::from(\"nil\") }"
			return adapt(code, c, false)
		}
		code := "(" + e.expr(x.X, view) + ").as_ref().map(|" + name + "| " + value + ").unwrap_or_else(|| " + e.stringType + "::from(\"nil\"))"
		return adapt(code, c, true)
	}
	return e.expr(&ir.Call{Func: x.Method, Receiver: x.X}, c)
}
