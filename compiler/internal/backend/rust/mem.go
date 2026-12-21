package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

func (e *emitter) memAlloc(x *ir.MemAlloc, c ctx) string {
	method := "alloc"
	if x.Try {
		method = "try_alloc"
	}
	reserve := e.expr(x.Receiver, natural) + "." + method + "::<" + e.rustType(x.Elem, false) + ">"
	if x.Fill == nil && x.Map == nil {
		return e.valueAdapt(reserve+"("+e.expr(x.Capacity, natural)+")", x.T, c)
	}

	var b strings.Builder
	n, arg, result := e.temp(), e.temp(), e.temp()
	b.WriteString("{ let " + n + " = " + e.expr(x.Capacity, natural) + "; ")
	if x.Fill != nil {
		b.WriteString("let " + arg + " = " + e.expr(x.Fill, owned) + "; ")
	} else {
		b.WriteString("let " + arg + " = " + e.iterableCallback(x.Map) + "; ")
	}
	b.WriteString("let mut " + result + " = " + reserve + "(" + n + "); ")
	values := result
	if x.Try {
		values = e.temp()
		b.WriteString("if let " + e.some + "(" + values + ") = " + result + ".as_mut() { ")
	}
	if x.Map != nil {
		// Si la llamada falla, Vec solo tiene que destruir el prefijo iniciado.
		index := e.temp()
		item := &ir.VarRef{Var: &ir.Var{Name: index, Type: ir.Usize}}
		invoke := e.iterableInvoke(x.Map, arg, item, e.inFiber && e.async && e.generatorSink == "")
		b.WriteString("for " + index + " in 0.." + n + " { " + values + ".push(" + invoke + "); } ")
	} else if needsPointerClone(x.Elem) {
		b.WriteString("for _ in 1.." + n + " { " + values + ".push(" + e.clonePlace(arg, x.Elem) + "); } ")
		b.WriteString("if " + n + " != 0 { " + values + ".push(" + arg + "); } ")
	} else {
		b.WriteString(values + ".resize(" + n + ", " + arg + "); ")
	}
	if x.Try {
		b.WriteString("} ")
	}
	b.WriteString(result + " }")
	return e.valueAdapt(b.String(), x.T, c)
}

func (e *emitter) rawMem(x *ir.RawMem, c ctx) string {
	if x.Name == "assumeInit" {
		return e.valueAdapt("("+e.expr(x.Receiver, owned)+").__zr_assume_init()", x.T, c)
	}
	method := e.postfixBase(x.Receiver) + ".__zr_" + x.Name
	var code string
	switch x.Name {
	case "at":
		code = method + "::<" + e.rustType(x.T.(*ir.Pointer).Elem, false) + ">(" + e.expr(x.Arg, natural) + ")"
	case "uninit":
		code = method + "::<" + e.rustType(x.T.(*ir.Uninit).Elem, false) + ">()"
	case "bytes":
		code = method + "(" + e.expr(x.Arg, view) + ")"
		if c == owned {
			return code + ".to_vec()"
		}
		return code
	case "reinterpret":
		code = method + "::<" + e.rustType(x.T, false) + ", _>(" + e.expr(x.Arg, owned) + ")"
	}
	return e.valueAdapt(code, x.T, c)
}
