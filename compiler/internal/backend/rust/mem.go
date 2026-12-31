package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

func (e *emitter) memoryType(t ir.Type, lifetime string) string {
	switch t := t.(type) {
	case *ir.Optional:
		return e.optionType + "<" + e.memoryType(t.Elem, lifetime) + ">"
	case *ir.Owner:
		elem := e.rustType(t.Elem, false)
		if _, nested := t.Elem.(*ir.Owner); nested {
			elem = e.memoryType(t.Elem, lifetime)
		}
		if ir.IsSystemMem(t.Allocator) {
			return "::zrrt::owner::Owned<" + elem + ">"
		}
		return "::zrrt::owner::Borrowed<" + lifetime + ", " + elem + ">"
	case *ir.Array:
		return "::zrrt::buffer::Buffer<" + lifetime + ", " + e.rustType(t.Elem, false) + ">"
	}
	return e.rustType(t, false)
}

func (e *emitter) localStorage(v *ir.Var) string {
	if v.OptionalReadView {
		if v.Type.(*ir.Optional).Elem == ir.String {
			return e.optionType + "<&str>"
		}
		return e.optionType + "<&" + e.rustType(v.Type.(*ir.Optional).Elem, false) + ">"
	}
	if v.OptionalMutableView {
		return e.optionalLoanType(v.Type.(*ir.Optional))
	}
	if v.ContainerViews != nil {
		return e.containerType(v.Type, v.ContainerViews)
	}
	if v.MemoryBacked {
		return e.memoryType(v.Type, "'_")
	}
	return e.localType(v.Type)
}

// Un Vec solo adopta la representación de Buffer cuando comparte destino
// con un trozo de otra memoria. El camino exclusivo de mem no cambia.
func bufferExpr(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.MemAlloc:
		return !ir.IsSystemMem(x.Receiver.Type())
	case *ir.VarRef:
		return x.Var.MemoryBacked
	case *ir.Call:
		return x.Func.MemoryBorrow != nil && !x.Func.MemoryBorrow.SystemMemory
	case *ir.Invoke:
		return x.T.MemoryBorrow != nil && !x.T.MemoryBorrow.SystemMemory
	case *ir.Some:
		return bufferExpr(x.X)
	case *ir.Unwrap:
		return bufferExpr(x.X)
	case *ir.OptionalCall:
		return bufferExpr(x.Body)
	case *ir.Cond:
		return bufferExpr(x.A) || bufferExpr(x.B)
	case *ir.Coalesce:
		return bufferExpr(x.X) || bufferExpr(x.Y)
	}
	return false
}

func (e *emitter) storageValue(x ir.Expr, c ctx, buffer bool) string {
	code := e.expr(x, c)
	if !buffer || bufferExpr(x) {
		return code
	}
	if _, nilValue := x.(*ir.Nil); nilValue {
		return code
	}
	if t, ok := x.Type().(*ir.Optional); ok && t.Elem.Kind() == ir.KArray {
		return "(" + code + ").map(::zrrt::buffer::Buffer::from)"
	}
	if x.Type().Kind() == ir.KArray {
		return "::zrrt::buffer::Buffer::from(" + code + ")"
	}
	return code
}

func (e *emitter) memoryReceiver(x ir.Expr) string {
	if ir.IsSystemMem(x.Type()) {
		return e.postfixBase(x)
	}
	return "::zrrt::owner::borrow(" + e.argument(x, &ir.Var{Type: x.Type()}) + ")"
}

func (e *emitter) memAlloc(x *ir.MemAlloc, c ctx) string {
	method := "alloc"
	if x.Try {
		method = "try_alloc"
	}
	reserve := e.memoryReceiver(x.Receiver) + "." + method + "::<" + e.rustType(x.Elem, false) + ">"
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
		invoke := e.iterableInvoke(x.Map, arg, e.inFiber && e.async && e.generatorSink == "", item)
		b.WriteString("for " + index + " in 0.." + n + " { " + values + ".push(" + invoke + "); } ")
	} else if needsPointerClone(x.Elem) {
		b.WriteString(e.pushFill(values, n, arg, x.Elem))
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

func (e *emitter) memCreate(x *ir.MemCreate, c ctx) string {
	method := "create"
	if x.Try {
		method = "try_create"
	}
	code := e.memoryReceiver(x.Receiver) + "." + method + "(" + e.expr(x.Value, owned) + ")"
	return e.valueAdapt(code, x.Type(), c)
}

func (e *scanState) scanMemAlloc(x *ir.MemAlloc) {
	e.usesBuffers = e.usesBuffers || !ir.IsSystemMem(x.Receiver.Type())
	e.needsZrrt = true
	e.scanExpr(x.Receiver)
	e.scanExpr(x.Capacity)
	e.scanExpr(x.Fill)
	e.scanExpr(x.Map)
	if x.Fill != nil {
		e.scanCloneType(x.Elem)
	}
}
