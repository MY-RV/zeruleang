package check

import (
	"fmt"
	"github.com/my-rv/zeruleang/internal/adapter"
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
	"math/big"
	"strconv"
	"strings"
)

func (c *checker) cond(e syntax.Expr) ir.Expr {
	x := c.conditionOperand(e)
	if truth, known := c.constantTruth(x); known {
		when := "nunca"
		if truth {
			when = "siempre"
		}
		c.warnf(e.ExprPos(), "esta condición %s se cumple; quítala o revisa la prueba", when)
	}
	return x
}

func (c *checker) conditionOperand(e syntax.Expr) ir.Expr {
	if b, ok := unparen(e).(*syntax.Binary); ok && (b.Op == syntax.LAND || b.Op == syntax.LOR) {
		return c.logicalBinary(b, c.conditionOperand)
	}
	if _, ok := unparen(e).(*syntax.NilLit); ok {
		return &ir.Const{T: ir.Bool, Text: "false"}
	}
	x := c.readShared(c.optionalExpr(e), e.ExprPos())
	switch x.Type().Kind() {
	case ir.KBool, ir.KInvalid, ir.KNever:
		return x
	case ir.KOptional:
		if elem := x.Type().(*ir.Optional).Elem; conditionCanFail(elem) && elem != ir.Bool {
			return &ir.ChoiceTruth{X: x}
		}
		return optionalTruth(x)
	case ir.KUnion:
		if conditionCanFail(x.Type()) {
			return &ir.ChoiceTruth{X: x}
		}
	case ir.KTypeParam:
		if !ir.IsText(x.Type()) && !x.Type().(*ir.TypeParam).Has("Ordered") {
			c.errf(e.ExprPos(), "todavía no: condición de tipo genérico; comprueba el valor explícitamente")
			return bad
		}
	case ir.KVoid:
		c.errf(e.ExprPos(), "la condición necesita un valor; usa una expresión con resultado")
		return bad
	}
	return &ir.AlwaysTrue{X: x}
}

func conditionCanFail(t ir.Type) bool {
	switch u := t.(type) {
	case *ir.Optional:
		return true
	case *ir.Union:
		for _, member := range u.Members {
			if lit, ok := member.Literal.(*ir.Const); ok && member.Type == ir.Bool {
				if lit.Text == "false" {
					return true
				}
			} else if member.Literal == nil && conditionCanFail(member.Type) {
				return true
			}
		}
	}
	return t == ir.Bool
}

func (c *checker) logicalCond(e syntax.Expr) ir.Expr {
	x := c.readShared(c.optionalExpr(e), e.ExprPos())
	if x.Type().Kind() == ir.KOptional {
		return optionalTruth(x)
	}
	if t := x.Type(); t != ir.Bool && t != ir.Invalid {
		c.errf(e.ExprPos(), "la condición debe ser bool o T?, es %s (zerulean no convierte números a bool)", t)
	}
	return x
}

func (c *checker) logicalBinary(e *syntax.Binary, operand func(syntax.Expr) ir.Expr) ir.Expr {
	x := operand(e.X)
	before := c.st.copy()
	c.facts(e.X, e.Op == syntax.LAND)
	y := operand(e.Y)
	if c.logicalFacts == nil {
		c.logicalFacts = map[*syntax.Binary]optionalFacts{}
	}
	c.logicalFacts[e] = optionalFacts{vars: c.st.known, fields: c.st.fields}
	c.st = merge(before, c.st)
	return &ir.Binary{Op: binOps[e.Op], X: x, Y: y, T: ir.Bool}
}

func optionalTruth(x ir.Expr) ir.Expr {
	if o, ok := x.Type().(*ir.Optional); ok {
		if o.Elem == ir.Bool {
			return &ir.OptionalTruth{X: x}
		}
		return &ir.HasValue{X: x}
	}
	return x
}

// optionalExpr conserva el tipo declarado para preguntas sobre presencia.
func (c *checker) optionalExpr(e syntax.Expr) ir.Expr {
	if ix, ok := unparen(e).(*syntax.Index); ok {
		return c.index(ix)
	}
	if sel, ok := unparen(e).(*syntax.Selector); ok && !sel.Optional {
		x := c.field(sel, true)
		if unwrap, ok := x.(*ir.Unwrap); ok {
			return unwrap.X
		}
		return x
	}
	if id, ok := unparen(e).(*syntax.Ident); ok {
		if vi := c.lookup(id.Name); vi != nil && vi.v.Type.Kind() == ir.KOptional {
			c.use(vi, id.Pos)
			c.checkLoans(vi.v, "", "", id.Pos)
			x := &ir.VarRef{Var: vi.v}
			if c.innerPresence(vi.v) {
				return &ir.Unwrap{X: x}
			}
			return x
		}
	}
	return c.expr(e, ir.Invalid)
}

func (c *checker) innerPresence(v *ir.Var) bool {
	o, ok := v.Type.(*ir.Optional)
	return ok && o.Elem.Kind() == ir.KOptional && c.st.known[localPresence{v: v}]
}

func (c *checker) refineLocal(v *ir.Var) ir.Expr {
	if narrowed := c.narrowed(fieldPlace{v: v}); narrowed != nil {
		return &ir.VarRef{Var: narrowed}
	}
	var x ir.Expr = &ir.VarRef{Var: v}
	if o, ok := v.Type.(*ir.Optional); ok && c.st.known[localPresence{v: v}] {
		x = &ir.Unwrap{X: x}
		if o.Elem.Kind() == ir.KOptional && c.st.known[localPresence{v: v, inner: true}] {
			x = &ir.Unwrap{X: x}
		}
	}
	return x
}

func (c *checker) assignable(x ir.Expr, want ir.Type, p syntax.Pos) {
	got := x.Type()
	if source, ok := got.(*ir.Ref); ok {
		if target, ok := want.(*ir.Ref); ok && source.Elem == target.Elem && !target.Auto {
			return
		}
	}
	if g, ok := got.(*ir.Function); ok {
		if w, ok := want.(*ir.Function); ok {
			if functionFits(g, w) {
				return
			}
			if capability(g.Mode) > capability(w.Mode) {
				c.errf(p, "la arrow necesita %s en su tipo de función: modifica o entrega capturas; usa %s%s", g.Mode, g.Mode, w)
				return
			}
		}
	}
	if got == ir.Invalid || want == ir.Invalid || got == ir.Never || got == want {
		return
	}
	if o, ok := want.(*ir.Optional); ok && o.Elem == got {
		return
	}
	if _, ok := got.(*ir.Optional); ok {
		c.emptyError(x, p)
		return
	}
	numericTarget := want
	if o, ok := want.(*ir.Optional); ok {
		numericTarget = o.Elem
	}
	if ir.IsNumeric(got) && ir.IsNumeric(numericTarget) {
		c.errf(p, "esperaba %s, llegó %s; %s", want, got, numericHint(x, numericTarget))
		return
	}
	c.errf(p, "esperaba %s, llegó %s", want, got)
}

func (c *checker) emptyError(x ir.Expr, p syntax.Pos) {
	if ref, ok := x.(*ir.VarRef); ok {
		c.errf(p, "%s puede estar vacío; revisa %s != nil antes", ref.Var.Name, ref.Var.Name)
	} else {
		c.errf(p, "el valor puede estar vacío; revisa != nil antes")
	}
}

// facts agrega las pruebas verdaderas en el camino elegido.
func (c *checker) facts(e syntax.Expr, truth bool) {
	switch e := unparen(e).(type) {
	case *syntax.Selector:
		if !truth {
			if t, ok := c.field(e, false).Type().(*ir.Optional); ok && conditionCanFail(t.Elem) {
				return
			}
		}
		c.fieldPresence(e, truth)
	case *syntax.Ident:
		vi := c.lookup(e.Name)
		if vi != nil {
			if o, ok := vi.v.Type.(*ir.Optional); ok && conditionCanFail(o.Elem) && !truth {
				return
			}
		}
		c.presence(e, truth)
	case *syntax.Unary:
		if e.Op == syntax.NOT {
			c.facts(e.X, !truth)
		}
	case *syntax.Binary:
		if e.Op == syntax.LAND && truth || e.Op == syntax.LOR && !truth {
			// El operando derecho pudo invalidar las pruebas del izquierdo.
			proven := c.logicalFacts[e]
			for v, present := range proven.vars {
				c.st.known[v] = present
			}
			if c.st.fields == nil && len(proven.fields) != 0 {
				c.st.fields = map[fieldPlace]bool{}
			}
			for field, present := range proven.fields {
				c.st.fields[field] = present
			}
			c.facts(e.Y, truth)
			return
		}
		if e.Op != syntax.EQL && e.Op != syntax.NEQ {
			return
		}
		x, y := unparen(e.X), unparen(e.Y)
		if _, ok := x.(*syntax.NilLit); ok {
			x, y = y, x
		}
		if _, ok := y.(*syntax.NilLit); !ok {
			return
		}
		if id, ok := x.(*syntax.Ident); ok {
			c.presence(id, truth == (e.Op == syntax.NEQ))
		} else if sel, ok := x.(*syntax.Selector); ok {
			c.fieldPresence(sel, truth == (e.Op == syntax.NEQ))
		} else if ix, ok := x.(*syntax.Index); ok {
			if k, stable := c.readIndexPlace(ix); stable {
				c.setFieldPresence(k, truth == (e.Op == syntax.NEQ))
			}
		}
	}
}

