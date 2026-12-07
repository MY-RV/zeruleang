// Package check revisa el AST (tipos, nombres, movimientos) y lo baja a la IR.
package check

import (
	"fmt"
	"math/big"
	"sort"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// Nombres del preludio: no se pueden declarar.
var prelude = map[string]bool{"stdo": true, "stde": true, "stdi": true, "ref": true, "zr": true}

type varInfo struct {
	v     *ir.Var
	pos   syntax.Pos
	fixed bool
	depth int // cuántos for la rodean
}

type scope struct {
	parent *scope
	vars   map[string]*varInfo
}

type movedAt struct {
	pos syntax.Pos
	to  string
}

// state: qué variables ya no tienen valor en este punto del flujo.
type state struct {
	moved map[*ir.Var]movedAt
	dead  bool // después de return/break/continue: no se llega aquí
}

func (s *state) copy() *state {
	n := &state{moved: make(map[*ir.Var]movedAt, len(s.moved)), dead: s.dead}
	for k, v := range s.moved {
		n.moved[k] = v
	}
	return n
}

// merge une caminos: una variable movida en cualquiera queda movida.
func merge(ss ...*state) *state {
	out := &state{moved: map[*ir.Var]movedAt{}, dead: true}
	for _, s := range ss {
		if s.dead {
			continue
		}
		out.dead = false
		for k, v := range s.moved {
			if _, ok := out.moved[k]; !ok {
				out.moved[k] = v
			}
		}
	}
	return out
}

type loopCtx struct {
	label  string
	depth  int
	breaks []*state
	conts  []*state
}

type checker struct {
	errs  []syntax.Error
	funcs map[string]*ir.Func
	fpos  map[string]syntax.Pos
	scope *scope
	fn    *ir.Func
	st    *state
	loops []*loopCtx
	depth map[*ir.Var]int
}

// Check revisa un archivo y devuelve la IR, o los errores.
func Check(f *syntax.File) (*ir.Program, []syntax.Error) {
	c := &checker{funcs: map[string]*ir.Func{}, fpos: map[string]syntax.Pos{}, depth: map[*ir.Var]int{}}
	prog := &ir.Program{}
	decls := map[*ir.Func]*syntax.FuncDecl{}
	for _, d := range f.Funcs {
		if prelude[d.Name] {
			c.errf(d.Pos, "%s es del preludio; usa otro nombre", d.Name)
			continue
		}
		if p, ok := c.fpos[d.Name]; ok {
			c.errf(d.Pos, "%s() ya existe (línea %d)", d.Name, p.Line)
			continue
		}
		fn := &ir.Func{Name: d.Name, Ret: ir.Void}
		if d.Ret != nil {
			fn.Ret = c.resolveType(d.Ret)
		}
		c.funcs[d.Name] = fn
		c.fpos[d.Name] = d.Pos
		decls[fn] = d
		prog.Funcs = append(prog.Funcs, fn)
	}
	if main, ok := c.funcs["main"]; !ok {
		c.errf(syntax.Pos{Line: 1, Col: 1}, "falta main(): el programa arranca ahí")
	} else if d := decls[main]; len(d.Params) > 0 || d.Ret != nil {
		c.errf(d.Pos, "main() no recibe parámetros ni devuelve nada")
	}
	for _, fn := range prog.Funcs {
		c.funcBody(fn, decls[fn])
	}
	sort.SliceStable(c.errs, func(i, j int) bool {
		a, b := c.errs[i].Pos, c.errs[j].Pos
		return a.Line < b.Line || (a.Line == b.Line && a.Col < b.Col)
	})
	return prog, c.errs
}

func (c *checker) errf(p syntax.Pos, f string, a ...any) {
	c.errs = append(c.errs, syntax.Error{Pos: p, Msg: fmt.Sprintf(f, a...)})
}

func (c *checker) resolveType(te *syntax.TypeExpr) ir.Type {
	if te.Mark != "" {
		c.errf(te.Pos, "todavía no: %s en tipos (préstamo exclusivo / valor)", te.Mark)
		return ir.Invalid
	}
	if te.Optional {
		c.errf(te.Pos, "todavía no: opcionales %s?", te.Name)
		return ir.Invalid
	}
	t, ok := ir.Lookup(te.Name)
	if !ok {
		c.errf(te.Pos, "tipo desconocido %s", te.Name)
		return ir.Invalid
	}
	return t
}

func (c *checker) funcBody(fn *ir.Func, d *syntax.FuncDecl) {
	c.fn = fn
	c.scope = &scope{vars: map[string]*varInfo{}}
	c.st = &state{moved: map[*ir.Var]movedAt{}}
	c.loops = nil
	for _, p := range d.Params {
		t := c.resolveType(p.Type)
		v := c.declare(p.Name, p.Pos, t, true)
		v.Param = true
		fn.Params = append(fn.Params, v)
	}
	fn.Body = c.block(d.Body)
	if fn.Ret != ir.Void && fn.Ret != ir.Invalid && !c.st.dead {
		c.errf(d.Body.End, "falta return: %s() debe devolver %s en todos los caminos", fn.Name, fn.Ret)
	}
}

func (c *checker) lookup(name string) *varInfo {
	for s := c.scope; s != nil; s = s.parent {
		if v, ok := s.vars[name]; ok {
			return v
		}
	}
	return nil
}

// declare registra una variable. Sin shadowing: el nombre no puede existir en ningún
// scope de arriba ni en el módulo. Excepción: _nombre es re-inicializable.
func (c *checker) declare(name string, pos syntax.Pos, t ir.Type, fixed bool) *ir.Var {
	v := &ir.Var{Name: name, Type: t}
	if name == "_" {
		return v
	}
	switch old := c.lookup(name); {
	case old != nil && !strings.HasPrefix(name, "_"):
		c.errf(pos, "%s ya existe (línea %d); zerulean no permite redeclarar ni tapar nombres: usa otro, o _%s si es re-inicializable", name, old.pos.Line, name)
	case c.funcs[name] != nil:
		c.errf(pos, "%s ya existe: es una función (línea %d)", name, c.fpos[name].Line)
	case prelude[name]:
		c.errf(pos, "%s es del preludio; usa otro nombre", name)
	}
	c.scope.vars[name] = &varInfo{v: v, pos: pos, fixed: fixed, depth: len(c.loops)}
	c.depth[v] = len(c.loops)
	return v
}

func (c *checker) push() { c.scope = &scope{parent: c.scope, vars: map[string]*varInfo{}} }
func (c *checker) pop()  { c.scope = c.scope.parent }

func (c *checker) block(b *syntax.Block) *ir.Block {
	c.push()
	defer c.pop()
	out := &ir.Block{}
	for _, s := range b.Stmts {
		if st := c.stmt(s); st != nil {
			out.Stmts = append(out.Stmts, st)
		}
	}
	return out
}

var assignOps = map[syntax.Kind]string{
	syntax.ASSIGN: "=", syntax.ADD_ASSIGN: "+=", syntax.SUB_ASSIGN: "-=",
	syntax.MUL_ASSIGN: "*=", syntax.QUO_ASSIGN: "/=", syntax.REM_ASSIGN: "%=",
}

func (c *checker) stmt(s syntax.Stmt) ir.Stmt {
	switch s := s.(type) {
	case *syntax.DeclStmt:
		want := ir.Invalid
		if s.Type != nil {
			want = c.resolveType(s.Type)
		}
		val := c.expr(s.Value, want)
		t := want
		if s.Type == nil {
			t = val.Type()
		} else {
			c.assignable(val, want, s.Value.ExprPos())
		}
		if val.Type() == ir.Void {
			c.errf(s.Value.ExprPos(), "eso no devuelve nada; no hay valor que guardar en %s", s.Name)
			t = ir.Invalid
		}
		c.consume(val, s.Name, s.Value.ExprPos())
		return &ir.Let{Var: c.declare(s.Name, s.Pos, t, s.Fixed), Value: val}

	case *syntax.AssignStmt:
		return c.assign(s)

	case *syntax.ExprStmt:
		if call, ok := s.X.(*syntax.Call); ok {
			if p := c.printStmt(call); p != nil {
				return p
			}
			return &ir.ExprStmt{X: c.expr(call, ir.Invalid)}
		}
		c.expr(s.X, ir.Invalid)
		c.errf(s.Pos, "esta expresión no hace nada: guárdala (x := …) o quítala")
		return nil

	case *syntax.ReturnStmt:
		r := &ir.Return{}
		switch {
		case s.Value == nil && c.fn.Ret != ir.Void && c.fn.Ret != ir.Invalid:
			c.errf(s.Pos, "%s() debe devolver %s", c.fn.Name, c.fn.Ret)
		case s.Value != nil && c.fn.Ret == ir.Void:
			c.errf(s.Value.ExprPos(), "%s() no devuelve nada; quita el valor o declara el tipo: %s(): T", c.fn.Name, c.fn.Name)
		case s.Value != nil:
			r.Value = c.expr(s.Value, c.fn.Ret)
			c.assignable(r.Value, c.fn.Ret, s.Value.ExprPos())
			c.consume(r.Value, "return", s.Value.ExprPos())
		}
		c.st.dead = true
		return r

	case *syntax.IfStmt:
		return c.ifStmt(s)

	case *syntax.ForStmt:
		return c.forStmt(s)

	case *syntax.BranchStmt:
		word := "break"
		if s.Tok == syntax.CONTINUE {
			word = "continue"
		}
		lc := c.findLoop(s.Label)
		if lc == nil {
			if s.Label != "" {
				c.errf(s.Pos, "no hay un for con #%s alrededor", s.Label)
			} else {
				c.errf(s.Pos, "%s fuera de un for", word)
			}
			return nil
		}
		if s.Tok == syntax.BREAK {
			lc.breaks = append(lc.breaks, c.st.copy())
		} else {
			lc.conts = append(lc.conts, c.st.copy())
		}
		c.st.dead = true
		if s.Tok == syntax.BREAK {
			return &ir.Break{Label: s.Label}
		}
		return &ir.Continue{Label: s.Label}

	case *syntax.Block:
		return c.block(s)
	}
	panic(fmt.Sprintf("stmt desconocido %T", s))
}

func (c *checker) findLoop(label string) *loopCtx {
	for i := len(c.loops) - 1; i >= 0; i-- {
		if label == "" || c.loops[i].label == label {
			return c.loops[i]
		}
	}
	return nil
}

func (c *checker) assign(s *syntax.AssignStmt) ir.Stmt {
	id, ok := s.Target.(*syntax.Ident)
	if !ok {
		c.errf(s.Target.ExprPos(), "todavía no: asignar a algo que no sea una variable")
		return nil
	}
	vi := c.lookup(id.Name)
	if vi == nil {
		if c.funcs[id.Name] != nil {
			c.errf(id.Pos, "%s es una función; no se le asigna", id.Name)
		} else {
			c.errf(id.Pos, "%s no existe; para declararla usa %s := …", id.Name, id.Name)
		}
		c.expr(s.Value, ir.Invalid)
		return nil
	}
	op := assignOps[s.Op]
	switch {
	case vi.v.Param:
		c.errf(id.Pos, "%s es un parámetro (préstamo); no se reasigna", id.Name)
	case vi.fixed:
		c.errf(id.Pos, "%s es fija (!); no se reasigna", id.Name)
	}
	if op != "=" {
		c.use(vi, id.Pos)
	}
	val := c.expr(s.Value, vi.v.Type)
	c.assignable(val, vi.v.Type, s.Value.ExprPos())
	t := vi.v.Type
	if op != "=" && t != ir.Invalid {
		if !(t.IsNumeric() || (t == ir.String && op == "+=")) {
			c.errf(s.Pos, "%s no aplica a %s", op, t)
		}
	}
	c.consume(val, id.Name, s.Value.ExprPos())
	if op == "=" {
		delete(c.st.moved, vi.v)
	}
	vi.v.Reassigned = true
	return &ir.Assign{Var: vi.v, Op: op, Value: val}
}

func (c *checker) ifStmt(s *syntax.IfStmt) ir.Stmt {
	out := &ir.If{Cond: c.cond(s.Cond)}
	before := c.st.copy()
	out.Then = c.block(s.Then)
	afterThen := c.st
	c.st = before
	switch e := s.Else.(type) {
	case *syntax.Block:
		out.Else = c.block(e)
	case *syntax.IfStmt:
		out.Else = c.ifStmt(e)
	}
	c.st = merge(afterThen, c.st)
	return out
}

func (c *checker) forStmt(s *syntax.ForStmt) ir.Stmt {
	if s.Label != "" && c.findLabel(s.Label) {
		c.errf(s.Pos, "ya hay un for con #%s alrededor", s.Label)
	}
	lc := &loopCtx{label: s.Label, depth: len(c.loops) + 1}
	out := &ir.Loop{Label: s.Label}
	entry := c.st.copy()
	c.push()
	switch s.Kind {
	case syntax.ForInfinite:
		out.Kind = ir.LoopInfinite
	case syntax.ForCond:
		out.Kind = ir.LoopWhile
		out.Cond = c.cond(s.Cond)
	case syntax.ForIn:
		out.Kind = ir.LoopRange
		rng, ok := s.Iter.(*syntax.RangeExpr)
		if !ok {
			c.errf(s.Iter.ExprPos(), "todavía no: for … in sobre colecciones; por ahora rangos a..b")
			break
		}
		if s.Key != "" {
			c.errf(s.Pos, "for i, v in es para colecciones; en un rango usa for %s in …", s.Value)
		}
		lo, hi := c.operands(rng.Lo, rng.Hi, ir.Invalid)
		t := lo.Type()
		if t != ir.Invalid && hi.Type() != ir.Invalid {
			if t != hi.Type() {
				c.errf(rng.Pos, "el rango mezcla %s y %s", t, hi.Type())
			} else if !t.IsInt() {
				c.errf(rng.Pos, "un rango necesita enteros, no %s", t)
			}
		}
		out.Lo, out.Hi, out.Incl = lo, hi, rng.Incl
		c.loops = append(c.loops, lc) // la variable del for vive dentro del loop
		out.Var = c.declare(s.Value, s.Pos, t, true)
		c.loops = c.loops[:len(c.loops)-1]
	}
	c.loops = append(c.loops, lc)
	out.Body = c.block(s.Body)
	c.loops = c.loops[:len(c.loops)-1]
	c.pop()

	// Vuelta siguiente: lo movido adentro de algo declarado afuera ya no está.
	back := merge(append(lc.conts, c.st)...)
	if !back.dead {
		for v, m := range back.moved {
			if _, was := entry.moved[v]; !was && c.depth[v] < lc.depth {
				c.errf(m.pos, "%s se mueve dentro del for: en la siguiente vuelta ya no tiene valor. Usa clone %s", v.Name, v.Name)
			}
		}
	}
	if s.Kind == syntax.ForInfinite {
		c.st = merge(lc.breaks...)
	} else {
		c.st = merge(append([]*state{entry, back}, lc.breaks...)...)
	}
	return out
}

func (c *checker) findLabel(l string) bool {
	for _, lc := range c.loops {
		if lc.label == l {
			return true
		}
	}
	return false
}

func (c *checker) cond(e syntax.Expr) ir.Expr {
	x := c.expr(e, ir.Bool)
	if t := x.Type(); t != ir.Bool && t != ir.Invalid {
		c.errf(e.ExprPos(), "la condición debe ser bool, es %s (zerulean no convierte números a bool)", t)
	}
	return x
}

func (c *checker) assignable(x ir.Expr, want ir.Type, p syntax.Pos) {
	got := x.Type()
	if got == ir.Invalid || want == ir.Invalid || got == ir.Never || got == want {
		return
	}
	c.errf(p, "esperaba %s, llegó %s", want, got)
}

// use: leer una variable que ya se movió es error (como Rust).
func (c *checker) use(vi *varInfo, p syntax.Pos) {
	if m, ok := c.st.moved[vi.v]; ok && !c.st.dead {
		dest := "a " + m.to
		if m.to == "return" {
			dest = "con return"
		}
		c.errf(p, "%s ya no tiene valor: se movió %s (línea %d). Usa clone %s si necesitas una copia", vi.v.Name, dest, m.pos.Line, vi.v.Name)
		delete(c.st.moved, vi.v)
	}
}

// consume: guardar o devolver una variable dueña la mueve (x := y mueve, como Rust).
func (c *checker) consume(x ir.Expr, to string, p syntax.Pos) {
	ref, ok := x.(*ir.VarRef)
	if !ok || ref.Var.Param || ref.Var.Type != ir.String {
		return
	}
	c.st.moved[ref.Var] = movedAt{pos: p, to: to}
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

// operands revisa dos lados; un literal sin sufijo toma el tipo del otro lado.
func (c *checker) operands(x, y syntax.Expr, want ir.Type) (ir.Expr, ir.Expr) {
	if isUntyped(x) && !isUntyped(y) {
		ye := c.expr(y, want)
		return c.expr(x, ye.Type()), ye
	}
	xe := c.expr(x, want)
	return xe, c.expr(y, xe.Type())
}

var binOps = map[syntax.Kind]string{
	syntax.ADD: "+", syntax.SUB: "-", syntax.MUL: "*", syntax.QUO: "/", syntax.REM: "%",
	syntax.EQL: "==", syntax.NEQ: "!=", syntax.LSS: "<", syntax.LEQ: "<=", syntax.GTR: ">",
	syntax.GEQ: ">=", syntax.LAND: "&&", syntax.LOR: "||",
}

func (c *checker) expr(e syntax.Expr, want ir.Type) ir.Expr {
	switch e := e.(type) {
	case *syntax.Paren:
		return c.expr(e.X, want)
	case *syntax.IntLit:
		return c.intLit(e.Pos, e.Text, e.Suffix, false, want)
	case *syntax.FloatLit:
		return c.floatLit(e.Pos, e.Text, e.Suffix, false, want)
	case *syntax.BoolLit:
		return &ir.Const{T: ir.Bool, Text: fmt.Sprint(e.Value)}
	case *syntax.NilLit:
		c.errf(e.Pos, "todavía no: nil (llega con los opcionales T?)")
		return bad
	case *syntax.StringLit:
		return c.stringLit(e)
	case *syntax.Ident:
		return c.ident(e)
	case *syntax.Binary:
		return c.binary(e, want)
	case *syntax.Unary:
		return c.unary(e, want)
	case *syntax.CloneExpr:
		x := c.expr(e.X, want)
		if x.Type() == ir.Void {
			c.errf(e.Pos, "no hay valor que clonar")
			return bad
		}
		return &ir.Clone{X: x}
	case *syntax.Call:
		return c.call(e)
	case *syntax.Selector:
		if id, ok := e.X.(*syntax.Ident); ok && prelude[id.Name] && c.lookup(id.Name) == nil {
			c.errf(e.Pos, "%s.%s es una instrucción, no un valor", id.Name, e.Name)
		} else {
			c.errf(e.Pos, "todavía no: campos y métodos (.%s)", e.Name)
		}
		return bad
	case *syntax.Ternary:
		cond := c.cond(e.Cond)
		a, b := c.operands(e.A, e.B, want)
		if a.Type() != ir.Invalid && b.Type() != ir.Invalid && a.Type() != b.Type() {
			c.errf(e.Pos, "las dos ramas deben ser del mismo tipo: %s y %s", a.Type(), b.Type())
			return bad
		}
		if a.Type() == ir.Invalid || b.Type() == ir.Invalid {
			return bad
		}
		c.consume(a, "el ternario", e.A.ExprPos())
		c.consume(b, "el ternario", e.B.ExprPos())
		return &ir.Cond{C: cond, A: a, B: b}
	case *syntax.RangeExpr:
		c.errf(e.Pos, "un rango a..b solo va en for … in")
		return bad
	}
	panic(fmt.Sprintf("expr desconocida %T", e))
}

func (c *checker) stringLit(e *syntax.StringLit) ir.Expr {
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
		return &ir.Str{Value: sb.String()}
	}
	out := &ir.Interp{}
	for _, p := range e.Parts {
		if p.Expr == nil {
			out.Parts = append(out.Parts, ir.Part{Lit: p.Lit})
			continue
		}
		x := c.expr(p.Expr, ir.Invalid)
		if t := x.Type(); t != ir.Invalid && !t.IsPrintable() {
			c.errf(p.Expr.ExprPos(), "eso no tiene valor para interpolar")
		}
		out.Parts = append(out.Parts, ir.Part{Expr: x})
	}
	return out
}

func (c *checker) ident(e *syntax.Ident) ir.Expr {
	vi := c.lookup(e.Name)
	if vi == nil {
		switch {
		case c.funcs[e.Name] != nil:
			c.errf(e.Pos, "%s es una función; llámala: %s(…)", e.Name, e.Name)
		case prelude[e.Name]:
			c.errf(e.Pos, "%s se usa así: %s.line(…)", e.Name, e.Name)
		default:
			c.errf(e.Pos, "%s no existe", e.Name)
		}
		return bad
	}
	c.use(vi, e.Pos)
	return &ir.VarRef{Var: vi.v}
}

func (c *checker) binary(e *syntax.Binary, want ir.Type) ir.Expr {
	op := binOps[e.Op]
	switch e.Op {
	case syntax.LAND, syntax.LOR:
		x, y := c.expr(e.X, ir.Bool), c.expr(e.Y, ir.Bool)
		for _, s := range []ir.Expr{x, y} {
			if t := s.Type(); t != ir.Bool && t != ir.Invalid {
				c.errf(e.Pos, "%s necesita bool a los dos lados, hay %s", op, t)
				return bad
			}
		}
		return &ir.Binary{Op: op, X: x, Y: y, T: ir.Bool}
	case syntax.EQL, syntax.NEQ, syntax.LSS, syntax.LEQ, syntax.GTR, syntax.GEQ:
		x, y := c.operands(e.X, e.Y, ir.Invalid)
		t := x.Type()
		if t == ir.Invalid || y.Type() == ir.Invalid {
			return bad
		}
		if t != y.Type() {
			c.errf(e.Pos, "no se comparan %s y %s", t, y.Type())
			return bad
		}
		ordering := e.Op != syntax.EQL && e.Op != syntax.NEQ
		if ordering && !(t.IsNumeric() || t == ir.String) || !t.IsPrintable() {
			c.errf(e.Pos, "%s no aplica a %s", op, t)
			return bad
		}
		return &ir.Binary{Op: op, X: x, Y: y, T: ir.Bool}
	}
	x, y := c.operands(e.X, e.Y, want)
	t := x.Type()
	if t == ir.Invalid || y.Type() == ir.Invalid {
		return bad
	}
	if t != y.Type() {
		c.errf(e.Pos, "no se mezclan %s y %s en %s", t, y.Type(), op)
		return bad
	}
	if !(t.IsNumeric() || (t == ir.String && op == "+")) {
		c.errf(e.Pos, "%s no aplica a %s", op, t)
		return bad
	}
	return &ir.Binary{Op: op, X: x, Y: y, T: t}
}

func (c *checker) unary(e *syntax.Unary, want ir.Type) ir.Expr {
	if e.Op == syntax.NOT {
		x := c.expr(e.X, ir.Bool)
		if t := x.Type(); t != ir.Bool && t != ir.Invalid {
			c.errf(e.Pos, "! necesita bool, hay %s", t)
			return bad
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
	if t := x.Type(); t != ir.Invalid && !(t.IsSigned() || t.IsFloat()) {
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
		fromInt = t.IsFloat()
	case want.IsInt():
		t = want
	case want.IsFloat():
		t, fromInt = want, true
	}
	sign := ""
	if neg {
		sign = "-"
	}
	if t.IsInt() {
		v, ok := new(big.Int).SetString(strings.ReplaceAll(text, "_", ""), 10)
		if !ok {
			c.errf(p, "entero inválido %s", text)
			return bad
		}
		if neg {
			v.Neg(v)
		}
		bits := map[ir.Type]uint{ir.I8: 8, ir.I16: 16, ir.I32: 32, ir.I64: 64, ir.U8: 8, ir.U16: 16, ir.U32: 32, ir.U64: 64}[t]
		lo, hi := new(big.Int), new(big.Int).Lsh(big.NewInt(1), bits)
		if t.IsSigned() {
			hi.Rsh(hi, 1)
			lo.Neg(hi)
		}
		hi.Sub(hi, big.NewInt(1))
		if v.Cmp(lo) < 0 || v.Cmp(hi) > 0 {
			c.errf(p, "%s%s no cabe en %s (va de %s a %s)", sign, text, t, lo, hi)
			return bad
		}
	}
	return &ir.Const{T: t, Text: sign + text, FromInt: fromInt}
}

func (c *checker) floatLit(p syntax.Pos, text, suffix string, neg bool, want ir.Type) ir.Expr {
	t := ir.F64
	switch {
	case suffix != "":
		t, _ = ir.Lookup(suffix)
		if !t.IsFloat() {
			c.errf(p, "%s%s: un decimal no puede ser %s", text, suffix, t)
			return bad
		}
	case want.IsFloat():
		t = want
	}
	if neg {
		text = "-" + text
	}
	return &ir.Const{T: t, Text: text}
}

func (c *checker) call(e *syntax.Call) ir.Expr {
	switch f := e.Fun.(type) {
	case *syntax.Ident:
		fn := c.funcs[f.Name]
		if fn == nil {
			if c.lookup(f.Name) != nil {
				c.errf(f.Pos, "%s no es una función", f.Name)
			} else {
				c.errf(f.Pos, "la función %s no existe", f.Name)
			}
			for _, a := range e.Args {
				c.expr(a, ir.Invalid)
			}
			return bad
		}
		if f.Name == "main" {
			c.errf(f.Pos, "main() no se llama: el programa arranca ahí")
		}
		if len(e.Args) != len(fn.Params) {
			c.errf(e.Pos, "%s() pide %d argumento(s), recibió %d", f.Name, len(fn.Params), len(e.Args))
			return bad
		}
		out := &ir.Call{Func: fn}
		for i, a := range e.Args {
			x := c.expr(a, fn.Params[i].Type)
			c.assignable(x, fn.Params[i].Type, a.ExprPos())
			out.Args = append(out.Args, x)
		}
		return out
	case *syntax.Selector:
		c.expr(f, ir.Invalid) // reporta el error que toque
		return bad
	}
	c.errf(e.Pos, "eso no se puede llamar")
	return bad
}

// printStmt: stdo.line(x) · stdo.write(x) · stde.line(x) · stde.write(x).
// Devuelve nil si call no es de stdo/stde.
func (c *checker) printStmt(call *syntax.Call) ir.Stmt {
	sel, ok := call.Fun.(*syntax.Selector)
	if !ok {
		return nil
	}
	id, ok := sel.X.(*syntax.Ident)
	if !ok || c.lookup(id.Name) != nil {
		return nil
	}
	switch id.Name {
	case "stdo", "stde":
	case "stdi":
		c.errf(sel.Pos, "todavía no: stdi")
		return &ir.ExprStmt{X: bad}
	default:
		return nil
	}
	p := &ir.Print{Stderr: id.Name == "stde"}
	switch sel.Name {
	case "line":
		p.Newline = true
	case "write":
	default:
		c.errf(sel.Pos, "%s tiene line y write, no %s", id.Name, sel.Name)
		return &ir.ExprStmt{X: bad}
	}
	switch {
	case len(call.Args) > 1:
		c.errf(call.Args[1].ExprPos(), "%s.%s recibe un solo valor; para juntar usa interpolación: \"{a} {b}\"", id.Name, sel.Name)
	case len(call.Args) == 0 && !p.Newline:
		c.errf(call.Pos, "%s.write necesita un valor", id.Name)
	case len(call.Args) == 1:
		p.Arg = c.expr(call.Args[0], ir.Invalid)
		if t := p.Arg.Type(); t != ir.Invalid && !t.IsPrintable() {
			c.errf(call.Args[0].ExprPos(), "eso no tiene valor para imprimir")
		}
	}
	return p
}
