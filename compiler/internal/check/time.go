package check

import (
	"slices"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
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
var oldTimeReaders = map[string]string{"ns": "Nanos", "us": "Micros", "ms": "Millis"}

func oldTimeConstructor(owner ir.Type, name string) string {
	if owner == ir.DateTime && name == "asMs" {
		return "DateTime:fromMillis"
	}
	if owner == ir.Time {
		switch name {
		case "asNs":
			return "Time:asNanos"
		case "asUs":
			return "Time:asMicros"
		case "asMs":
			return "Time:asMillis"
		}
	}
	return ""
}

func inaccurateTime(name string) bool {
	return name == "asMonths" || name == "asYears"
}

func timeHint(owner ir.Type, name string, argc int) string {
	if !ir.IsTime(owner) {
		return ""
	}
	if unit := oldTimeReaders[name]; unit != "" {
		return "; use " + strings.ToLower(unit) + " or total" + unit
	}
	if argc == 0 && strings.HasPrefix(name, "as") {
		if unit := oldTimeReaders[strings.ToLower(name[2:])]; unit != "" {
			return "; use ." + strings.ToLower(unit) + "() or .total" + unit + "()"
		}
	}
	if hint := oldTimeConstructor(owner, name); hint != "" {
		return "; use " + hint
	}
	if owner == ir.Time && slices.Contains([]string{"days", "months", "years", "yearDays"}, name) {
		total := name
		if name == "yearDays" {
			total = "days"
		}
		return "; use total" + strings.ToUpper(total[:1]) + total[1:] + ", or bring it in with extend { " + name + " } from \"zr:time/inaccurate\""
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
		c.errf(sel.Pos, "%s:%s takes no type arguments", owner, sel.Name)
		return bad
	}
	if ir.IsMoment(owner) && sel.Name == "now" {
		if len(call.Args) != 0 {
			c.errf(call.Pos, "%s:now() takes no arguments", owner)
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
				c.errf(call.Pos, "DateTime:parse needs a text")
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
	if hint := oldTimeConstructor(owner, sel.Name); hint != "" {
		c.errf(sel.Pos, "%s has no associated function %s; use %s", owner, sel.Name, hint)
	} else if unit := oldTimeReaders[sel.Name]; unit != "" {
		c.errf(sel.Pos, "%s is not an associated function; use .%s() or .total%s() on a %s value", sel.Name, strings.ToLower(unit), unit, owner)
	} else if owner == ir.Time && inaccurateTime(sel.Name) {
		c.errf(sel.Pos, "a month or a year of Time is an average; bring it in with extend { Time:%s } from \"zr:time/inaccurate\"", sel.Name)
	} else {
		c.errf(sel.Pos, "%s has no associated function %s", owner, sel.Name)
	}
	return bad
}

func (c *checker) timeAmount(call *syntax.Call, owner *ir.TimeType, name string, unit int64) ir.Expr {
	if len(call.Args) != 1 {
		c.errf(call.Pos, "%s:%s takes an integer", owner, name)
		return bad
	}
	x := c.expr(call.Args[0], ir.I128)
	if x.Type() == ir.Invalid {
		return bad
	}
	if !ir.IsInt(x.Type()) {
		c.errf(call.Args[0].ExprPos(), "%s:%s needs an integer; got %s", owner, name, x.Type())
		return bad
	}
	return &ir.TimeCall{X: x, Unit: unit, T: owner}
}

// dateFrom ordena los campos con nombre. El año, el mes y el día no tienen un
// valor que se pueda suponer; lo demás empieza en cero.
func (c *checker) dateFrom(call *syntax.Call) ir.Expr {
	const usage = "DateTime:from needs { year, month, day } and, if needed, hour, minute, second, milli, micro and nano"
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
			c.errf(field.Pos, "repeated or unknown field %s; "+usage, field.Name)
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
				c.errf(call.Pos, "missing %s; "+usage, ir.DateFields[i])
			}
			return bad
		}
		args[i] = &ir.Const{T: ir.I64, Text: "0"}
	}
	return &ir.DateCall{Name: "from", Args: args, T: ir.ResultOf(ir.DateTime)}
}

func (c *checker) timeReader(call *syntax.Call, sel *syntax.Selector, recv ir.Expr, explicit []*syntax.TypeExpr) ir.Expr {
	if len(explicit) > 0 {
		c.errf(sel.Pos, "%s is not generic; remove <…>", sel.Name)
		return bad
	}
	switch sel.Name {
	case "add":
		if len(call.Args) != 1 {
			c.errf(call.Pos, "add() needs a Time")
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
		c.errf(call.Pos, "%s() takes no arguments", sel.Name)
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
		c.errf(call.Pos, "%s() needs an integer and, if needed, { overflow }", sel.Name)
		return bad
	}
	n := widenNumber(c.expr(call.Args[0], ir.I64), ir.I64)
	c.assignable(n, ir.I64, call.Args[0].ExprPos())
	out := &ir.DateCall{Name: sel.Name, X: recv, Args: []ir.Expr{n}, T: ir.DateTime}
	if len(call.Args) == 2 {
		group, ok := unparen(call.Args[1]).(*syntax.GroupLit)
		if !ok || len(group.Fields) != 1 || group.Fields[0].Name != "overflow" {
			c.errf(call.Args[1].ExprPos(), "%s() needs a space { overflow: \"cap\" } or { overflow: \"carry\" }", sel.Name)
			return bad
		}
		lit, ok := unparen(group.Fields[0].Value).(*syntax.StringLit)
		text := ""
		if ok && len(lit.Parts) == 1 && lit.Parts[0].Expr == nil {
			text = lit.Parts[0].Lit
		}
		if text != "cap" && text != "carry" {
			c.errf(group.Fields[0].Pos, "overflow is \"cap\", which stops at the last day, or \"carry\", which moves the missing days on")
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
		c.errf(e.Pos, "%s does not apply to %s and %s", op, x.Type(), y.Type())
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
		c.errf(sel.Pos, "sleep is not generic; remove <…>")
		return bad
	}
	if len(call.Args) != 1 {
		c.errf(call.Pos, "sleep takes a Time")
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
	c.errf(pos, "Async:until condition cannot wait; use a condition that returns bool without waiting")
	return true
}

func (c *checker) untilArity(call *syntax.Call) bool {
	if len(call.Args) < 1 || len(call.Args) > 2 {
		c.errf(call.Pos, "Async:until takes a () => bool condition and an options argument group { timeout } or { cancel }")
		return false
	}
	return true
}

func (c *checker) taskUntil(call *syntax.Call, sel *syntax.Selector, explicit []*syntax.TypeExpr) ir.Expr {
	if len(explicit) > 0 {
		c.errf(sel.Pos, "until is not generic; remove <…>")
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