func (c *checker) syntaxFieldPlace(e syntax.Expr) (fieldPlace, bool) {
	switch x := unparen(e).(type) {
	case *syntax.Ident:
		if vi := c.lookup(x.Name); vi != nil {
			return fieldPlace{v: vi.v}, true
		}
	case *syntax.Selector:
		if key, ok := c.syntaxFieldPlace(x.X); ok {
			if key.path != "" {
				key.path += "."
			}
			key.path += x.Name
			return key, true
		}
	}
	return fieldPlace{}, false
}

// A fixed index in a read-only array parameter denotes the same element at each read.
func (c *checker) readIndexPlace(ix *syntax.Index) (fieldPlace, bool) {
	key, ok := c.syntaxFieldPlace(ix.X)
	if !ok || key.path != "" || !key.v.Param || key.v.Mode != "" || len(ix.More) != 0 {
		return fieldPlace{}, false
	}
	if _, ok := key.v.Type.(*ir.Array); !ok {
		return fieldPlace{}, false
	}
	index, stable := c.stableIndex(ix.At)
	if !stable {
		return fieldPlace{}, false
	}
	key.path = "[" + index + "]"
	return key, true
}

func (c *checker) stableIndex(e syntax.Expr) (string, bool) {
	switch n := unparen(e).(type) {
	case *syntax.IntLit:
		return strings.ReplaceAll(n.Text, "_", "") + n.Suffix, true
	case *syntax.Ident:
		if vi := c.lookup(n.Name); vi != nil && vi.fixed && ir.IsInt(vi.v.Type) {
			return fmt.Sprintf("%p", vi.v), true
		}
		if k := c.constants[n.Name]; k != nil && k.T != nil && ir.IsInt(k.T) {
			return n.Name, true
		}
	case *syntax.Binary:
		if ir.IsInt(c.typeHint(n.X)) && ir.IsInt(c.typeHint(n.Y)) {
			a, ok := c.stableIndex(n.X)
			b, other := c.stableIndex(n.Y)
			if ok && other {
				return "(" + a + n.Op.String() + b + ")", true
			}
		}
	}
	return "", false
}

func (c *checker) fieldPresence(sel *syntax.Selector, present bool) {
	x := c.field(sel, false)
	f, ok := x.(*ir.FieldRef)
	if !ok || f.Type().Kind() != ir.KOptional {
		return
	}
	v, path := place(f)
	if v == nil || strings.Contains(path, "[]") || !f.Field.Fixed && (v.Param && v.Mode != "" || v.Borrowed || v.IsView) {
		return
	}
	c.setFieldPresence(fieldPlace{v, path}, present)
}

func (c *checker) setFieldPresence(key fieldPlace, present bool) {
	if c.st.fields == nil {
		c.st.fields = map[fieldPlace]bool{}
	}
	c.st.fields[key] = present
}

func (c *checker) presence(id *syntax.Ident, present bool) {
	vi := c.lookup(id.Name)
	if vi == nil || vi.v.Type.Kind() != ir.KOptional {
		return
	}
	inner := c.innerPresence(vi.v)
	c.st.known[localPresence{v: vi.v, inner: inner}] = present
	if !present && !inner {
		for link := range c.st.pairs {
			if link.absent == vi.v {
				c.st.known[localPresence{v: link.present}] = true
			}
		}
	}
}

var bad = &ir.Const{T: ir.Invalid}

func isUntyped(e syntax.Expr) bool {
	switch e := e.(type) {
	case *syntax.IntLit:
		return e.Suffix == ""
	case *syntax.FloatLit:
		return e.Suffix == ""
	case *syntax.Unary:
		return e.Op == syntax.SUB && isUntyped(e.X)
	case *syntax.Paren:
		return isUntyped(e.X)
	}
	return false
}

func isTextLiteral(e syntax.Expr) bool {
	_, ok := unparen(e).(*syntax.StringLit)
	return ok
}

// operands revisa dos lados; un literal sin sufijo toma el tipo del otro lado.
func (c *checker) operands(x, y syntax.Expr, want ir.Type) (ir.Expr, ir.Expr) {
	a, b := c.checkOperands(x, y, want, false)
	return widenOperands(a, b)
}

func (c *checker) checkOperands(x, y syntax.Expr, want ir.Type, hold bool) (ir.Expr, ir.Expr) {
	if isUntyped(x) && !isUntyped(y) || !ir.IsText(want) && isTextLiteral(x) && !isTextLiteral(y) && ir.IsText(c.typeHint(y)) {
		ye := c.readShared(c.expr(y, want), y.ExprPos())
		hint := ye.Type()
		if o, ok := hint.(*ir.Optional); ok {
			hint = o.Elem
		}
		return c.expr(x, hint), ye
	}
	if c.typeHint(y).Kind() == ir.KUnion && c.typeHint(x).Kind() != ir.KUnion {
		ye := c.readShared(c.expr(y, want), y.ExprPos())
		return c.expr(x, ye.Type()), ye
	}
	xe := c.readShared(c.expr(x, want), x.ExprPos())
	if hold && ir.IsOwned(xe.Type()) {
		defer c.hold(xe)()
	}
	hint := xe.Type()
	if o, ok := hint.(*ir.Optional); ok {
		hint = o.Elem
	}
	return xe, c.expr(y, hint)
}

var binOps = map[syntax.Kind]string{
	syntax.ADD: "+", syntax.SUB: "-", syntax.MUL: "*", syntax.QUO: "/", syntax.REM: "%",
	syntax.IDENTICAL: "===", syntax.EQL: "==", syntax.NEQ: "!=", syntax.LSS: "<", syntax.LEQ: "<=", syntax.GTR: ">",
	syntax.GEQ: ">=", syntax.AND: "&", syntax.OR: "|", syntax.XOR: "^", syntax.SHL: "<<", syntax.SHR: ">>", syntax.LAND: "&&", syntax.LOR: "||",
}

func (c *checker) expr(e syntax.Expr, want ir.Type) ir.Expr {
	if _, ok := unparen(e).(*syntax.NilLit); ok {
		if want.Kind() == ir.KOptional {
			return &ir.Nil{T: want}
		}
		c.errf(e.ExprPos(), "nil necesita un tipo opcional; anota el tipo T?")
		return bad
	}
	if coalesce, ok := unparen(e).(*syntax.Binary); ok && coalesce.Op == syntax.COALESCE {
		if _, nilLeft := unparen(coalesce.X).(*syntax.NilLit); nilLeft {
			y := c.consume(c.expr(coalesce.Y, want), "??", coalesce.Pos)
			if y.Type() == ir.Invalid {
				return bad
			}
			return &ir.Coalesce{X: &ir.Nil{T: ir.OptionalOf(y.Type())}, Y: y, T: y.Type()}
		}
	}
	hint := want
	if o, ok := want.(*ir.Optional); ok {
		switch unparen(e).(type) {
		case *syntax.Ternary, *syntax.CloneExpr, *syntax.BlockExpr, *syntax.UnsafeExpr, *syntax.SwitchExpr, *syntax.IfExpr, *syntax.ForExpr:
		default:
			hint = o.Elem
		}
	}
	if unionHint := c.unionHint(hint, e); unionHint != ir.Invalid {
		hint = unionHint
	}
	x := c.rawExpr(e, hint)
	if r, ok := x.Type().(*ir.Ref); ok && (hint == r.Elem || ir.CanWiden(r.Elem, hint)) {
		x = c.sharedAccess(x, e.ExprPos())
	}
	x = c.coerceIterator(x, hint, e.ExprPos())
	x = widenNumber(x, hint)
	x = c.promote(x, want, e.ExprPos())
	if o, ok := want.(*ir.Optional); ok {
		x = c.promote(x, o.Elem, e.ExprPos())
	}
	if expected, ok := want.(*ir.Group); ok {
		if got, ok := x.(*ir.GroupValue); ok && got.T != expected {
			x = c.matchGroup(got, expected, nil, e.ExprPos())
		}
	}
	if o, ok := want.(*ir.Optional); ok && x.Type() == o.Elem {
		return &ir.Some{X: x}
	}
	return x
}

