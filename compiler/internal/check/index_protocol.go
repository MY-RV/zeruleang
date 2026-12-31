package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Cada variante tiene su propia entrada en la tabla, pero ambas conservan
// el nombre del protocolo en la IR y en los diagnósticos.
const mutableIndex = "&[[]]"

// Solo los índices del lugar reciben la intención de escritura. En m[a[i]].n,
// por ejemplo, a[i] se sigue resolviendo como una lectura.
func (c *checker) writing(e syntax.Expr) func() {
	old := c.writeTarget
	c.writeTarget = e
	return func() { c.writeTarget = old }
}

func (c *checker) writingIndex(ix *syntax.Index) bool {
	for target := c.writeTarget; target != nil; {
		switch t := unparen(target).(type) {
		case *syntax.Selector:
			target = t.X
		case *syntax.Index:
			if t == ix {
				return true
			}
			target = t.X
		default:
			return false
		}
	}
	return false
}

func (c *checker) indexMethod(ix *syntax.Index, t ir.Type) *ir.Func {
	first, second := "[[]]", mutableIndex
	if c.writingIndex(ix) {
		first, second = second, first
	}
	if fn := c.method(t, first, false); fn != nil {
		return fn
	}
	return c.method(t, second, false)
}

func (c *checker) mutableExpr(e syntax.Expr, want ir.Type) ir.Expr {
	defer c.writing(e)()
	return c.expr(e, want)
}

func (c *checker) indexCall(e *syntax.Index, fn *ir.Func, x ir.Expr) ir.Expr {
	if fn.Receiver.Mode == "&" {
		c.mutable(x, e.Pos)
	} else if c.writingIndex(e) {
		c.errf(e.Pos, "this index is read-only; define `&%s.[[]](…): &T`", x.Type())
		return bad
	}
	defer c.hold(x)()
	var args []ir.Expr
	for i, a := range append([]syntax.Expr{e.At}, e.More...) {
		hint := ir.Invalid
		if i < len(fn.Params) {
			hint = fn.Params[i].Type
			if fn.Params[i].Mode == "&" {
				args = append(args, c.mutableExpr(a, hint))
				continue
			}
		}
		args = append(args, c.expr(a, hint))
	}
	return c.protocolCall(fn, x, args, e.Pos)
}
