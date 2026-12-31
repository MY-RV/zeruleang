package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
	"strings"
)

var operatorProtocol = map[string]string{
	"+": "[+]", "-": "[-]", "*": "[*]", "/": "[/]", "%": "[%]",
	"&": "[&]", "|": "[|]", "^": "[^]", "<<": "[<<]", ">>": "[>>]",
}

const iteratorNextSignature = "&next(): (T, bool)"
const iteratorMissingEndValue = "after finishing, it has no value to yield from next"

func (c *checker) invocableField(owner ir.Type, name string) *ir.Field {
	st, ok := owner.(*ir.Struct)
	if !ok {
		return nil
	}
	field := st.FieldByName(name)
	if field == nil {
		return nil
	}
	t := field.Type
	if opt, ok := t.(*ir.Optional); ok {
		t = opt.Elem
	}
	if t.Kind() == ir.KFunction || c.method(t, "[call]", false) != nil {
		return field
	}
	return nil
}

func compilerSequence(t ir.Type) bool {
	if cursor, ok := t.(*ir.Iterator); ok {
		return cursor.Traversal || cursor.Iterable
	}
	if param, ok := t.(*ir.TypeParam); ok {
		return param.Has("Iterable") && !param.Has("Iterator")
	}
	return ir.CollectionElement(t) != nil || ir.LazyCursorElem(t) != nil || t == ir.TextRunes || ir.IsText(t) || t.Kind() == ir.KArray
}

func bitOperator(op string) bool {
	switch strings.TrimSuffix(op, "=") {
	case "&", "|", "^", "<<", ">>":
		return true
	}
	return false
}

func builtinOperator(t ir.Type, op string) bool {
	if bitOperator(op) {
		return ir.IsBitInteger(t) || t == ir.Bool && !ir.IsShift(op)
	}
	return ir.IsNumeric(t) || t == ir.String && (op == "+" || op == "+=")
}