func (c *checker) rawExpr(e syntax.Expr, want ir.Type) ir.Expr {
	switch e := e.(type) {
	case *syntax.TaskExpr:
		return c.task(e, want)
	case *syntax.Arrow:
		return c.arrowExpr(e, want)
	case *syntax.AsBindingsExpr:
		c.errf(e.Pos, "as {…} solo se usa en la cabecera de lock")
		return bad
	case *syntax.AsExpr:
		target := c.resolveType(e.Target)
		if ir.IsText(target) {
			return c.textAs(e, target)
		}
		if ir.IsNumeric(target) {
			return c.numberAs(e, target)
		}
		if a, ok := target.(*ir.Array); ok && a.Len != nil {
			return c.fixedArrayAs(e, a)
		}
		u, ok := target.(*ir.Union)
		if !ok {
			c.errf(e.Pos, "as necesita una unión literal; usa un type de literales")
			return bad
		}
		if !u.LiteralOnly() {
			c.errf(e.Pos, "todavía no: as sobre uniones con tipos; usa una unión literal")
			return bad
		}
		x := c.expr(e.X, ir.Invalid)
		valid := false
		for _, m := range u.Members {
			if m.Type == x.Type() {
				valid = true
			}
		}
		if !valid && x.Type() != ir.Invalid {
			c.errf(e.Pos, "%s no puede validarse contra esta unión", x.Type())
		}
		return &ir.UnionLookup{Union: u, X: x}
	case *syntax.TypeApply:
		c.errf(e.Pos, "los argumentos de tipo necesitan una llamada, Tipo:new(…) o un literal Tipo<T> { … }")
		return bad
	case *syntax.BraceValue:
		if st, ok := want.(*ir.Struct); ok && st.Parent != nil && !e.Loose {
			return c.structFieldsLit(st, e.Pos, e.Group.Fields)
		}

		c.errf(e.Pos, "este bloque no devuelve nada; ¿querías un space? usa ({ … })")
		return bad
	case *syntax.GroupLit:
		if st, ok := want.(*ir.Struct); ok && st.Parent != nil {
			return c.structFieldsLit(st, e.Pos, e.Fields)
		}
		return c.groupLit(e, want)
	case *syntax.RaiseExpr:
		x := c.expr(e.X, ir.Invalid)
		switch x.Type().Kind() {
		case ir.KStruct, ir.KTypeParam:
			x = c.promote(x, c.errorType, e.Pos)
		default:
			if x.Type() != ir.String && x.Type() != c.errorType && x.Type() != ir.Invalid {
				c.errf(e.Pos, "raise necesita text o Error")
			}
		}
		for ctx := c.blockReturn; ctx != nil; ctx = ctx.outer {
			ctx.raised = true
		}
		c.st.dead = true
		return &ir.Raise{X: x}
	case *syntax.ForExpr:
		return c.forExpr(e, want)
	case *syntax.IfExpr:
		return c.ifExpr(e, want)
	case *syntax.CheckedExpr:
		return c.checked(e, want)
	case *syntax.UnsafeExpr:
		return c.unsafeBlock(e, want, true)
	case *syntax.BlockExpr:
		return c.blockExpr(e, want)
	case *syntax.SwitchExpr:
		return c.switchExpr(e, want, true)
	case *syntax.Paren:
		return c.rawExpr(e.X, want)
	case *syntax.IntLit:
		return c.intLit(e.Pos, e.Text, e.Suffix, false, want)
	case *syntax.FloatLit:
		return c.floatLit(e.Pos, e.Text, e.Suffix, false, want)
	case *syntax.BoolLit:
		return &ir.Const{T: ir.Bool, Text: fmt.Sprint(e.Value)}
	case *syntax.ArrayType:
		c.errf(e.Pos, "el tipo de array no es un valor; usa T[]:new(…)")
		return bad
	case *syntax.Spread:
		c.errf(e.Pos, "argumento spread solo se admite en push, pushStart o pushAt")
		return bad
	case *syntax.ArrayLit:
		return c.arrayLit(e, want)
	case *syntax.Index:
		x := c.index(e)
		if x.Type().Kind() == ir.KOptional {
			if key, ok := c.readIndexPlace(e); ok && c.st.fields[key] {
				return &ir.Unwrap{X: x}
			}
		}
		return x
	case *syntax.RuneLit:
		return &ir.Const{T: ir.Rune, Text: e.Value}
	case *syntax.StringLit:
		return c.stringLit(e, want)
	case *syntax.Ident:
		if d := c.constants[e.Name]; d != nil {
			if d.Value == nil && c.constantDecls[d] != nil {
				c.resolveConstant(d)
			}
			return &ir.ConstantRef{Decl: d}
		}
		return c.functionValue(e, want)
	case *syntax.Binary:
		return c.binary(e, want)
	case *syntax.Unary:
		return c.unary(e, want)
	case *syntax.LockExpr:
		return c.lockExpr(e, want, true)
	case *syntax.LockDestructure:
		c.errf(e.Pos, "todavía no: desarmar un destino de lock con :{…}; faltan las portillas")
		return bad
	case *syntax.CloneExpr:
		x := c.expr(e.X, want)
		if _, ok := x.Type().(*ir.Ref); ok {
			x = c.sharedAccess(x, e.Pos)
		}
		if !c.checkTaskClone(x.Type(), e.Pos) {
			return bad
		}
		if ir.ContainsRustType(x.Type()) {
			c.errf(e.Pos, "el adaptador no conoce Clone para %s; mueve el valor o usa una función de la biblioteca", x.Type())
			return bad
		}
		if x.Type().Kind() == ir.KFunction {
			if !c.cloneCallback(x, e.Pos) {
				c.errf(e.Pos, "el callback no puede clonarse; comprueba sus capturas o usa el original")
				return bad
			}
			return &ir.Clone{X: x}
		}
		if !ir.IsCloneable(x.Type()) {
			c.errf(e.Pos, "todavía no: clone de una función o de un valor que contiene funciones o Yield")
			return bad
		}
		if x.Type() == ir.Void {
			c.errf(e.Pos, "no hay valor que clonar")
			return bad
		}
		return &ir.Clone{X: x}
	case *syntax.Call:
		return c.call(e, want)
	case *syntax.StructLit:
		return c.structLit(e, want)
	case *syntax.Selector:
		if e.Optional {
			return c.optionalField(e)
		}
		if en, ok := c.enumSelector(e); ok {
			return en
		}
		if id, ok := e.X.(*syntax.Ident); ok && prelude[id.Name] && !c.userName(id.Name) {
			c.errf(e.Pos, "%s.%s es una instrucción, no un valor", id.Name, e.Name)
			return bad
		}
		if e.Name == "len" && (sharedContent(c.typeHint(e.X)).Kind() == ir.KArray || ir.IsText(sharedContent(c.typeHint(e.X)))) {
			c.expr(e.X, ir.Invalid)
			c.errf(e.Pos, "usa .len()")
			return bad
		}
		return c.field(e, true)
	case *syntax.Ternary:
		cond := c.cond(e.Cond)
		branch := func(expr syntax.Expr, typ ir.Type) ir.Expr {
			value := c.expr(expr, typ)
			if c.viewExprs[e] {
				return value // returnedView determines ownership for each branch.
			}
			return c.consumeCursor(value, "el ternario", expr.ExprPos())
		}
		before := c.st.copy()
		// Un nil recibe contexto de la anotación o de la otra rama opcional.
		_, nilA := unparen(e.A).(*syntax.NilLit)
		var a, b ir.Expr
		if (nilA || isUntyped(e.A) && !isUntyped(e.B) || isTextLiteral(e.A) && !isTextLiteral(e.B) && ir.IsText(c.typeHint(e.B))) && want == ir.Invalid {
			c.facts(e.Cond, false)
			b = branch(e.B, want)
			afterB := c.st
			c.st = before.copy()
			c.facts(e.Cond, true)
			a = branch(e.A, b.Type())
			c.st = merge(c.st, afterB)
		} else {
			c.facts(e.Cond, true)
			a = branch(e.A, want)
			afterA := c.st
			c.st = before.copy()
			c.facts(e.Cond, false)
			bwant := want
			if bwant == ir.Invalid {
				if a.Type() != ir.Never {
					bwant = a.Type()
				}
			}
			b = branch(e.B, bwant)
			c.st = merge(afterA, c.st)
		}
		if a.Type() != ir.Invalid && b.Type() != ir.Invalid && a.Type() != ir.Never && b.Type() != ir.Never && a.Type() != b.Type() {
			c.errf(e.Pos, "las dos ramas deben ser del mismo tipo: %s y %s", a.Type(), b.Type())
			return bad
		}
		if a.Type() == ir.Invalid || b.Type() == ir.Invalid {
			return bad
		}
		return &ir.Cond{C: cond, A: a, B: b}
	case *syntax.TupleExpr:
		wantTuple, ok := want.(*ir.Tuple)
		if !ok && want == ir.Invalid {
			ts := make([]ir.Type, len(e.Elems))
			for i := range ts {
				ts[i] = ir.Invalid
			}
			wantTuple = ir.TupleOf(ts...)
			ok = true
		}
		if !ok || len(wantTuple.Elems) != len(e.Elems) {
			for _, v := range e.Elems {
				c.expr(v, ir.Invalid)
			}
			c.errf(e.Pos, "el retorno tiene %d valores; revisa la firma de la función", len(e.Elems))
			return bad
		}
		out := &ir.TupleValue{Prepared: true, ValueOrError: c.provenTuple(e)}
		for i, v := range e.Elems {
			x := c.expr(v, wantTuple.Elems[i])
			c.assignable(x, wantTuple.Elems[i], v.ExprPos())
			x = c.consume(x, "la tupla", v.ExprPos())
			out.Elems = append(out.Elems, x)
		}
		return out
	case *syntax.RangeExpr:
		c.errf(e.Pos, "un rango a..b solo va en for … in")
		return bad
	}
	panic(fmt.Sprintf("expr desconocida %T", e))
}

func (c *checker) stringLit(e *syntax.StringLit, want ir.Type) ir.Expr {
	if !ir.IsText(want) || want == ir.UTF {
		want = ir.String
	}
	loanCount := len(c.loans)
	defer func() { c.loans = c.loans[:loanCount] }()
	interp := false
	for _, p := range e.Parts {
		if p.Expr != nil {
			interp = true
		}
	}
	if !interp {
		var sb strings.Builder
		for _, p := range e.Parts {
			sb.WriteString(p.Lit)
		}
		return &ir.Str{Value: sb.String(), T: want}
	}
	out := &ir.Interp{T: want}
	var releases []func()
	defer func() {
		for _, release := range releases {
			release()
		}
	}()
	for _, p := range e.Parts {
		if p.Expr == nil {
			out.Parts = append(out.Parts, ir.Part{Lit: p.Lit})
			continue
		}
		x := c.expr(p.Expr, ir.Invalid)
		if _, ok := x.Type().(*ir.Ref); ok {
			x = c.sharedAccess(x, p.Expr.ExprPos())
		}
		if t := x.Type(); t != ir.Invalid && !c.printable(t, p.Expr.ExprPos()) {
			c.printError(p.Expr.ExprPos(), t, "interpolar")
		}
		releases = append(releases, c.hold(x))
		out.Parts = append(out.Parts, ir.Part{Expr: c.stringValue(x)})
	}
	return out
}

