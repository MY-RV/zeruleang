package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Sin [text], un error propio se imprime como un préstamo de Error. Solo
// se consulta el mensaje de un opcional cuando tiene un valor.
func (c *checker) printedError(x ir.Expr, p syntax.Pos) ir.Expr {
	t := x.Type()
	opt, optional := t.(*ir.Optional)
	if optional {
		t = opt.Elem
	}
	if t.Kind() != ir.KStruct && t.Kind() != ir.KTypeParam || !c.conforms(t, c.errorType, p, false) {
		return nil
	}
	message := func(value ir.Expr) ir.Expr {
		recv := &ir.InterfaceValue{Interface: c.errorType, X: value}
		return &ir.Call{Func: c.errorType.Methods[0], Receiver: recv}
	}
	if optional {
		v := &ir.Var{Name: c.freshName("optional"), Type: t, Borrowed: true}
		return &ir.OptionalCall{X: x, Bind: v, Body: message(&ir.VarRef{Var: v})}
	}
	return message(x)
}