func (c *checker) protocolSignature(fn *ir.Func, p syntax.Pos) {
	n := fn.Name
	self := selfType(fn.Owner)
	valid := true
	if len(fn.TypeParams) > 0 || fn.Associated {
		c.errf(p, "a protocol cannot be associated or generic; move the types to the struct")
		return
	}
	switch n {
	case "[lock]":
		valid = fn.Receiver != nil && fn.Receiver.Mode == "" && len(fn.Params) == 1 && fn.Params[0].Type == ir.LockOptionsType && fn.Params[0].Mode == "" && fn.Ret == ir.ResultOf(ir.ActiveLock) && fn.UnsafeLevel == ir.UnsafeNone
		if fn.Vis != "pub" {
			c.errf(p, "[lock] needs pub visibility to satisfy Lockeable")
		}
	case "[clone]":
		valid = (self.Kind() == ir.KStruct || self.Kind() == ir.KEnum) && fn.Receiver != nil && fn.Receiver.Mode == "" && len(fn.Params) == 0 && fn.Ret == self && fn.UnsafeLevel == ir.UnsafeNone
		if !valid {
			c.errf(p, "invalid signature for [clone]; use %s.[clone](): %s with a read receiver and without unsafe", self, self)
			return
		}
	case "[text]":
		valid = len(fn.Params) == 0 && fn.Ret == ir.String && fn.Receiver.Mode == ""
	case "[==]", "[<]":
		valid = len(fn.Params) == 1 && fn.Params[0].Type == self && fn.Params[0].Mode == "" && fn.Ret == ir.Bool && fn.Receiver.Mode == ""
	case "[iterator]":
		valid = len(fn.Params) == 0 && fn.Ret != ir.Void && fn.Receiver.Mode == ""
	case "[dispose]":
		if fn.UnsafeLevel != ir.UnsafeNone {
			c.errf(p, "[dispose] cannot be marked unsafe; automatic cleanup needs a safe signature")
		}
		_, receipt := fn.Ret.(*ir.Async)
		valid = len(fn.Params) == 0 && (fn.Ret == ir.Void || receipt) && fn.Receiver.Mode == ""
	case "[call]":
		return
	case "[[]]":
		valid = len(fn.Params) > 0 && fn.Ret != ir.Void && (fn.Receiver.Mode == "" || fn.Receiver.Mode == "&" && fn.ReturnBorrow != nil && fn.ReturnBorrow.Mutable)
		if !valid {
			c.errf(p, "invalid signature for [[]]; use %s.[[]](…): T or &%s.[[]](…): &T", fn.Owner, fn.Owner)
			return
		}
	case "[-u]", "[!]", "[~]":
		valid = len(fn.Params) == 0 && fn.Ret != ir.Void && fn.Receiver.Mode == ""
	default:
		if _, yes := operatorProtocol[strings.Trim(n, "[]")]; yes {
			valid = len(fn.Params) == 1 && fn.Ret != ir.Void && fn.Receiver.Mode == ""
		} else {
			c.errf(p, "protocol %s cannot be overloaded; use a regular method", n)
			return
		}
	}
	if !valid {
		c.errf(p, "invalid signature for %s; check parameters, return type, and read receiver", n)
	}
}
func (c *checker) protocolCall(fn *ir.Func, recv ir.Expr, args []ir.Expr, p syntax.Pos) ir.Expr {
	if fn == nil {
		return bad
	}
	c.checkUnsafeCall(fn, p)
	c.memberVisible(fn.Vis, fn.Owner, p, "protocol "+fn.Name)
	if len(args) != len(fn.Params) {
		c.errf(p, "%s takes %d arguments", fn.Name, len(fn.Params))
		return bad
	}
	for i, a := range args {
		c.assignable(a, fn.Params[i].Type, p)
		if fn.Params[i].Mode == "*" {
			args[i] = c.consume(a, transferPurpose{kind: moveArgument, name: fn.Name}, p)
		} else if fn.Params[i].Mode == "&" {
			c.mutable(a, p)
		}
	}
	return &ir.Call{Func: fn, Receiver: recv, Args: args}
}
func (c *checker) protocolBinary(op string, x, y ir.Expr, p syntax.Pos) ir.Expr {
	name := operatorProtocol[op]
	ordering := op == "<" || op == ">" || op == "<=" || op == ">="
	if ordering {
		name = "[<]"
	}
	if op == "==" || op == "!=" {
		name = "[==]"
	}
	fn := c.method(x.Type(), name, false)
	if fn == nil {
		return nil
	}
	if len(fn.Params) != 1 {
		return bad
	}
	c.checkUnsafeCall(fn, p)
	c.memberVisible(fn.Vis, x.Type(), p, "protocol "+fn.Name)
	c.assignable(y, fn.Params[0].Type, p)
	if fn.Params[0].Mode == "*" {
		y = c.consume(y, transferPurpose{kind: moveArgument, name: fn.Name}, p)
	} else if fn.Params[0].Mode == "&" {
		c.mutable(y, p)
	}
	ret := fn.Ret
	if ordering || op == "==" || op == "!=" {
		ret = ir.Bool
	}
	return &ir.Binary{Op: op, X: x, Y: y, T: ret, Protocol: fn}
}
func (c *checker) iterElement(t ir.Type, iterable bool) ir.Type {
	if iterable && ir.CollectionElement(t) != nil {
		return ir.CollectionElement(t)
	}
	if t == ir.TextRunes {
		if iterable {
			return nil
		}
		return ir.Rune
	}
	if ir.IsText(t) && t != ir.UTF && iterable {
		return ir.TextUnit(t)
	}
	if s, ok := t.(*ir.Yield); ok {
		if !iterable {
			return s.Elem
		}
		return nil
	}
	if a, ok := t.(*ir.Array); ok {
		if iterable {
			return a.Elem
		}
		return nil
	}
	if it, ok := t.(*ir.Iterator); ok {
		if iterable && !it.Iterable {
			return nil
		}
		return it.Elem
	}
	if tp, ok := t.(*ir.TypeParam); ok {
		for _, b := range tp.Constraints {
			if b.Name == "Iterable" || b.Name == "Iterator" && !iterable {
				return b.Elem
			}
		}
		return nil
	}
	if iterable {
		fn := c.method(t, "[iterator]", false)
		if fn != nil {
			if fn.Ret == t {
				return nil
			}
			return c.iterElement(fn.Ret, false)
		}
		return nil
	}
	return ir.NextElement(c.method(t, "next", false))
}