func (c *checker) ident(e *syntax.Ident) ir.Expr {
	vi := c.lookup(e.Name)
	if vi == nil && c.fn != nil && c.fn.Receiver != nil {
		if st, ok := c.fn.Owner.(*ir.Struct); ok && st.FieldByName(e.Name) != nil {
			return c.field(&syntax.Selector{Pos: e.Pos, X: &syntax.Ident{Pos: e.Pos, Name: "this"}, Name: e.Name}, true)
		}
	}
	if vi == nil {
		switch {
		case e.Name == "this":
			c.errf(e.Pos, "this solo existe dentro de un método de instancia")
		case c.funcs[e.Name] != nil:
			c.errf(e.Pos, "%s es una función; llámala: %s(…)", e.Name, e.Name)
		case prelude[e.Name]:
			c.errf(e.Pos, "%s se usa así: %s.line(…)", e.Name, e.Name)
		default:
			c.errf(e.Pos, "%s no existe", e.Name)
		}
		return bad
	}
	if vi.group != nil {
		return c.readGroup(vi.group, e.Pos)
	}
	c.use(vi, e.Pos)
	c.checkLoans(vi.v, "", "", e.Pos)
	return c.refineLocal(vi.v)
}

func (c *checker) binary(e *syntax.Binary, want ir.Type) ir.Expr {
	if op := binOps[e.Op]; bitOperator(op) {
		c.errf(e.Pos, "el operador %s no está en v0; usa un método normal", op)
		return bad
	}
	if e.Op == syntax.IDENTICAL {
		x, y := c.expr(e.X, ir.Invalid), c.expr(e.Y, ir.Invalid)
		if x.Type() == ir.Invalid || y.Type() == ir.Invalid {
			return bad
		}
		left, lok := x.Type().(*ir.Ref)
		right, rok := y.Type().(*ir.Ref)
		if !lok || !rok {
			c.errf(e.Pos, "=== es solo para ref; usa ==")
			return bad
		}
		if left.Elem != right.Elem {
			c.errf(e.Pos, "=== necesita llaves ref del mismo tipo; llegaron %s y %s", x.Type(), y.Type())
			return bad
		}
		return &ir.Binary{Op: "===", X: x, Y: y, T: ir.Bool}
	}
	if e.Op == syntax.COALESCE {
		x := c.expr(e.X, ir.Invalid)
		if u, ok := x.(*ir.Unwrap); ok && x.Type().Kind() != ir.KOptional {
			x = u.X
		}
		o, ok := x.Type().(*ir.Optional)
		if !ok {
			if x.Type() != ir.Invalid {
				c.errf(e.Pos, "?? necesita un opcional a la izquierda; usa T?")
			}
			return bad
		}
		x = c.consume(x, "??", e.Pos)
		before := c.st.copy()
		hint := o.Elem
		if want.Kind() == ir.KOptional || c.typeHint(e.Y).Kind() == ir.KOptional {
			hint = ir.OptionalOf(hint)
		}
		if _, ok := unparen(e.Y).(*syntax.NilLit); ok {
			hint = ir.OptionalOf(hint)
		}
		rhsHint := hint
		switch unparen(e.Y).(type) {
		case *syntax.IfExpr, *syntax.ForExpr, *syntax.BlockExpr, *syntax.UnsafeExpr, *syntax.SwitchExpr:
			rhsHint = ir.Invalid
		}
		y := c.expr(e.Y, rhsHint)
		hint = joinValueType(hint, y.Type())
		c.assignable(y, hint, e.Y.ExprPos())
		y = c.consume(y, "??", e.Pos)
		c.st = merge(before, c.st)
		return &ir.Coalesce{X: x, Y: y, T: hint}
	}
	loanCount := len(c.loans)
	defer func() { c.loans = c.loans[:loanCount] }()
	op := binOps[e.Op]
	switch e.Op {
	case syntax.LAND, syntax.LOR:
		return c.logicalBinary(e, c.logicalCond)
	case syntax.EQL, syntax.NEQ, syntax.LSS, syntax.LEQ, syntax.GTR, syntax.GEQ:
		nx, ny := unparen(e.X), unparen(e.Y)
		_, nilX := nx.(*syntax.NilLit)
		_, nilY := ny.(*syntax.NilLit)
		if nilX || nilY {
			other := e.X
			if nilX {
				other = e.Y
			}
			x := c.optionalExpr(other)
			if x.Type() == ir.Invalid {
				return bad
			}
			if x.Type().Kind() != ir.KOptional {
				c.errf(e.Pos, "nil solo se compara con T?; llegó %s", x.Type())
				return bad
			}
			if e.Op != syntax.EQL && e.Op != syntax.NEQ {
				c.errf(e.Pos, "nil solo admite == o !=")
				return bad
			}
			present := ir.Expr(&ir.HasValue{X: x})
			if e.Op == syntax.EQL {
				return &ir.Unary{Op: "!", X: present}
			}
			return present
		}
		x, y := c.binaryOperands(e, ir.Invalid)
		x, y = widenOperands(x, y)
		t := x.Type()
		if t == ir.Invalid || y.Type() == ir.Invalid {
			return bad
		}
		if t.Kind() == ir.KOptional {
			c.emptyError(x, e.X.ExprPos())
			return bad
		}
		if y.Type().Kind() == ir.KOptional {
			c.emptyError(y, e.Y.ExprPos())
			return bad
		}
		if t == c.errorType || y.Type() == c.errorType {
			c.errf(e.Pos, "Error solo se compara con nil; usa Error?")
			return bad
		}
		if call := c.protocolBinary(op, x, y, e.Pos); call != nil {
			return call
		}
		if ir.IsText(t) && ir.IsText(y.Type()) && (op == "==" || op == "!=") {
			return &ir.Binary{Op: op, X: x, Y: y, T: ir.Bool}
		}
		if t != y.Type() {
			c.numericMismatch(e.Pos, "no se comparan %s y %s", x, y)
			return bad
		}
		if t.Kind() == ir.KUnion && (e.Op == syntax.EQL || e.Op == syntax.NEQ) {
			if v, ok := y.(*ir.UnionValue); ok {
				_, literal := switchKey(v.X)
				if v.X == nil || literal {
					return &ir.UnionTest{X: x, Value: v.X, Index: v.Index, Neg: e.Op == syntax.NEQ}
				}
			}
			if v, ok := x.(*ir.UnionValue); ok {
				_, literal := switchKey(v.X)
				if v.X == nil || literal {
					return &ir.UnionTest{X: y, Value: v.X, Index: v.Index, Neg: e.Op == syntax.NEQ}
				}
			}
		}
		ordering := e.Op != syntax.EQL && e.Op != syntax.NEQ

		generic := false
		if tp, ok := t.(*ir.TypeParam); ok {
			if ordering {
				generic = tp.Has("Ordered")
			} else {
				generic = tp.Has("Equatable")
			}
		}
		if !generic && (ordering && !(ir.IsNumeric(t) || t == ir.Rune || t == ir.String) || !(ir.IsPrimitive(t) || t.Kind() == ir.KEnum || t.Kind() == ir.KUnion && t.(*ir.Union).LiteralOnly())) {
			c.errf(e.Pos, "%s no aplica a %s", op, t)
			return bad
		}
		return &ir.Binary{Op: op, X: x, Y: y, T: ir.Bool}
	}
	x, y := c.binaryOperands(e, want)
	x, y = widenOperands(x, y)
	t := x.Type()
	if t == ir.Invalid || y.Type() == ir.Invalid {
		return bad
	}
	if t.Kind() == ir.KOptional {
		c.emptyError(x, e.X.ExprPos())
		return bad
	}
	if y.Type().Kind() == ir.KOptional {
		c.emptyError(y, e.Y.ExprPos())
		return bad
	}
	if call := c.protocolBinary(op, x, y, e.Pos); call != nil {
		return call
	}
	if op == "+" && ir.IsText(t) && ir.IsText(y.Type()) {
		if t == ir.UTF || y.Type() == ir.UTF {
			c.errf(e.Pos, "para unir texto, convierte UTF a una codificación concreta")
			return bad
		}
		c.textMix(t, y.Type(), e.Pos)
		return &ir.Binary{Op: op, X: x, Y: y, T: t}
	}
	if t != y.Type() {
		if ir.IsNumeric(t) && ir.IsNumeric(y.Type()) {
			c.errf(e.Pos, "no se mezclan %s y %s en %s; %s", t, y.Type(), op, numericHint(y, t))
		} else {
			c.errf(e.Pos, "no se mezclan %s y %s en %s", t, y.Type(), op)
		}
		return bad
	}

	if !(ir.IsNumeric(t) || t == ir.String && op == "+") {
		c.errf(e.Pos, "%s no aplica a %s", op, t)
		return bad
	}
	if op == "/" {
		c.checkDivisor(y, e.Y.ExprPos())
	}
	return &ir.Binary{Op: op, X: x, Y: y, T: t}
}

