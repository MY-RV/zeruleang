package check

import (
	"fmt"
	"math/big"
	"strconv"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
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
	x := c.optionalExpr(e)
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
		if genericConditionCanFail(x.Type().(*ir.TypeParam)) {
			return &ir.ChoiceTruth{X: x}
		}
	case ir.KVoid:
		c.errf(e.ExprPos(), "la condición necesita un valor; usa una expresión con resultado")
		return bad
	}
	return &ir.AlwaysTrue{X: x}
}

func (c *checker) logicalCond(e syntax.Expr) ir.Expr {
	x := c.optionalExpr(e)
	if x.Type().Kind() == ir.KOptional {
		return optionalTruth(x)
	}
	if t := x.Type(); t != ir.Bool && t != ir.Invalid {
		c.errf(e.ExprPos(), "la condición debe ser bool o T?, es %s (zerulean no convierte números a bool)", t)
	}
	return x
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
func (c *checker) checkedOptionalExpr(e syntax.Expr) ir.Expr {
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

func (c *checker) assignable(x ir.Expr, want ir.Type, p syntax.Pos) {
	got := x.Type()
	if g, ok := got.(*ir.Function); ok {
		if w, ok := want.(*ir.Function); ok {
			if functionFits(g, w) {
				return
			}
			if g.LendsCapture != w.LendsCapture && capability(g.Mode) <= capability(w.Mode) {
				c.errf(p, "esta firma mezcla funciones que prestan su captura con funciones que entregan el resultado; usa firmas separadas")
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
	c.errf(p, "esperaba %s, llegó %s%s", want, got, handleHint(got))
}

func (c *checker) emptyError(x ir.Expr, p syntax.Pos) {
	if ref, ok := x.(*ir.VarRef); ok {
		c.errf(p, "%s puede estar vacío; revisa %s != nil antes", ref.Var.Name, ref.Var.Name)
	} else {
		c.errf(p, "el valor puede estar vacío; revisa != nil antes")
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
		return e.Op != syntax.NOT && isUntyped(e.X)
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
		ye := c.expr(y, want)
		hint := ye.Type()
		if o, ok := hint.(*ir.Optional); ok {
			hint = o.Elem
		}
		return c.expr(x, hint), ye
	}
	if c.typeHint(y).Kind() == ir.KUnion && c.typeHint(x).Kind() != ir.KUnion {
		ye := c.expr(y, want)
		return c.expr(x, ye.Type()), ye
	}
	xe := c.expr(x, want)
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

func (c *checker) checkedExpr(e syntax.Expr, want ir.Type) ir.Expr {
	if checked, ok := e.(*syntax.Checked); ok {
		return checked.X.(ir.Expr)
	}
	if _, ok := unparen(e).(*syntax.NilLit); ok {
		if want.Kind() == ir.KOptional {
			return &ir.Nil{T: want}
		}
		c.errf(e.ExprPos(), "nil necesita un tipo opcional; anota el tipo T?")
		return bad
	}
	if coalesce, ok := unparen(e).(*syntax.Binary); ok && coalesce.Op == syntax.COALESCE {
		if _, nilLeft := unparen(coalesce.X).(*syntax.NilLit); nilLeft {
			y := c.consume(c.expr(coalesce.Y, want), transferPurpose{kind: moveCoalesce}, coalesce.Pos)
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
	if c.exprPositions != nil && ir.IsOwned(x.Type()) {
		c.exprPositions[x] = e.ExprPos()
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
		if target == ir.Rune {
			x := c.expr(e.X, ir.Invalid)
			if ir.IsInt(x.Type()) {
				return &ir.NumberLookup{X: x, T: target}
			}
			if x.Type() != ir.Invalid {
				c.errf(e.Pos, "as a rune necesita un entero; llegó %s", x.Type())
			}
			return bad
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
			c.errf(e.Pos, "as valida uniones de literales; si el valor ya es de un tipo miembro, basta anotar la unión en la declaración")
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
		if ir.IsError(x.Type()) {
			x = c.consume(x, transferPurpose{kind: moveArgument, name: "raise"}, e.X.ExprPos())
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
			if info := c.constantDecls[d]; info != nil && info.extern != nil {
				c.errf(e.Pos, "%s solo se usa para llamar a sus funciones de C", d.Name)
				return bad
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
		c.errf(e.Pos, "el desarme :{…} va directamente en el destino de lock")
		return bad
	case *syntax.AddressExpr:
		return c.address(e, false)
	case *syntax.DerefExpr:
		return c.deref(e)
	case *syntax.CloneExpr:
		outer := c.cloning
		c.cloning = unparen(e.X)
		hint := want
		if want.Kind() == ir.KIterator || want.Kind() == ir.KInterface && want != ir.UTF || want.Kind() == ir.KUnion {
			hint = ir.Invalid
		}
		opened := c.openGet
		c.openGet = c.cloning
		x := c.expr(e.X, hint)
		c.openGet = opened
		c.cloning = outer
		if get := openedGet(x); get != nil {
			cloned := c.cloned(e, x, want)
			if cloned.Type() == ir.Invalid {
				return bad
			}
			return lookupResult(get, cloned)
		}
		return c.cloned(e, x, want)
	case *syntax.Call:
		return c.call(e, want)
	case *syntax.StructLit:
		return c.structLit(e, want)
	case *syntax.Selector:
		if limit := c.numberLimit(e); limit != nil {
			return limit
		}
		if fn := c.mathAssociated(e); fn != nil {
			return c.mathValue(e, fn, want)
		}
		if e.Optional {
			return c.optionalField(e)
		}
		if e.Name == "release" && (c.typeHint(e.X) == ir.ActiveLock || c.typeHint(e.X) == ir.OptionalOf(ir.ActiveLock)) {
			return c.arrowExpr(&syntax.Arrow{Pos: e.Pos, Value: &syntax.Call{Pos: e.Pos, Fun: e}}, want)
		}
		if en, ok := c.enumSelector(e); ok {
			return en
		}
		if id, ok := e.X.(*syntax.Ident); ok && prelude[id.Name] && !c.userName(id.Name) {
			c.errf(e.Pos, "%s.%s es una instrucción, no un valor", id.Name, e.Name)
			return bad
		}
		if e.Name == "len" && (c.typeHint(e.X).Kind() == ir.KArray || ir.IsText(c.typeHint(e.X))) {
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
			return c.consumeCursor(value, transferPurpose{kind: moveConditional}, expr.ExprPos())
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
			x = c.containerElement(x, transferPurpose{kind: moveTuple}, v.ExprPos())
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
		releases = append(releases, c.hold(x))
		out.Parts = append(out.Parts, ir.Part{Expr: c.stringValue(x, p.Expr.ExprPos(), "interpolar")})
	}
	return out
}

func (c *checker) implicitField(name string) bool {
	if c.fn == nil || c.fn.Receiver == nil {
		return false
	}
	st, ok := c.fn.Owner.(*ir.Struct)
	return ok && st.FieldByName(name) != nil
}

func (c *checker) ident(e *syntax.Ident) ir.Expr {
	vi := c.lookup(e.Name)
	if vi == nil && c.implicitField(e.Name) {
		return c.field(&syntax.Selector{Pos: e.Pos, X: &syntax.Ident{Pos: e.Pos, Name: "this"}, Name: e.Name}, true)
	}
	if vi == nil {
		switch {
		case e.Name == "this":
			c.errf(e.Pos, "this solo existe dentro de un método de instancia")
		case c.funcs[e.Name] != nil:
			c.errf(e.Pos, "%s es una función; llámala: %s(…)", e.Name, e.Name)
		case e.Name == "mem":
			c.errf(e.Pos, "mem no existe; usa import { mem } from \"zr:memory\"")
		case prelude[e.Name]:
			c.errf(e.Pos, "%s se usa así: %s.line(…)", e.Name, e.Name)
		case !c.nameHint(e.Pos, e.Name):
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
	if e.Op == syntax.IDENTICAL {
		return c.identity(e)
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
		if lit, ok := unparen(e.Y).(*syntax.StringLit); ok && ir.OptionalReadLoan(x) && o.Elem == ir.String && want.Kind() != ir.KOptional && (len(lit.Parts) == 0 || len(lit.Parts) == 1 && lit.Parts[0].Expr == nil) {
			return &ir.Coalesce{X: x, Y: c.expr(e.Y, ir.String), T: ir.String, Borrowed: true}
		}
		if !ir.OptionalReadLoan(x) || !ir.IsCopy(o.Elem) {
			x = c.consume(x, transferPurpose{kind: moveCoalesce}, e.Pos)
		}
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
		y = c.consume(y, transferPurpose{kind: moveCoalesce}, e.Pos)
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
		equality := op == "==" || op == "!="
		if equality {
			x, y = liftOperands(x, y)
			t = x.Type()
		}
		if !equality && t.Kind() == ir.KOptional {
			c.emptyError(x, e.X.ExprPos())
			return bad
		}
		if !equality && y.Type().Kind() == ir.KOptional {
			c.emptyError(y, e.Y.ExprPos())
			return bad
		}
		if equality {
			if cmp := c.handleComparison(op, x, y, e.Pos); cmp != nil {
				return cmp
			}
		}
		if t == c.errorType || y.Type() == c.errorType {
			c.errf(e.Pos, "Error solo se compara con nil; usa Error?")
			return bad
		}
		if ir.IsTime(t) || ir.IsTime(y.Type()) {
			return c.timeBinary(e, op, x, y)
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
		if !ordering && ir.ComparesByParts(t) {
			if why := c.collectionIssue(t, false, e.Pos); why != "" {
				c.errf(e.Pos, "%s no se puede comparar: %s", t, why)
				return bad
			}
			return &ir.Binary{Op: op, X: x, Y: y, T: ir.Bool}
		}
		if !generic && (ordering && !(ir.IsNumeric(t) || t == ir.Rune || t == ir.String) || !(ir.IsPrimitive(t) || t.Kind() == ir.KEnum || t.Kind() == ir.KUnion && t.(*ir.Union).LiteralOnly())) {
			c.errf(e.Pos, "%s no aplica a %s%s", op, t, handleHint(t))
			return bad
		}
		return &ir.Binary{Op: op, X: x, Y: y, T: ir.Bool}
	}
	x, y := c.binaryOperands(e, want)
	if !ir.IsShift(op) {
		x, y = widenOperands(x, y)
	}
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
	if ir.IsTime(t) || ir.IsTime(y.Type()) {
		return c.timeBinary(e, op, x, y)
	}
	if call := c.protocolBinary(op, x, y, e.Pos); call != nil {
		return call
	}
	if ir.IsShift(op) {
		if !ir.IsBitInteger(t) {
			c.errf(e.Pos, "%s no aplica a %s%s", op, t, handleHint(t))
			return bad
		}
		c.checkShift(t, y, e.Y.ExprPos())
		return &ir.Binary{Op: op, X: x, Y: y, T: t}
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
			c.errf(e.Pos, "no se mezclan %s y %s en %s%s", t, y.Type(), op, handleHint(t)+handleHint(y.Type()))
		}
		return bad
	}

	if !builtinOperator(t, op) {
		c.errf(e.Pos, "%s no aplica a %s%s", op, t, handleHint(t))
		return bad
	}
	if op == "/" {
		c.checkDivisor(y, e.Y.ExprPos())
	}
	return &ir.Binary{Op: op, X: x, Y: y, T: t}
}

func (c *checker) cloned(e *syntax.CloneExpr, x ir.Expr, want ir.Type) ir.Expr {
	if cloned := c.customClone(x, e.Pos); cloned != nil {
		return cloned
	}
	if containsActive(x.Type()) {
		c.errf(e.Pos, "ActiveLock no se puede clonar")
		return bad
	}
	if handle := cloneHandle(x); handle != nil {
		return handle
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
		if i, ok := x.Type().(*ir.Interface); ok && ir.IsMemoryInterface(i) {
			c.errf(e.Pos, "Memory no se puede clonar; conserva el préstamo o clona el tipo concreto")
			return bad
		}
		if containsUninit(x.Type()) {
			c.errf(e.Pos, "la reserva de mem.uninit no se puede clonar")
			return bad
		}
		if containsOwner(x.Type()) {
			c.errf(e.Pos, "el dueño de mem.create no se puede clonar")
			return bad
		}
		c.cloneValueError(x.Type(), e.Pos)
		return bad
	}
	if x.Type() == ir.Void {
		c.errf(e.Pos, "no hay valor que clonar")
		return bad
	}
	// La promoción a opcional no cambia la presencia del valor clonado.
	if u, ok := x.(*ir.UnionValue); ok && u.X != nil {
		u.X = &ir.Clone{X: u.X}
		return u
	}
	if some, ok := x.(*ir.Some); ok {
		return &ir.Some{X: &ir.Clone{X: some.X}}
	}
	return &ir.Clone{X: x}
}

func (c *checker) unary(e *syntax.Unary, want ir.Type) ir.Expr {
	if e.Op == syntax.TILDE {
		if ir.IsFloat(want) {
			want = ir.Invalid
		}
		x := c.expr(e.X, want)
		if fn := c.method(x.Type(), "[~]", false); fn != nil {
			return c.protocolCall(fn, x, nil, e.Pos)
		}
		if !ir.IsBitInteger(x.Type()) {
			if x.Type() != ir.Invalid {
				c.errf(e.Pos, "~ necesita un entero, hay %s", x.Type())
			}
			return bad
		}
		return &ir.Unary{Op: "~", X: x}
	}
	if e.Op == syntax.NOT {
		x := c.expr(e.X, ir.Invalid)
		if fn := c.method(x.Type(), "[!]", false); fn != nil {
			return c.protocolCall(fn, x, nil, e.Pos)
		}
		if ir.IsInt(x.Type()) {
			c.errf(e.Pos, "! es para bool; para voltear los bits de un entero usa ~")
			return bad
		}
		if x.Type() != ir.Bool && x.Type() != ir.Invalid {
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
	x := c.expr(e.X, want)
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
		x = c.containerElement(x, transferPurpose{kind: moveArray}, elem.ExprPos())
		elems = append(elems, x)
	}
	if !typed || a.Len == nil {
		a = ir.ArrayOf(t)
	}
	return &ir.ArrayLit{T: a, Elems: elems}
}

func (c *checker) index(e *syntax.Index) ir.Expr {
	x := c.expr(e.X, ir.Invalid)
	if fn := c.indexMethod(e, x.Type()); fn != nil {
		return c.indexCall(e, fn, x)
	}
	defer c.hold(x)()
	if call, ok := x.(*ir.StringCall); ok && (call.Name == "bytes" || call.Name == "runes") {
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
	if ir.IsFiltered(x.Type()) {
		if c.writingIndex(e) {
			c.errf(e.Pos, "el recorrido presta sus elementos; no se pueden modificar")
			return bad
		}
		return &ir.Index{X: x, At: i, T: ir.CollectionElement(x.Type())}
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