func (c *checker) invalidIteratorNext(t ir.Type, p syntax.Pos) bool {
	next := c.method(t, "next", false)
	if next == nil || ir.NextElement(next) != nil {
		return false
	}
	c.errf(p, "%s.next must have signature %s", t, iteratorNextSignature)
	return true
}

func (c *checker) coerceIterator(x ir.Expr, want ir.Type, p syntax.Pos) ir.Expr {
	t, ok := want.(*ir.Iterator)
	if !ok || x.Type() == want || x.Type() == ir.Invalid {
		return x
	}
	if !t.Iterable && compilerSequence(x.Type()) {
		c.errf(p, "use a for loop with a value of type %s: %s; it cannot be stored as %s", x.Type(), iteratorMissingEndValue, want)
		return bad
	}
	if c.waitingIterator(x.Type(), t.Iterable) {
		c.errf(p, "%s needs synchronous, cloneable iteration; keep the concrete type and iterate with for", want)
		return bad
	}
	if elem := c.iterElement(x.Type(), t.Iterable); elem != t.Elem {
		if elem == nil && !t.Iterable && c.invalidIteratorNext(x.Type(), p) {
			return bad
		}
		return x
	}
	if !c.checkIteration(x.Type(), t.Iterable, p, t.String()) {
		return bad
	}
	contract := "Iterator"
	if t.Iterable {
		contract = "Iterable"
	}
	c.syncClone(x.Type(), p)
	c.protocolArgument(x.Type(), contract, false, p)
	return &ir.IteratorValue{X: c.consumeCursor(x, transferPurpose{kind: moveIterator}, p), T: t}
}

func (c *checker) waitingIterator(t ir.Type, iterable bool) bool {
	if ir.LazyCursorElem(t) != nil {
		return true
	}
	if iterable {
		if factory := c.method(t, "[iterator]", false); factory != nil {
			return ir.LazyCursorElem(factory.Ret) != nil
		}
	}
	return false
}

func (c *checker) compoundProtocol(t ir.Type, op string, value ir.Expr, p syntax.Pos) *ir.Func {
	if op == "=" || op == "" {
		return nil
	}
	fn := c.method(t, operatorProtocol[op[:len(op)-1]], false)
	if fn == nil {
		return nil
	}
	c.memberVisible(fn.Vis, t, p, "protocol "+fn.Name)
	if fn.Ret != t {
		c.errf(p, "%s must return %s to use %s", fn.Name, t, op)
	}
	return fn
}