func (c *checker) unary(e *syntax.Unary, want ir.Type) ir.Expr {
	if e.Op == syntax.NOT {
		x := c.readShared(c.expr(e.X, ir.Invalid), e.Pos)
		if fn := c.method(x.Type(), "[!]", false); fn != nil {
			return c.protocolCall(fn, x, nil, e.Pos)
		}
		if x.Type() != ir.Bool && !ir.IsInt(x.Type()) && x.Type() != ir.Invalid {
			if o, ok := x.Type().(*ir.Optional); ok {
				if o.Elem == ir.Bool {
					return &ir.Unary{Op: "!", X: &ir.OptionalTruth{X: x}}
				}
				return &ir.Unary{Op: "!", X: &ir.HasValue{X: x}}
			}
			c.errf(e.Pos, "! necesita bool; agrega [!] al tipo")
		}
		return &ir.Unary{Op: "!", X: x}
	}
	switch lit := unparen(e.X).(type) {
	case *syntax.IntLit:
		return c.intLit(lit.Pos, lit.Text, lit.Suffix, true, want)
	case *syntax.FloatLit:
		return c.floatLit(lit.Pos, lit.Text, lit.Suffix, true, want)
	}
	x := c.readShared(c.expr(e.X, want), e.Pos)
	if _, ok := x.Type().(*ir.Optional); ok {
		c.emptyError(x, e.X.ExprPos())
		return bad
	}
	if fn := c.method(x.Type(), "[-u]", false); fn != nil {
		return c.protocolCall(fn, x, nil, e.Pos)
	}
	if t := x.Type(); t != ir.Invalid && !(ir.IsSigned(t) || ir.IsFloat(t)) {
		c.errf(e.Pos, "- necesita un número con signo, hay %s", t)
		return bad
	}
	return &ir.Unary{Op: "-", X: x}
}

func unparen(e syntax.Expr) syntax.Expr {
	for {
		p, ok := e.(*syntax.Paren)
		if !ok {
			return e
		}
		e = p.X
	}
}

func (c *checker) intLit(p syntax.Pos, text, suffix string, neg bool, want ir.Type) ir.Expr {
	t := ir.I32
	fromInt := false
	switch {
	case suffix != "":
		t, _ = ir.Lookup(suffix)
		fromInt = ir.IsFloat(t)
	case ir.IsInt(want):
		t = want
	case ir.IsFloat(want):
		t, fromInt = want, true
	}
	sign := ""
	if neg {
		sign = "-"
	}
	if ir.IsInt(t) {
		v, ok := new(big.Int).SetString(strings.ReplaceAll(text, "_", ""), 10)
		if !ok {
			c.errf(p, "entero inválido %s", text)
			return bad
		}
		if neg {
			v.Neg(v)
		}
		bits := ir.Bits(t)
		lo, hi := new(big.Int), new(big.Int).Lsh(big.NewInt(1), bits)
		if ir.IsSigned(t) {
			hi.Rsh(hi, 1)
			lo.Neg(hi)
		}
		hi.Sub(hi, big.NewInt(1))
		if v.Cmp(lo) < 0 || v.Cmp(hi) > 0 {
			c.errf(p, "%s%s no cabe en %s (va de %s a %s)", sign, text, t, lo, hi)
			return bad
		}
	}
	if fromInt && !c.floatFits(p, sign+text, t) {
		return bad
	}
	return &ir.Const{T: t, Text: sign + text, FromInt: fromInt}
}

func (c *checker) floatLit(p syntax.Pos, text, suffix string, neg bool, want ir.Type) ir.Expr {
	t := ir.F64
	switch {
	case suffix != "":
		t, _ = ir.Lookup(suffix)
		if !ir.IsFloat(t) {
			c.errf(p, "%s%s: un decimal no puede ser %s", text, suffix, t)
			return bad
		}
	case ir.IsFloat(want):
		t = want
	}
	if neg {
		text = "-" + text
	}
	if !c.floatFits(p, text, t) {
		return bad
	}
	return &ir.Const{T: t, Text: text, FromInt: !strings.ContainsAny(text, ".eE")}
}

