package check

import (
	"strconv"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// El movimiento se comprueba en un destino que a veces está varias líneas
// por encima del operando (un campo, un return o un elemento de una tupla).
func (c *checker) needClone(x ir.Expr, p syntax.Pos, reason string) ir.Expr {
	if at, ok := c.exprPositions[x]; ok {
		p = at
	}
	pos, code := c.file.ExpressionAt(p)
	if v, path := place(x); v != nil && (code == "" || v.Name == "this" && path != "" && !strings.Contains(path, "[]")) {
		code = v.Name
		if path != "" {
			code += "." + path
		}
	}
	if code == "" {
		c.errf(p, "%s. Escribe clone delante del valor", reason)
	} else if c.taskReturn != nil && c.taskReturn.directTask && reason == "return necesita un valor propio" {
		c.errf(pos, "%s. Escribe { return clone %s }", reason, code)
	} else if strings.HasSuffix(reason, "usa clone") {
		c.errf(pos, "%s %s", reason, code)
	} else {
		c.errf(pos, "%s. Escribe clone %s", reason, code)
	}
	return x
}

func isPointerOption(x ir.Expr) bool {
	s, ok := x.(*ir.Some)
	return ok && s.X.Type().Kind() == ir.KPointer
}

func copiesByValue(t ir.Type) bool {
	if o, ok := t.(*ir.Optional); ok {
		return copiesByValue(o.Elem)
	}
	if tp, ok := t.(*ir.TypeParam); ok {
		members := tp.ListMembers()
		for _, m := range members {
			if !ir.IsCopy(m) {
				return false
			}
		}
		return len(members) != 0
	}
	return ir.IsCopy(t)
}

// Una firma sin origen único transporta un resultado propio. El adaptador
// nunca debe duplicar el resultado a espaldas de la función que lo produce.
func (c *checker) callbackCloneError(x ir.Expr, pos syntax.Pos) {
	const reason = "el callback necesita devolver un valor propio"
	if f, ok := x.(*ir.FuncRef); ok && f.Func.ReturnBorrow == nil {
		return
	}
	if a, ok := x.(*ir.Arrow); ok {
		ir.Walk(a.Func.Body, func(n any) bool {
			switch v := n.(type) {
			case *ir.Arrow, *ir.Task:
				return false
			case *ir.ViewValue:
				c.needClone(v.X, pos, reason)
				return false
			}
			return true
		})
		return
	}
	_, name := c.file.ExpressionAt(pos)
	var names []string
	for i := range x.Type().(*ir.Function).Params {
		names = append(names, "arg"+strconv.Itoa(i+1))
	}
	args := "(" + strings.Join(names, ", ") + ")"
	c.errf(pos, "%s. Escribe %s => clone %s%s", reason, args, name, args)
}

func (c *checker) interfaceCloneError(fn *ir.Func, want *ir.BorrowResult, name string) {
	reason := "el resultado de " + fn.Name + " no proviene del préstamo de la interfaz " + name
	for _, ret := range c.methodReturns[fn] {
		if ret.view.ForSignature(want) != ret.view {
			c.needClone(ret.value, ret.pos, reason)
		}
	}
}

// La firma concreta acepta &str o &[T] sin fabricar un String o Vec para &T.
func (c *checker) specializeView(call *ir.Call) bool {
	fn := call.Func
	if fn.Origin == nil {
		return false
	}
	for i, x := range call.Args {
		if i >= len(fn.Params) || !fn.Params[i].Generic || fn.Params[i].Mode != "" || !genericViewTemporary(x) || erasedUTFSource(fn, i) {
			continue
		}
		if b, _ := c.viewOf(x); b != nil {
			if fn.Owner != nil {
				c.needClone(x, c.exprPositions[x], "el método genérico necesita un valor propio para este argumento")
				continue
			}
			return true
		}
	}
	return false
}