func (c *checker) binaryOperands(e *syntax.Binary, want ir.Type) (ir.Expr, ir.Expr) {
	name := operatorProtocol[binOps[e.Op]]
	switch e.Op {
	case syntax.EQL, syntax.NEQ:
		name = "[==]"
	case syntax.LSS, syntax.GTR, syntax.LEQ, syntax.GEQ:
		name = "[<]"
	}
	if !isUntyped(e.X) {
		if left := c.typeHint(e.X); left == ir.Time && (e.Op == syntax.MUL || e.Op == syntax.QUO) {
			x := c.expr(e.X, ir.Time)
			defer c.hold(x)()
			return x, c.expr(e.Y, ir.I128)
		}
		if fn := c.method(c.typeHint(e.X), name, false); fn != nil && len(fn.Params) == 1 {
			x := c.expr(e.X, want)
			defer c.hold(x)()
			y := c.expr(e.Y, fn.Params[0].Type)
			return x, y
		}
	}
	if ir.IsShift(binOps[e.Op]) {
		// La cantidad no determina el tipo del operando izquierdo.
		if !isUntyped(e.X) || !ir.IsInt(want) {
			want = ir.Invalid
		}
		return c.expr(e.X, want), c.expr(e.Y, ir.Invalid)
	}
	if ir.IsNumeric(want) && (!isUntyped(e.X) || !isUntyped(e.Y)) {
		want = ir.Invalid
	}
	return c.checkOperands(e.X, e.Y, want, true)
}
func (c *checker) compoundWant(t ir.Type, op string) ir.Type {
	if op != "=" && op != "" {
		if fn := c.method(t, operatorProtocol[op[:len(op)-1]], false); fn != nil && len(fn.Params) == 1 {
			return fn.Params[0].Type
		}
	}
	if ir.IsShift(op) {
		return ir.Invalid
	}
	return t
}

func (c *checker) compoundValue(t ir.Type, op string, value ir.Expr, p syntax.Pos) ir.Expr {
	if op != "=" && op != "" {
		if fn := c.method(t, operatorProtocol[op[:len(op)-1]], false); fn != nil && len(fn.Params) == 1 {
			c.checkUnsafeCall(fn, p)
			if fn.Params[0].Mode == "*" {
				return c.consume(value, transferPurpose{kind: moveArgument, name: fn.Name}, p)
			}
			if fn.Params[0].Mode == "&" {
				c.mutable(value, p)
			}
			return value
		}
	}
	if ir.IsShift(op) && ir.IsBitInteger(t) {
		c.checkShift(t, value, p)
	}
	if (op == "/=" || op == "%=") && ir.IsInt(t) {
		c.checkDivisor(value, p)
	}
	return value
}

func (c *checker) textProtocol(t ir.Type) *ir.Func {
	if opt, ok := t.(*ir.Optional); ok {
		t = opt.Elem
	}
	if f := c.method(t, "[text]", false); f != nil {
		return f
	}
	// Imprimir un Error llama al mismo método que escribir e.errmsg().
	// Su efecto se conoce al estabilizar el despacho de las interfaces.
	if ir.IsError(t) {
		return c.errorType.Methods[0]
	}
	if tp, ok := t.(*ir.TypeParam); ok && tp.Has("Textable") {
		return textableMethod(tp)
	}
	return nil
}

// checkIteration comprueba una llamada concreta o las firmas de un contrato
// que podrá invocar el iterador fuera del bloque donde se obtuvo.
func (c *checker) checkIteration(t ir.Type, iterable bool, p syntax.Pos, contract string) bool {
	if iterable && contract != "" && directCollection(t) {
		// Al borrar el tipo, el cursor entrega elementos propios. Solo se
		// pueden repetir las entradas cuyas partes se copian sin llamar a clone.
		if ir.IsCollection(t) {
			args := t.(*ir.Struct).Args
			if ir.IsCopy(args[0]) && (len(args) == 1 || ir.IsCopy(args[1])) {
				return true
			}
		}
		c.errf(p, "%s cannot yield owned elements as %s; use the collection directly or a free generic function", t, contract)
		return false
	}
	name := "next"
	if iterable {
		name = "[iterator]"
	}
	fn := c.method(t, name, false)
	if fn == nil {
		return true
	}
	if contract == "" {
		c.checkUnsafeCall(fn, p)
	} else if !c.safeProtocol(fn, contract, p) {
		return false
	}
	if iterable {
		c.memberVisible(fn.Vis, t, p, "protocol [iterator]")
		return c.checkIteration(fn.Ret, false, p, contract)
	}
	c.memberVisible(fn.Vis, t, p, "method next")
	return true
}