func (c *checker) call(e *syntax.Call, want ir.Type) ir.Expr {
	if sel, app := optionalSelector(e.Fun); sel != nil {
		return c.optionalCall(e, sel, app, want)
	}
	if x, handled := c.inputCall(e); handled {
		return x
	}
	if c.languageName(e.Fun) == "error" {
		if len(e.Args) != 1 {
			c.errf(e.Pos, "error() recibe un mensaje text")
			return bad
		}
		msg := c.expr(e.Args[0], ir.String)
		c.assignable(msg, ir.String, e.Args[0].ExprPos())
		return &ir.ErrorValue{Msg: msg, T: c.errorType}
	}

	if c.isRefCall(e) {
		return c.refCall(e)
	}
	if sel, ok := e.Fun.(*syntax.Selector); ok && sel.Associated {
		if x, handled := c.yieldConstructor(e, sel, want); handled {
			return x
		}
	}
	if sel, ok := e.Fun.(*syntax.Selector); ok && sel.Associated {
		if c.languageName(sel.X) == "Async" {
			return c.taskCombine(e, sel, want)
		}
	}
	fun := e.Fun
	var explicit []*syntax.TypeExpr
	if app, ok := fun.(*syntax.TypeApply); ok {
		fun = app.X
		explicit = app.Args
	}
	if c.printStmt(e) != nil {
		c.errf(e.Pos, "eso no devuelve nada; usa la llamada como sentencia")
		return bad
	}
	if x, ok := c.enumCall(e); ok {
		return x
	}
	loanCount := len(c.loans)
	defer func() { c.loans = c.loans[:loanCount] }()
	var fn *ir.Func
	var recv ir.Expr
	switch f := fun.(type) {
	case *syntax.Ident:
		if c.fn != nil && c.fn.Receiver != nil {
			if method := c.method(c.fn.Owner, f.Name, false); method != nil {
				if c.funcs[f.Name] != nil || c.lookup(f.Name) != nil {
					c.errf(f.Pos, "ambiguo: %s también nombra un método; usa this.%s(…)", f.Name, f.Name)
					return bad
				}
				copy := *e
				copy.Fun = &syntax.Selector{Pos: f.Pos, X: &syntax.Ident{Pos: f.Pos, Name: "this"}, Name: f.Name}
				return c.call(&copy, want)
			}
		}
		fn = c.funcs[f.Name]
		if fn == nil {
			if c.lookup(f.Name) != nil {
				recv = c.expr(f, ir.Invalid)
				if x := c.invoke(recv, e.Args, e.Pos); x != nil {
					return x
				}
				fn = c.method(recv.Type(), "[call]", false)
				if fn == nil {
					c.errf(f.Pos, "%s no es una función; agrega [call]", f.Name)
				}
			} else {
				c.errf(f.Pos, "la función %s no existe", f.Name)
			}
		} else if fn == c.entry {
			c.errf(f.Pos, "main() no se llama: el programa arranca ahí")
		}
	case *syntax.Selector:
		if f.Associated {
			if c.languageName(f.X) == "Text" {
				return c.textConvert(e, f)
			}
		}
		if !f.Associated && ir.IsText(sharedContent(c.typeHint(f.X))) && (stringMethodType(f.Name, sharedContent(c.typeHint(f.X))) != nil || oldTextNames[f.Name] != "" || f.Name == "grph" || f.Name == "toGrph") {
			return c.stringCall(e, f)
		}
		if !f.Associated && sharedContent(c.typeHint(f.X)) == ir.UTF && stringMethodType(f.Name, ir.String) != nil {
			c.errf(f.Pos, "%s necesita una codificación concreta; usa Text:toUtf8, Text:toUtf16 o Text:toUtf32", f.Name)
			return bad
		}
		if te := c.arrayConstructor(f); te != nil {
			return c.arrayNew(e, te)
		}
		if !f.Associated {
			if a, ok := sharedContent(c.typeHint(f.X)).(*ir.Array); ok && arrayMethodType(f.Name, a) != nil {
				return c.arrayCall(e, f)
			}
			if t := sharedContent(c.typeHint(f.X)); c.iterableExtension(t, f.Name) {
				return c.iterableCall(e, f)
			}
		}
		if f.Associated {
			id, ok := f.X.(*syntax.Ident)
			var ownerArgs []*syntax.TypeExpr
			if app, yes := f.X.(*syntax.TypeApply); yes {
				id, ok = app.X.(*syntax.Ident)
				ownerArgs = app.Args
			}
			if !ok || (c.structs[id.Name] == nil && c.enums[id.Name] == nil) {
				c.errf(f.Pos, "una función asociada se llama Tipo:%s(…)", f.Name)
				break
			}
			owner := c.ownerType(id.Name)
			if st, yes := owner.(*ir.Struct); yes && len(ownerArgs) > 0 {
				var ts []ir.Type
				for _, a := range ownerArgs {
					ts = append(ts, c.resolveType(a))
				}
				if len(ts) != len(st.TypeParams) {
					c.errf(e.Pos, "%s pide %d tipos", st.Name, len(st.TypeParams))
					return bad
				}
				c.checkConstraints(st.TypeParams, ts, e.Pos)
				owner = ir.Instantiate(st, ts)
			}
			fn = c.method(owner, f.Name, true)
			if fn == nil {
				c.errf(f.Pos, "%s no tiene la función asociada %s", id.Name, f.Name)
			}
		} else {
			if _, ok := c.typeHint(f).(*ir.Function); ok {
				return c.invoke(c.expr(f, ir.Invalid), e.Args, e.Pos)
			}
			recv = c.expr(f.X, ir.Invalid)
			if _, ok := recv.Type().(*ir.Ref); ok {
				recv = c.sharedAccess(recv, f.Pos)
			}
			// A chained callback may infer its return only while checking its
			// body. Resolve built-in extensions from that actual receiver too.
			if a, ok := recv.Type().(*ir.Array); ok && arrayMethodType(f.Name, a) != nil {
				return c.arrayCallResolved(e, f, recv)
			}
			if t := recv.Type(); c.iterableExtension(t, f.Name) {
				return c.iterableCallResolved(e, f, recv)
			}

			if _, ok := recv.Type().(*ir.Async); ok {
				return c.taskJoin(e, f, recv)
			}
			if owner := recv.Type(); owner != ir.Invalid {
				name := f.Name
				if name == "[-]" && len(e.Args) == 0 {
					name = "[-u]"
				}
				fn = c.method(owner, name, false)
				if fn == nil {
					if name == "next" && compilerSequence(owner) {
						c.errf(f.Pos, "%s se recorre con for: %s", owner, iteratorMissingEndValue)
					} else if c.methodAmbiguities[methodKey{owner, name}] {
						c.errf(f.Pos, "más de una extensión %s aplica a %s; importa con alias", name, owner)
					} else {
						c.errf(f.Pos, "%s no tiene el método %s", owner.String(), f.Name)
					}
				}
			} else if recv.Type() != ir.Invalid {
				c.errf(f.Pos, "%s no tiene métodos", recv.Type())
			}
		}
	default:
		recv = c.expr(fun, ir.Invalid)
		if x := c.invoke(recv, e.Args, e.Pos); x != nil {
			return x
		}
		fn = c.method(recv.Type(), "[call]", false)
		if fn == nil {
			c.errf(e.Pos, "eso no se puede llamar; agrega [call]")
		}
	}
	if fn == nil {
		for _, a := range e.Args {
			c.expr(a, ir.Invalid)
		}
		return bad
	}
	c.checkUnsafeCall(fn, e.Pos)
	if len(fn.ReceiverParams) > 0 && recv != nil {
		origin := methodOrigin(fn)
		sub := map[*ir.TypeParam]ir.Type{}
		inferType(origin.Owner, recv.Type(), sub)
		var args []ir.Type
		for _, p := range fn.ReceiverParams {
			args = append(args, sub[p])
		}
		c.checkConstraints(fn.ReceiverParams, args, e.Pos)
	}
	fn = c.inferOwner(fn, e.Args, want, e.Pos)
	fn = c.genericCall(fn, explicit, e.Args, want, e.Pos)
	c.checkCloneArguments(fn, e.Pos)
	if fn.Owner == nil && fn.Origin != nil {
		for _, param := range fn.Params {
			if param.NeedsCallbackAdapter() {
				fn = c.concreteFunction(fn)
				break
			}
		}
	}
	if fn.Owner != nil {
		c.memberVisible(fn.Vis, fn.Owner, e.Pos, "método "+fn.Name)
		if fn.Module != c.module {
			c.signatureVisible(fn, e.Pos)
		}
	}
	variadic := len(fn.Params) > 0 && fn.Params[len(fn.Params)-1].Variadic
	slots := c.slots[fn]
	fixed := len(slots)
	if variadic {
		fixed--
	}
	required := fixed
	for required > 0 && slots[required-1].group == nil && slots[required-1].defaultValue != nil {
		required--
	}
	if !variadic && len(e.Args) > fixed || len(e.Args) < required {
		c.errf(e.Pos, "%s() pide %d argumento(s), recibió %d", fn.Name, len(slots), len(e.Args))
		return bad
	}

	if fn.CopyBorrowResult {
		c.warnf(e.Pos, "el resultado se clona porque la firma no identifica un único préstamo; usa un método concreto para conservar la vista")
	}
	out := &ir.Call{Func: fn, Receiver: recv}
	native, inline := fn.Bridge.(*adapter.Call)
	if inline {
		pos := e.Fun.ExprPos()
		out.Site, out.File = ir.SourcePos{Line: pos.Line, Col: pos.Col}, c.module.Path
	}
	argument := func(x ir.Expr, mode string, p syntax.Pos) ir.Expr {
		if mode != "*" && root(x) == nil {
			c.recordCleanup(x.Type(), p)
		}
		if _, ok := x.(*ir.MutableTemp); ok {
			return x
		}
		if field := structField(x); field != nil && field.Field.Optional && mode == "*" {
			return c.consumeCall(x, fn.Name+"()", p)
		}
		if mode == "&" && fn.Extension && x == recv && ir.IsCopy(x.Type()) {
			c.mutable(x, p)
			return x
		}
		if ir.IsCopy(x.Type()) && (x.Type().Kind() != ir.KStruct || mode == "*") {
			return x
		}
		if mode == "&" && ir.IsPrimitive(x.Type()) && !ir.IsText(x.Type()) {
			return x
		}
		if mode == "&" {
			c.mutable(x, p)
			c.forgetTaskReceipts(x)
			if ref, ok := x.(*ir.VarRef); ok && ref.Type().Kind() == ir.KOptional {
				c.invalidate(ref.Var)
			}
		}
		if mode != "*" {
			c.borrowArrow(x, p)
		}
		if mode == "*" {
			return c.consumeCall(x, fn.Name+"()", p)
		}
		c.borrowArgument(x, mode, p)
		return x
	}
	if recv != nil && fn.Name == "[dispose]" {
		v, _ := place(recv)
		if v != nil && (v.IsView || v.Borrowed || v.Param && v.Mode != "*" || indexed(recv) || v.Type.Kind() == ir.KRef) {
			c.errf(e.Pos, "dispose necesita el dueño; entrega el valor con * o sácalo de su contenedor")
		} else if c.deferringCall != e || v == nil {
			out.Receiver = c.consume(recv, "dispose()", e.Pos)
		}
	} else if recv != nil {
		out.Receiver = argument(recv, fn.Receiver.Mode, e.Fun.ExprPos())
	}
	for i, slot := range slots {
		if len(slot.vars) == 1 && slot.vars[0].Variadic {
			out.Args = append(out.Args, c.variadicArgs(e.Args[min(i, len(e.Args)):], slot.vars[0], fn.Name+"()"))
			break
		}
		if i >= len(e.Args) {
			param := slot.vars[0]
			x := c.parameterDefault(fn, i, 0, slot.defaultValue, param.Type, out)
			if param.Mode == "&" && (!ir.IsCopy(param.Type) || param.Type.Kind() == ir.KStruct) {
				x = &ir.MutableTemp{X: x}
			}
			out.Args = append(out.Args, argument(x, param.Mode, e.Pos))
			continue
		}
		a := e.Args[i]
		if slot.group != nil {
			c.groupCallArgs(a, i, out, argument)
			continue
		}

		param := slot.vars[0]
		genericInput := inline && i < len(native.Inputs) && native.Inputs[i].Generic
		wantParam := param.Type
		if genericInput {
			wantParam = ir.Invalid
		}
		if ft, ok := wantParam.(*ir.Function); ok {
			wantParam = ir.FunctionWithResult(ft.Params, ft.Ret, param.Mode, ft.BorrowedReturn)
		}
		var x ir.Expr
		if param.Mode == "*" {
			x = c.ownedExpr(a, wantParam)
		} else {
			x = c.expr(a, wantParam)
		}
		if param.Mode == "&" {
			c.checkUTFExclusive(x, a.ExprPos())
			if some, ok := x.(*ir.Some); ok {
				if u, ok := some.X.(*ir.Unwrap); ok && u.X.Type() == param.Type {
					x = u.X
				}
			}
		}
		if inline && x.Type().Kind() == ir.KFunction {
			if ref, ok := x.(*ir.FuncRef); ok {
				ref.RustCallback = true
			} else {
				c.escapeClosure(x, a.ExprPos())
				if ft := x.Type().(*ir.Function); ft.Mode != "" {
					c.errf(a.ExprPos(), "%s necesita un callback que pueda repetirse sin capturas exclusivas ni consumidas", native.Path)
				} else if !c.threadTransferValue(x) {
					c.errf(a.ExprPos(), "el callback de %s debe poseer sus capturas y poder pasarse a otro hilo", native.Path)
				}
			}
		}
		c.callbackViewCopy(x, param.CallbackPattern, a.ExprPos())
		if !genericInput {
			x = c.arrayArgumentView(x, param, a.ExprPos())
			c.assignable(x, wantParam, a.ExprPos())
		}
		if inline && native.ReturnInput == param.Name {
			out.NativeResult = x.Type()
		}
		if ref, ok := x.(*ir.FuncRef); ok && ref.RustCallback {
			out.Args = append(out.Args, ref)
		} else {
			out.Args = append(out.Args, argument(x, param.Mode, a.ExprPos()))
		}
	}

	if fn.Owner == nil && fn.Origin != nil && fn.ReturnBorrow != nil {
		for _, source := range fn.ReturnBorrow.Sources {
			if source >= 0 && source < len(out.Args) && fn.Params[source].Generic && (genericViewTemporary(out.Args[source]) || !ir.IsCloneable(out.Args[source].Type())) {
				// Pass a concrete slice or trait object through the call directly.
				out.Func = c.concreteFunction(fn)
				fn = out.Func
				break
			}
		}
	}

	waitsFor := c.taskParams(out.Func)
	for i, arg := range out.Args {
		if waitsFor[i] {
			c.observeTaskArgument(arg, e.Pos)
		}
	}
	if len(out.Prepare) > 0 && borrowsCallTemporary(out, fn.ReturnBorrow) {
		return c.implicitCopy(out, e.Pos, "el resultado sobrevive al argumento temporal")
	}
	if _, async := out.Type().(*ir.Async); async && c.taskPositions != nil {
		c.taskPositions[out] = e.Pos
	}
	return out
}

