package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

const timeModule = "zr:time"

func timeExport(name string) ir.Declaration {
	switch name {
	case "Time":
		return ir.Time
	case "Instant":
		return ir.Instant
	case "DateTime":
		return ir.DateTime
	}
	return nil
}

func timeReaders() map[string]builtinMethod {
	readers := make(map[string]builtinMethod, len(ir.TimeUnits))
	for _, unit := range ir.TimeUnits {
		readers[unit.Reader] = builtinMethod{result: builtinConstantType(ir.I128)}
	}
	return readers
}

func (c *checker) timeOwner(x syntax.Expr) *ir.TimeType {
	if app, ok := unparen(x).(*syntax.TypeApply); ok {
		x = app.X
	}
	if id, ok := unparen(x).(*syntax.Ident); ok {
		return c.timeImports[id.Name]
	}
	return nil
}

func (c *checker) timeConstructor(call *syntax.Call, sel *syntax.Selector, owner *ir.TimeType, explicit []*syntax.TypeExpr) ir.Expr {
	_, applied := unparen(sel.X).(*syntax.TypeApply)
	if applied || len(explicit) > 0 {
		c.errf(sel.Pos, "%s:%s no recibe argumentos de tipo", owner, sel.Name)
		return bad
	}
	if ir.IsMoment(owner) && sel.Name == "now" {
		if len(call.Args) != 0 {
			c.errf(call.Pos, "%s:now() no recibe argumentos", owner)
			return bad
		}
		return &ir.TimeCall{T: owner}
	}
	if owner == ir.Time {
		for _, unit := range ir.TimeUnits {
			if unit.Constructor != sel.Name {
				continue
			}
			if len(call.Args) != 1 {
				c.errf(call.Pos, "%s:%s pide un entero", owner, sel.Name)
				return bad
			}
			x := c.expr(call.Args[0], ir.I128)
			if x.Type() == ir.Invalid {
				return bad
			}
			if !ir.IsInt(x.Type()) {
				c.errf(call.Args[0].ExprPos(), "%s:%s necesita un entero; llegó %s", owner, sel.Name, x.Type())
				return bad
			}
			return &ir.TimeCall{X: x, Unit: unit.Nanoseconds, T: owner}
		}
	}
	c.errf(sel.Pos, "%s no tiene la función asociada %s", owner, sel.Name)
	return bad
}

func (c *checker) timeReader(call *syntax.Call, sel *syntax.Selector, recv ir.Expr, explicit []*syntax.TypeExpr) ir.Expr {
	if len(explicit) > 0 {
		c.errf(sel.Pos, "%s no es genérica; quita <…>", sel.Name)
		return bad
	}
	if len(call.Args) > 0 {
		c.errf(call.Pos, "%s() no recibe argumentos", sel.Name)
		return bad
	}
	for _, unit := range ir.TimeUnits {
		if unit.Reader == sel.Name {
			return &ir.TimeCall{X: recv, Unit: unit.Nanoseconds, T: ir.I128}
		}
	}
	return bad
}

func timeBinaryType(op string, left, right ir.Type) ir.Type {
	sameKind := left == ir.Time && right == ir.Time || ir.IsMoment(left) && ir.IsMoment(right)
	switch op {
	case "==", "!=", "<", "<=", ">", ">=":
		if sameKind {
			return ir.Bool
		}
	case "-":
		if sameKind {
			return ir.Time
		}
		if ir.IsMoment(left) && right == ir.Time {
			return left
		}
	case "+":
		if ir.IsTime(left) && right == ir.Time {
			return left
		}
	case "*", "/":
		if left == ir.Time && ir.IsInt(right) {
			return ir.Time
		}
	}
	return ir.Invalid
}

func (c *checker) timeBinary(e *syntax.Binary, op string, x, y ir.Expr) ir.Expr {
	t := timeBinaryType(op, x.Type(), y.Type())
	if t == ir.Invalid {
		c.errf(e.Pos, "%s no aplica a %s y %s", op, x.Type(), y.Type())
		return bad
	}
	if op == "/" {
		c.checkDivisor(y, e.Y.ExprPos())
	}
	return &ir.Binary{Op: op, X: x, Y: y, T: t}
}

