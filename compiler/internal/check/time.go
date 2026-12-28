package check

import (
	"slices"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func timeExport(name string) *ir.TimeType {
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
	date := func(t ir.Type) bool { return t == ir.DateTime }
	readers := map[string]builtinMethod{
		"add":       {result: builtinSelf, params: []builtinType{builtinConstantType(ir.Time)}},
		"years":     {result: builtinConstantType(ir.I64), applicable: date},
		"months":    {result: builtinConstantType(ir.I32), applicable: date},
		"days":      {result: builtinConstantType(ir.I32), applicable: date},
		"yearDays":  {result: builtinConstantType(ir.I32), applicable: date},
		"addMonths": {result: builtinSelf, params: []builtinType{builtinConstantType(ir.I64)}, applicable: date},
		"addYears":  {result: builtinSelf, params: []builtinType{builtinConstantType(ir.I64)}, applicable: date},
	}
	for _, unit := range ir.TimeUnits {
		if unit.Reader != "" {
			readers[unit.Reader] = builtinMethod{result: builtinConstantType(ir.I32)}
		}
		readers[unit.Total] = builtinMethod{result: builtinConstantType(ir.I128)}
	}
	return readers
}

// Nombres anteriores de las unidades, para sugerir el actual.
var oldTimeNames = map[string]string{"asNs": "asNanos", "asUs": "asMicros", "asMs": "asMillis", "ns": "nanos o totalNanos", "us": "micros o totalMicros", "ms": "millis o totalMillis"}

func inaccurateTime(name string) bool {
	return name == "asMonths" || name == "asYears"
}

func timeHint(owner ir.Type, name string) string {
	if !ir.IsTime(owner) {
		return ""
	}
	if hint := oldTimeNames[name]; hint != "" {
		return "; usa " + hint
	}
	if owner == ir.Time && slices.Contains([]string{"days", "months", "years", "yearDays"}, name) {
		total := name
		if name == "yearDays" {
			total = "days"
		}
		return "; usa total" + strings.ToUpper(total[:1]) + total[1:] + ", o tráelo con extend { " + name + " } from \"zr:time/inaccurate\""
	}
	return ""
}

func (c *checker) timeOwner(x syntax.Expr) *ir.TimeType {
	if app, ok := unparen(x).(*syntax.TypeApply); ok {
		x = app.X
	}
	if id, ok := unparen(x).(*syntax.Ident); ok {
		t, _ := c.imports[id.Name].(*ir.TimeType)
		return t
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
	if owner == ir.DateTime {
		switch sel.Name {
		case "from":
			return c.dateFrom(call)
		case "parse":
			if len(call.Args) != 1 {
				c.errf(call.Pos, "DateTime:parse pide un texto")
				return bad
			}
			x := c.expr(call.Args[0], ir.String)
			c.assignable(x, ir.String, call.Args[0].ExprPos())
			return &ir.DateCall{Name: "parse", Args: []ir.Expr{x}, T: ir.ResultOf(ir.DateTime)}
		case "fromMillis":
			return c.timeAmount(call, owner, sel.Name, 1_000_000)
		}
	}
	if owner == ir.Time {
		for _, unit := range ir.TimeUnits {
			if unit.Constructor != "" && unit.Constructor == sel.Name {
				return c.timeAmount(call, owner, sel.Name, unit.Nanoseconds)
			}
		}
	}
	if hint := oldTimeNames[sel.Name]; hint != "" {
		c.errf(sel.Pos, "usa %s:%s", owner, hint)
	} else if owner == ir.Time && inaccurateTime(sel.Name) {
		c.errf(sel.Pos, "un mes o un año de Time es un promedio; tráelo con extend { Time:%s } from \"zr:time/inaccurate\"", sel.Name)
	} else {
		c.errf(sel.Pos, "%s no tiene la función asociada %s", owner, sel.Name)
	}
	return bad
}

func (c *checker) timeAmount(call *syntax.Call, owner *ir.TimeType, name string, unit int64) ir.Expr {
	if len(call.Args) != 1 {
		c.errf(call.Pos, "%s:%s pide un entero", owner, name)
		return bad
	}
	x := c.expr(call.Args[0], ir.I128)
	if x.Type() == ir.Invalid {
		return bad
	}
	if !ir.IsInt(x.Type()) {
		c.errf(call.Args[0].ExprPos(), "%s:%s necesita un entero; llegó %s", owner, name, x.Type())
		return bad
	}
	return &ir.TimeCall{X: x, Unit: unit, T: owner}
}

// dateFrom ordena los campos con nombre. El año, el mes y el día no tienen un
// valor que se pueda suponer; lo demás empieza en cero.
func (c *checker) dateFrom(call *syntax.Call) ir.Expr {
	const usage = "DateTime:from pide { year, month, day } y, si hace falta, hour, minute, second, milli, micro y nano"
	if len(call.Args) != 1 {
		c.errf(call.Pos, usage)
		return bad
	}
	_, literal := unparen(call.Args[0]).(*syntax.GroupLit)
	if _, bound := c.groupBinding(call.Args[0]); !literal && !bound {
		c.errf(call.Args[0].ExprPos(), usage)
		return bad
	}
	args := make([]ir.Expr, len(ir.DateFields))
	valid := true
	for _, field := range c.optionFields(call.Args[0]) {
		i := slices.Index(ir.DateFields, field.Name)
		if i < 0 || args[i] != nil {
			c.errf(field.Pos, "campo %s repetido o desconocido; "+usage, field.Name)
			valid = false
			continue
		}
		value := field.Value
		if value == nil {
			value = &syntax.Selector{Pos: field.Pos, Name: field.Name, X: call.Args[0]}
		}
		args[i] = c.expr(value, ir.I64)
		args[i] = widenNumber(args[i], ir.I64)
		c.assignable(args[i], ir.I64, field.Pos)
	}
	for i := range args {
		if args[i] != nil {
			continue
		}
		if i < 3 {
			if valid {
				c.errf(call.Pos, "falta %s; "+usage, ir.DateFields[i])
			}
			return bad
		}
		args[i] = &ir.Const{T: ir.I64, Text: "0"}
	}
	return &ir.DateCall{Name: "from", Args: args, T: ir.ResultOf(ir.DateTime)}
}

func (c *checker) timeReader(call *syntax.Call, sel *syntax.Selector, recv ir.Expr, explicit []*syntax.TypeExpr) ir.Expr {
	if len(explicit) > 0 {
		c.errf(sel.Pos, "%s no es genérica; quita <…>", sel.Name)
		return bad
	}
	switch sel.Name {
	case "add":
		if len(call.Args) != 1 {
			c.errf(call.Pos, "add() pide un Time")
			return bad
		}
		x := c.expr(call.Args[0], ir.Time)
		if x.Type() != ir.Time {
			c.assignable(x, ir.Time, call.Args[0].ExprPos())
			return bad
		}
		return &ir.Binary{Op: "+", X: recv, Y: x, T: recv.Type()}
	case "addMonths", "addYears":
		return c.dateAdd(call, sel, recv)
	}
	if len(call.Args) > 0 {
		c.errf(call.Pos, "%s() no recibe argumentos", sel.Name)
		return bad
	}
	if recv.Type() == ir.DateTime {
		switch sel.Name {
		case "years", "totalMonths", "totalYears":
			t := ir.I128
			if sel.Name == "years" {
				t = ir.I64
			}
			return &ir.DateCall{Name: sel.Name, X: recv, T: t}
		case "months", "days", "yearDays":
			return &ir.DateCall{Name: sel.Name, X: recv, T: ir.I32}
		}
	}
	for _, unit := range ir.TimeUnits {
		switch sel.Name {
		case unit.Reader:
			return &ir.TimeCall{X: recv, Unit: unit.Nanoseconds, Cycle: unit.Cycle, T: ir.I32}
		case unit.Total:
			return &ir.TimeCall{X: recv, Unit: unit.Nanoseconds, T: ir.I128}
		}
	}
	return bad
}

func (c *checker) dateAdd(call *syntax.Call, sel *syntax.Selector, recv ir.Expr) ir.Expr {
	if len(call.Args) != 1 && len(call.Args) != 2 {
		c.errf(call.Pos, "%s() pide un entero y, si hace falta, { overflow }", sel.Name)
		return bad
	}
	n := widenNumber(c.expr(call.Args[0], ir.I64), ir.I64)
	c.assignable(n, ir.I64, call.Args[0].ExprPos())
	out := &ir.DateCall{Name: sel.Name, X: recv, Args: []ir.Expr{n}, T: ir.DateTime}
	if len(call.Args) == 2 {
		group, ok := unparen(call.Args[1]).(*syntax.GroupLit)
		if !ok || len(group.Fields) != 1 || group.Fields[0].Name != "overflow" {
			c.errf(call.Args[1].ExprPos(), "%s() necesita un space { overflow: \"cap\" } o { overflow: \"carry\" }", sel.Name)
			return bad
		}
		lit, ok := unparen(group.Fields[0].Value).(*syntax.StringLit)
		text := ""
		if ok && len(lit.Parts) == 1 && lit.Parts[0].Expr == nil {
			text = lit.Parts[0].Lit
		}
		if text != "cap" && text != "carry" {
			c.errf(group.Fields[0].Pos, "overflow es \"cap\", que corta en el último día, o \"carry\", que pasa los días que faltan")
			return bad
		}
		out.Carry = text == "carry"
	}
	return out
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
		if ir.IsMoment(owner) && sel.Name == "now" || owner == ir.DateTime && sel.Name == "fromMillis" {
			return owner
		}
		if owner == ir.DateTime && (sel.Name == "from" || sel.Name == "parse") {
			return ir.ResultOf(owner)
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
		c.errf(call.Pos, "Async:until pide una condición () => bool y un space de opciones { timeout } o { cancel }")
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
	var opts ir.WaitOptions
	if len(call.Args) == 2 {
		opts = c.waitOptions(call.Args[1], "Async:until")
	}
	out := &ir.TaskUntil{Condition: condition, WaitOptions: opts}
	if c.taskPositions != nil {
		c.taskPositions[out] = call.Pos
	}
	return out
}