func (c *checker) printError(p syntax.Pos, t ir.Type, verb string) {
	if t.Kind() == ir.KArray {
		c.errf(p, "todavía no: imprimir un array")
	} else if t.Kind() == ir.KStruct {
		c.errf(p, "todavía no: imprimir un struct; elige uno de sus campos")
	} else {
		c.errf(p, "eso no tiene valor para %s", verb)
	}
}

func (c *checker) arrayLit(e *syntax.ArrayLit, want ir.Type) ir.Expr {
	t := ir.Invalid
	a, typed := want.(*ir.Array)
	if typed {
		t = a.Elem
		if a.Len != nil && a.Len != ir.ArrayLength(len(e.Elems)) {
			c.errf(e.Pos, "el literal tiene largo %d, se esperaba %s", len(e.Elems), a.Len)
			return bad
		}
	}
	if len(e.Elems) == 0 && t == ir.Invalid {
		c.errf(e.Pos, "[] necesita un tipo: escribe xs: T[] = []")
		return bad
	}
	// Un número tipado fija los literales sin sufijo sin alterar el orden de evaluación.
	if t == ir.Invalid && len(e.Elems) > 0 {
		t = c.typeHint(e.Elems[0])
		if isUntyped(e.Elems[0]) || isTextLiteral(e.Elems[0]) {
			for _, elem := range e.Elems {
				if hint := c.typeHint(elem); (isUntyped(e.Elems[0]) && ir.IsNumeric(hint) || isTextLiteral(e.Elems[0]) && ir.IsText(hint)) && !isUntyped(elem) && !isTextLiteral(elem) {
					t = hint
					break
				}
			}
		}
	}
	var elems []ir.Expr
	for _, elem := range e.Elems {
		x := c.expr(elem, t)
		if t == ir.Invalid {
			t = x.Type()
		}
		if containsStoredGroup(t) || containsStoredGroup(x.Type()) {
			c.errf(elem.ExprPos(), "un space no se guarda en arrays; usa un struct")
			t = ir.Invalid
		}
		if t == ir.Void {
			c.errf(elem.ExprPos(), "un array necesita elementos con valor")
			t = ir.Invalid
		}
		c.assignable(x, t, elem.ExprPos())
		x = c.consume(x, "el array", elem.ExprPos())
		elems = append(elems, x)
	}
	if !typed || a.Len == nil {
		a = ir.ArrayOf(t)
	}
	return &ir.ArrayLit{T: a, Elems: elems}
}

func (c *checker) index(e *syntax.Index) ir.Expr {
	x := c.readShared(c.expr(e.X, ir.Invalid), e.Pos)
	defer c.hold(x)()
	if call, ok := x.(*ir.StringCall); ok && (call.Name == "byte" || call.Name == "rune") {
		source := call.X
		for {
			view, ok := source.(*ir.StringCall)
			if !ok || !view.View {
				break
			}
			source = view.X
		}
		c.borrowExpr(source)
	}
	if fn := c.method(x.Type(), "[[]]", false); fn != nil {
		args := []ir.Expr{}
		for i, a := range append([]syntax.Expr{e.At}, e.More...) {
			hint := ir.Invalid
			if i < len(fn.Params) {
				hint = fn.Params[i].Type
			}
			args = append(args, c.expr(a, hint))
		}
		return c.protocolCall(fn, x, args, e.Pos)
	}
	if len(e.More) > 0 {
		c.errf(e.Pos, "un array admite un índice; declara [[]] para varios")
	}
	if r, ok := unparen(e.At).(*syntax.RangeExpr); ok {
		return c.slice(x, r)
	}
	i := c.expr(e.At, ir.Invalid)
	if i.Type() != ir.Invalid && !ir.IsInt(i.Type()) {
		c.errf(e.At.ExprPos(), "el índice debe ser entero, es %s", i.Type())
	}
	c.checkIndexSign(i, e.At.ExprPos())
	if x.Type() == ir.UTF {
		c.errf(e.Pos, "UTF se indexa por runas con rune()[i]; para las unidades, convierte a una codificación concreta")
		return bad
	}
	if ir.IsText(x.Type()) {
		return &ir.Index{X: x, At: i, T: ir.TextUnit(x.Type())}
	}
	if x.Type() == ir.TextRunes {
		return &ir.Index{X: x, At: i, T: ir.Rune}
	}
	a, ok := x.Type().(*ir.Array)
	if !ok {
		if x.Type() != ir.Invalid {
			c.errf(e.Pos, "solo se indexan arrays, llegó %s", x.Type())
		}
		return bad
	}
	return &ir.Index{X: x, At: i, T: a.Elem}
}