func (c *checker) timeCallHint(sel *syntax.Selector) ir.Type {
	if !sel.Associated {
		return nil
	}
	if owner := c.timeOwner(sel.X); owner != nil {
		if ir.IsMoment(owner) && sel.Name == "now" {
			return owner
		}
		if owner == ir.Time {
			for _, unit := range ir.TimeUnits {
				if unit.Constructor == sel.Name {
					return owner
				}
			}
		}
	}
	switch c.languageName(sel.X) {
	case "Async":
		if sel.Name == "sleep" || sel.Name == "until" {
			return ir.AsyncOf(ir.Void)
		}
	case "Thread":
		if sel.Name == "sleep" {
			return ir.Void
		}
	}
	return nil
}

func (c *checker) taskSleep(call *syntax.Call, sel *syntax.Selector, thread bool, explicit []*syntax.TypeExpr) ir.Expr {
	if len(explicit) > 0 {
		c.errf(sel.Pos, "sleep no es genérica; quita <…>")
		return bad
	}
	if len(call.Args) != 1 {
		c.errf(call.Pos, "sleep pide un Time")
		return bad
	}
	arg := call.Args[0]
	duration := c.expr(arg, ir.Time)
	if duration.Type() != ir.Time {
		c.assignable(duration, ir.Time, arg.ExprPos())
		return bad
	}
	owner := "Async"
	if thread {
		owner = "Thread"
	}
	return &ir.TaskSleep{Duration: c.consume(duration, callArgument(owner+":sleep"), arg.ExprPos()), Thread: thread}
}

func (c *checker) untilWaits(condition ir.Expr, pos syntax.Pos, blockingWaits func(any) bool) bool {
	if !blockingWaits(&ir.Invoke{Fun: condition}) {
		return false
	}
	c.errf(pos, "la condición de Async:until no puede esperar; usa una condición que devuelva bool sin esperar")
	return true
}

func (c *checker) untilArity(call *syntax.Call) bool {
	if len(call.Args) < 1 || len(call.Args) > 2 {
		c.errf(call.Pos, "Async:until pide una condición () => bool y un space de opciones { timeout }")
		return false
	}
	return true
}

func (c *checker) taskUntil(call *syntax.Call, sel *syntax.Selector, explicit []*syntax.TypeExpr) ir.Expr {
	if len(explicit) > 0 {
		c.errf(sel.Pos, "until no es genérica; quita <…>")
		return bad
	}
	if !c.untilArity(call) {
		return bad
	}
	arg := call.Args[0]
	want := ir.FunctionOf(nil, ir.Bool, "&")
	condition := c.ownedExpr(arg, want)
	if got, ok := condition.Type().(*ir.Function); !ok || !functionFits(got, want) {
		c.assignable(condition, want, arg.ExprPos())
		return bad
	}
	condition = c.ownCapture(condition, transferPurpose{kind: moveTaskCapture}, arg.ExprPos())
	var timeout ir.Expr
	if len(call.Args) == 2 {
		timeout = c.taskTimeout(call.Args[1], "Async:until")
	}
	out := &ir.TaskUntil{Condition: condition, Timeout: timeout}
	if c.taskPositions != nil {
		c.taskPositions[out] = call.Pos
	}
	return out
}

func (c *checker) taskTimeout(options syntax.Expr, owner string) ir.Expr {
	fields := c.optionFields(options)
	_, literal := unparen(options).(*syntax.GroupLit)
	_, bound := c.groupBinding(options)
	if !literal && !bound {
		if owner == "wait()" {
			c.errf(options.ExprPos(), "wait() no recibe argumentos posicionales; usa { timeout }")
		} else {
			c.errf(options.ExprPos(), "%s necesita un space de opciones { timeout }", owner)
		}
		return nil
	}
	var timeout ir.Expr
	for _, field := range fields {
		if field.Name != "timeout" {
			c.errf(field.Pos, "opción desconocida %s; usa timeout", field.Name)
			continue
		}
		if timeout != nil {
			c.errf(field.Pos, "opción timeout repetida; déjala una vez")
			continue
		}
		value := field.Value
		if value == nil {
			value = &syntax.Selector{Pos: field.Pos, Name: field.Name, X: options}
		}
		timeout = c.expr(value, ir.Time)
		if timeout.Type() == ir.Time {
			timeout = c.consume(timeout, callArgument(owner), field.Pos)
		} else if timeout.Type() != ir.Invalid {
			c.errf(field.Pos, "timeout necesita Time; llegó %s", timeout.Type())
		}
	}
	return timeout
}