// typeHint solo consulta tipos conocidos; no evalúa ni consume expresiones.
func (c *checker) typeHint(e syntax.Expr) ir.Type {
	if key, ok := c.syntaxFieldPlace(e); ok {
		if v := c.narrowed(key); v != nil {
			return v.Type
		}
	}
	if t := c.enumHint(e); t != nil {
		return t
	}
	switch e := unparen(e).(type) {
	case *syntax.TaskExpr:
		if e.Value != nil {
			return ir.AsyncOf(c.typeHint(e.Value))
		}
		if e.Call != nil {
			return ir.AsyncOf(c.typeHint(e.Call))
		}
		switch target := e.Target.(type) {
		case *syntax.SwitchExpr:
			return ir.AsyncOf(c.switchHint(target))
		case *syntax.IfStmt:
			return ir.AsyncOf(c.ifHint(target))
		case *syntax.ForStmt:
			return ir.AsyncOf(ir.Void)
		}
		return ir.AsyncOf(c.switchHint(&syntax.SwitchExpr{Label: e.Label, Branches: []*syntax.SwitchBranch{{Body: e.Body}}}))
	case *syntax.AsExpr:
		return ir.ResultOf(c.resolveType(e.Target))
	case *syntax.CheckedExpr:
		if e.Type != nil {
			return ir.ResultOf(c.resolveType(e.Type))
		}
		if e.Call != nil {
			return ir.ResultOf(c.typeHint(e.Call))
		}
		t := c.switchHint(&syntax.SwitchExpr{Label: e.Label, Branches: []*syntax.SwitchBranch{{Body: e.Body}}})
		return ir.ResultOf(t)
	case *syntax.UnsafeExpr:
		return c.switchHint(&syntax.SwitchExpr{Branches: []*syntax.SwitchBranch{{Body: e.Body}}})
	case *syntax.LockExpr:
		if e.Type != nil {
			return ir.ResultOf(c.resolveType(e.Type))
		}
		t := c.switchHint(&syntax.SwitchExpr{Label: e.Label, Branches: []*syntax.SwitchBranch{{Body: e.Body}}})
		if t != ir.Invalid && syntaxFalls(e.Body) {
			t = optionalValue(t)
		}
		return ir.ResultOf(t)
	case *syntax.IntLit:
		if e.Suffix != "" {
			t, _ := ir.Lookup(e.Suffix)
			return t
		}
		return ir.I32
	case *syntax.FloatLit:
		if e.Suffix != "" {
			t, _ := ir.Lookup(e.Suffix)
			return t
		}
		return ir.F64
	case *syntax.RaiseExpr:
		return ir.Never
	case *syntax.IfExpr:
		if e.If.Type != nil {
			return c.resolveType(e.If.Type)
		}
		t := c.ifHint(e.If)
		if t != ir.Invalid && syntaxFalls(e.If) {
			t = optionalValue(t)
		}
		return t
	case *syntax.ForExpr:
		if e.For.Type != nil {
			return c.resolveType(e.For.Type)
		}
		t := c.switchHint(&syntax.SwitchExpr{Label: e.For.Label, Branches: []*syntax.SwitchBranch{{Body: &syntax.Block{Stmts: []syntax.Stmt{e.For}}}}})
		if t != ir.Invalid && syntaxFalls(e.For) {
			t = optionalValue(t)
		}
		return t
	case *syntax.BlockExpr:
		t := c.switchHint(&syntax.SwitchExpr{Label: e.Body.Label, Branches: []*syntax.SwitchBranch{{Body: e.Body}}})
		if t != ir.Invalid && syntaxFalls(e.Body) {
			t = optionalValue(t)
		}
		return t
	case *syntax.RuneLit:
		return ir.Rune
	case *syntax.StringLit:
		return ir.String
	case *syntax.BoolLit:
		return ir.Bool
	case *syntax.Arrow:
		if e.Ret != nil {
			var ps []*ir.Var
			for _, p := range e.Params {
				if p.Type == nil {
					return ir.Invalid
				}
				ps = append(ps, &ir.Var{Type: c.paramType(p.Type), Mode: p.Type.Mark})
			}
			return c.functionType(ps, e.Ret, "")
		}
		return ir.Invalid
	case *syntax.Ident:
		if d := c.constants[e.Name]; d != nil {
			if d.Value == nil && c.constantDecls[d] != nil {
				c.resolveConstant(d)
			}
			return d.T
		}
		if fn := c.funcs[e.Name]; fn != nil {
			if len(fn.TypeParams) > 0 {
				return ir.Invalid
			}
			return ir.FunctionWithResult(fn.Params, fn.Ret, "", fn.ReturnBorrow != nil && fn.ReturnBorrow.Fields == nil)
		}
		if c.fn != nil && c.fn.Receiver != nil {
			if st, ok := c.fn.Owner.(*ir.Struct); ok {
				if f := st.FieldByName(e.Name); f != nil && c.lookup(e.Name) == nil {
					return f.Type
				}
			}
		}
		if v := c.lookup(e.Name); v != nil {
			t := c.refineLocal(v.v).Type()
			if r, ok := t.(*ir.Ref); ok && ir.IsPrimitive(r.Elem) {
				return r.Elem
			}
			return t
		}
	case *syntax.Call:
		if c.isRefCall(e) && len(e.Args) > 0 {
			if task, ok := c.typeHint(e.Args[0]).(*ir.Async); ok {
				return task
			}
		}
		if c.languageName(e.Fun) == "error" {
			return c.errorType
		}
		if sel, ok := e.Fun.(*syntax.Selector); ok && !sel.Associated && c.languageName(sel.X) == "stdi" && sel.Name == "line" {
			return ir.OptionalOf(ir.String)
		}
		if t := c.yieldCallHint(e); t != nil {
			return t
		}
		if ft, ok := c.typeHint(e.Fun).(*ir.Function); ok {
			return ft.Ret
		}
		fun := e.Fun
		var explicit []*syntax.TypeExpr
		if app, ok := fun.(*syntax.TypeApply); ok {
			fun = app.X
			explicit = app.Args
		}
		if f, ok := fun.(*syntax.Selector); ok {
			if f.Optional {
				return c.optionalCallHint(e, f, explicit)
			}
			if a, ok := c.typeHint(f.X).(*ir.Async); ok && !f.Associated && f.Name == "wait" {
				return ir.ResultOf(a.Elem)
			}
			if c.languageName(f.X) == "Async" && f.Associated && len(e.Args) == 1 {
				if arr, ok := c.typeHint(e.Args[0]).(*ir.Array); ok {
					if a, ok := arr.Elem.(*ir.Async); ok {
						if f.Name == "all" {
							return ir.AsyncOf(ir.ArrayOf(a.Elem))
						}
						if f.Name == "allSettled" {
							return ir.AsyncOf(ir.ArrayOf(ir.ResultOf(a.Elem)))
						}
						if f.Name == "race" || f.Name == "any" {
							return a
						}
					}
				}
			}
			var fn *ir.Func
			if te := c.arrayConstructor(f); te != nil {
				return c.resolveType(te)
			}
			if f.Associated {
				if c.languageName(f.X) == "Text" {
					return textConversionType(f.Name)
				}
				if id, ok := f.X.(*syntax.Ident); ok {
					fn = c.method(c.ownerType(id.Name), f.Name, true)
				}
			} else if st := sharedContent(c.typeHint(f.X)); st != ir.Invalid {
				if a, ok := st.(*ir.Array); ok {
					if t := arrayMethodType(f.Name, a); t != nil {
						return t
					}
				}
				if c.iterableExtension(st, f.Name) {
					return c.iterableHint(e, f, st)
				}
				if ir.IsText(st) {
					if t := stringMethodType(f.Name, st); t != nil {
						return t
					}
				}
				fn = c.method(st, f.Name, false)
			}
			if fn != nil {
				return c.hintCall(fn, explicit, e.Args)
			}
		}
		if f, ok := fun.(*syntax.Ident); ok {

			if c.fn != nil && c.fn.Receiver != nil {
				if fn := c.method(c.fn.Owner, f.Name, false); fn != nil {
					return c.hintCall(fn, explicit, e.Args)
				}
			}
			if fn := c.funcs[f.Name]; fn != nil {
				return c.hintCall(fn, explicit, e.Args)
			}
			if vi := c.lookup(f.Name); vi != nil {
				if fn := c.method(vi.v.Type, "[call]", false); fn != nil {
					return c.hintCall(fn, explicit, e.Args)
				}
			}
		}
	case *syntax.Unary:
		n := "[-u]"
		if e.Op == syntax.NOT {
			n = "[!]"
		}
		if fn := c.method(c.typeHint(e.X), n, false); fn != nil {
			return fn.Ret
		}
		return c.typeHint(e.X)
	case *syntax.Binary:
		if e.Op == syntax.COALESCE {
			if _, nilLeft := unparen(e.X).(*syntax.NilLit); nilLeft {
				return c.typeHint(e.Y)
			}
		}
		if fn := c.method(c.typeHint(e.X), operatorProtocol[binOps[e.Op]], false); fn != nil {
			return fn.Ret
		}
		switch e.Op {
		case syntax.EQL, syntax.IDENTICAL, syntax.NEQ, syntax.LSS, syntax.LEQ, syntax.GTR, syntax.GEQ, syntax.LAND, syntax.LOR:
			return ir.Bool
		}
		if isUntyped(e.X) && !isUntyped(e.Y) || isTextLiteral(e.X) && !isTextLiteral(e.Y) && ir.IsText(c.typeHint(e.Y)) {
			return c.typeHint(e.Y)
		}
		left, right := c.typeHint(e.X), c.typeHint(e.Y)
		if !isUntyped(e.Y) && ir.CanWiden(left, right) {
			return right
		}
		return left
	case *syntax.Ternary:
		if isUntyped(e.A) && !isUntyped(e.B) || isTextLiteral(e.A) && !isTextLiteral(e.B) && ir.IsText(c.typeHint(e.B)) {
			return c.typeHint(e.B)
		}
		return c.typeHint(e.A)
	case *syntax.StructLit:
		if st := c.structs[e.Name]; st != nil {
			if len(st.TypeParams) > 0 {
				var ts []ir.Type
				if len(e.TypeArgs) > 0 {
					for _, a := range e.TypeArgs {
						ts = append(ts, c.resolveType(a))
					}
				} else {
					sub := map[*ir.TypeParam]ir.Type{}
					for _, f := range e.Fields {
						if field := st.FieldByName(f.Name); field != nil {
							c.inferStructField(field.Type, f.Value, sub)
						}
					}
					for _, p := range st.TypeParams {
						t := sub[p]
						if t == nil {
							return ir.Invalid
						}
						ts = append(ts, t)
					}
				}
				if len(ts) == len(st.TypeParams) {
					return ir.Instantiate(st, ts)
				}
				return ir.Invalid
			}
			return st
		}
	case *syntax.Selector:
		if e.Optional {
			t := c.typeHint(e.X)
			if o, ok := t.(*ir.Optional); ok {
				t = o.Elem
			}
			if st, ok := t.(*ir.Struct); ok {
				if f := st.FieldByName(e.Name); f != nil {
					return ir.OptionalOf(f.Type)
				}
			}
			if _, ok := t.(*ir.Array); ok && e.Name == "len" {
				return ir.OptionalOf(ir.I32)
			}
			return ir.Invalid
		}
		if tuple, ok := c.typeHint(e.X).(*ir.Tuple); ok {
			for i, t := range tuple.Elems {
				if fmt.Sprint(i) == e.Name {
					return t
				}
			}
		}
		if g, ok := c.typeHint(e.X).(*ir.Group); ok {
			for i, n := range g.Names {
				if n == e.Name {
					return g.Types[i]
				}
			}
		}
		if st, ok := sharedContent(c.typeHint(e.X)).(*ir.Struct); ok {
			if f := st.FieldByName(e.Name); f != nil {
				if o, ok := f.Type.(*ir.Optional); ok {
					if key, ok := c.syntaxFieldPlace(e); ok && c.st.fields[key] {
						return o.Elem
					}
				}
				return f.Type
			}
		}
		if e.Name == "len" && sharedContent(c.typeHint(e.X)).Kind() == ir.KArray {
			return ir.I32
		}
	case *syntax.TupleExpr:
		ts := []ir.Type{}
		for _, v := range e.Elems {
			ts = append(ts, c.typeHint(v))
		}
		return ir.TupleOf(ts...)
	case *syntax.CloneExpr:
		return sharedContent(c.typeHint(e.X))
	case *syntax.Index:
		if _, ok := unparen(e.At).(*syntax.RangeExpr); ok {
			t := c.typeHint(e.X)
			if a, ok := sharedContent(t).(*ir.Array); ok && a.Len != nil {
				return ir.ArrayOf(a.Elem)
			}
			return t
		}
		if fn := c.method(c.typeHint(e.X), "[[]]", false); fn != nil {
			return fn.Ret
		}
		if t := sharedContent(c.typeHint(e.X)); ir.IsText(t) {
			return ir.TextUnit(t)
		} else if t == ir.TextRunes {
			return ir.Rune
		}
		if a, ok := sharedContent(c.typeHint(e.X)).(*ir.Array); ok {
			if o, ok := a.Elem.(*ir.Optional); ok {
				if key, stable := c.readIndexPlace(e); stable && c.st.fields[key] {
					return o.Elem
				}
			}
			return a.Elem
		}
	case *syntax.ArrayLit:
		t := ir.Invalid
		for _, elem := range e.Elems {
			hint := c.typeHint(elem)
			if t == ir.Invalid {
				t = hint
			}
			if len(e.Elems) > 0 && (isUntyped(e.Elems[0]) && ir.IsNumeric(hint) || isTextLiteral(e.Elems[0]) && ir.IsText(hint)) && !isUntyped(elem) && !isTextLiteral(elem) {
				t = hint
				break
			}
		}
		if t != ir.Invalid {
			return ir.ArrayOf(t)
		}
	}
	return ir.Invalid
}

func (c *checker) floatFits(p syntax.Pos, text string, t ir.Type) bool {
	bits := 64
	if t == ir.F32 {
		bits = 32
	}
	if _, err := strconv.ParseFloat(strings.ReplaceAll(text, "_", ""), bits); err != nil {
		c.errf(p, "%s no cabe en %s", text, t)
		return false
	}
	return true
}
