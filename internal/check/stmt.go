package check

import (
	"fmt"
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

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
	case *syntax.SwitchExpr:
		return c.switchExpr(s, ir.Void, false).(*ir.Switch)
	case *syntax.DeclStmt:
		want := ir.Invalid
		if s.Type != nil {
			want = c.resolveType(s.Type)
		}
		val := c.expr(s.Value, want)
		if g, ok := val.Type().(*ir.Group); ok {
			if s.Type != nil {
				c.assignable(val, want, s.Value.ExprPos())
			}
			return c.groupLocal(s, val, g)
		}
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
		if val.Type().Kind() == ir.KTuple {
			c.errf(s.Pos, "todavía no: tuplas como valores; desarma con a, b := …")
		}
		val = c.consume(val, s.Name, s.Value.ExprPos())
		return &ir.Let{Var: c.declare(s.Name, s.Pos, t, s.Fixed), Value: val}

	case *syntax.MultiStmt:
		return c.multi(s)
	case *syntax.AssignStmt:
		return c.assign(s)

	case *syntax.ExprStmt:
		if sw, ok := unparen(s.X).(*syntax.SwitchExpr); ok {
			return c.switchExpr(sw, ir.Void, false).(*ir.Switch)
		}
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
		if c.blockReturn != nil {
			return c.blockExit(s)
		}
		r := &ir.Return{}
		switch {
		case s.Value == nil && c.fn.Ret != ir.Void && c.fn.Ret != ir.Invalid:
			c.errf(s.Pos, "%s() debe devolver %s", c.fn.Name, c.fn.Ret)
		case s.Value != nil && c.fn.Ret == ir.Void:
			c.errf(s.Value.ExprPos(), "%s() no devuelve nada; quita el valor o declara el tipo: %s(): T", c.fn.Name, c.fn.Name)
		case s.Value != nil:
			r.Value = c.expr(s.Value, c.fn.Ret)
			c.assignable(r.Value, c.fn.Ret, s.Value.ExprPos())
			if _, tuple := r.Value.(*ir.TupleValue); !tuple {
				r.Value = c.consume(r.Value, "return", s.Value.ExprPos())
			}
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
		branchLabel := s.Label
		if c.blockReturn != nil && lc.depth <= c.blockReturn.loopDepth {
			if lc.out.Label == "" {
				lc.out.Label = c.freshName("loop")
			}
			branchLabel = lc.out.Label
		}
		if s.Tok == syntax.BREAK {
			return &ir.Break{Label: branchLabel}
		}
		return &ir.Continue{Label: branchLabel}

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
	if target, ok := unparen(s.Target).(*syntax.Index); ok {
		// La asignación simple evalúa el valor antes del lugar de destino.
		var v ir.Expr
		if s.Op == syntax.ASSIGN {
			v = c.expr(s.Value, c.typeHint(target))
			v = c.consume(v, "el elemento", s.Value.ExprPos())
		}
		x, ok := c.index(target).(*ir.Index)
		if !ok {
			if v == nil {
				c.expr(s.Value, ir.Invalid)
			}
			return nil
		}
		c.mutable(x.X, target.Pos)
		defer c.hold(x.X)()
		if v == nil {
			v = c.expr(s.Value, x.Type())
		}
		c.assignable(v, x.Type(), s.Value.ExprPos())
		op := assignOps[s.Op]
		if op != "=" && x.Type() != ir.Invalid && !(ir.IsNumeric(x.Type()) || x.Type() == ir.String && op == "+=") {
			c.errf(s.Pos, "%s no aplica a %s", op, x.Type())
		}
		c.usePlace(x.X, s.Pos)
		return &ir.IndexAssign{Target: x, Op: op, Value: v}
	}
	if sel, ok := unparen(s.Target).(*syntax.Selector); ok {
		return c.fieldAssign(s, sel)
	}
	id, ok := unparen(s.Target).(*syntax.Ident)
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
	if vi.group != nil {
		return c.groupAssign(s, vi)
	}
	op := assignOps[s.Op]
	switch {
	case vi.v.Param:
		c.errf(id.Pos, "%s es un parámetro (préstamo); no se reasigna", id.Name)
	case vi.fixed:
		c.errf(id.Pos, "%s es fija (!); no se reasigna", id.Name)
	case c.borrowed(vi.v):
		c.errf(id.Pos, "%s tiene un préstamo activo; modifica después", id.Name)
	}
	if op != "=" {
		c.use(vi, id.Pos)
	}
	val := c.expr(s.Value, vi.v.Type)
	c.assignable(val, vi.v.Type, s.Value.ExprPos())
	t := vi.v.Type
	if op != "=" && t != ir.Invalid {
		if !(ir.IsNumeric(t) || (t == ir.String && op == "+=")) {
			c.errf(s.Pos, "%s no aplica a %s", op, t)
		}
	}
	if op == "=" {
		val = c.consume(val, id.Name, s.Value.ExprPos())
	}
	if op == "=" {
		delete(c.st.moved, vi.v)
		delete(c.st.holes, vi.v)
		c.invalidate(vi.v)
		delete(c.st.holes, vi.v)
	}
	vi.v.Reassigned = true
	return &ir.Assign{Var: vi.v, Op: op, Value: val}
}

func (c *checker) ifStmt(s *syntax.IfStmt) ir.Stmt {
	out := &ir.If{Cond: c.cond(s.Cond)}
	before := c.st.copy()
	c.facts(s.Cond, true)
	out.Then = c.block(s.Then)
	afterThen := c.st
	c.st = before
	c.facts(s.Cond, false)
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
	lc.out = out
	c.invalidateLoop(s.Body)
	c.invalidateLoopExpr(s.Cond)
	entry := c.st.copy()
	c.push()
	switch s.Kind {
	case syntax.ForInfinite:
		out.Kind = ir.LoopInfinite
	case syntax.ForCond:
		out.Kind = ir.LoopWhile
		out.Cond = c.cond(s.Cond)
	case syntax.ForIn:
		c.loops = append(c.loops, lc)
		if rng, ok := unparen(s.Iter).(*syntax.RangeExpr); ok {
			out.Kind = ir.LoopRange
			if s.Key != "" {
				c.errf(s.Pos, "for i, v in es para colecciones; en un rango usa for %s in …", s.Value)
			}
			lo, hi := c.operands(rng.Lo, rng.Hi, ir.Invalid)
			t := lo.Type()
			if _, ok := lo.Type().(*ir.Optional); ok {
				c.emptyError(lo, rng.Lo.ExprPos())
				t = ir.Invalid
			}
			if _, ok := hi.Type().(*ir.Optional); ok {
				c.emptyError(hi, rng.Hi.ExprPos())
				t = ir.Invalid
			}
			if t != ir.Invalid && hi.Type() != ir.Invalid {
				if t != hi.Type() {
					c.errf(rng.Pos, "el rango mezcla %s y %s", t, hi.Type())
				} else if !ir.IsInt(t) {
					c.errf(rng.Pos, "un rango necesita enteros, no %s", t)
				}
			}
			out.Lo, out.Hi, out.Incl = lo, hi, rng.Incl
			out.Var = c.declare(s.Value, s.Pos, t, true)
		} else {
			out.Kind = ir.LoopArray
			if id, ok := unparen(s.Iter).(*syntax.Ident); ok && c.enums[id.Name] != nil {
				out.Iter = &ir.EnumValues{Enum: c.enums[id.Name]}
			} else {
				out.Iter = c.expr(s.Iter, ir.Invalid)
			}
			a, ok := out.Iter.Type().(*ir.Array)
			t := ir.Invalid
			if ok {
				t = a.Elem
			} else if out.Iter.Type() != ir.Invalid {
				c.errf(s.Iter.ExprPos(), "for … in necesita un array o rango, llegó %s", out.Iter.Type())
			}
			lc.borrowed, lc.borrowedPath = place(out.Iter)
			out.Var = c.declare(s.Value, s.Pos, t, true)
			out.Var.Borrowed = true
			if s.Key != "" {
				out.Key = c.declare(s.Key, s.Pos, ir.I32, true)
			}
		}
		c.loops = c.loops[:len(c.loops)-1]
	}
	if s.Kind == syntax.ForIn {
		entry = c.st.copy()
	}
	c.loops = append(c.loops, lc)
	if s.Kind == syntax.ForCond {
		c.facts(s.Cond, true)
	}
	out.Body = c.block(s.Body)
	c.loops = c.loops[:len(c.loops)-1]
	c.pop()

	// Vuelta siguiente: lo movido adentro de algo declarado afuera ya no está.
	back := merge(append(lc.conts, c.st)...)
	if !back.dead {
		for v, hs := range back.holes {
			if c.depth[v] >= lc.depth {
				continue
			}
			for path, m := range hs {
				if _, was := entry.holes[v][path]; !was {
					c.errf(m.pos, "%s.%s se mueve dentro del for: en la siguiente vuelta ya no tiene valor. Usa clone", v.Name, path)
				}
			}
		}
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
		if t := p.Arg.Type(); t != ir.Invalid && !ir.IsPrintable(t) {
			c.printError(call.Args[0].ExprPos(), t, "imprimir")
		}
	}
	return p
}

func (c *checker) multi(s *syntax.MultiStmt) ir.Stmt {
	val := c.expr(s.Value, ir.Invalid)
	if s.Group {
		return c.groupDestructure(s, val)
	}
	if val.Type().Kind() == ir.KGroup {
		c.errf(s.Pos, "desarma el grupo con { nombres } := …")
		return nil
	}
	tup, ok := val.Type().(*ir.Tuple)
	if !ok {
		if val.Type() != ir.Invalid {
			c.errf(s.Pos, "para desarmar necesitas un retorno múltiple")
		}
		return nil
	}
	if len(tup.Elems) != len(s.Names) {
		c.errf(s.Pos, "el retorno tiene %d valores, hay %d nombres", len(tup.Elems), len(s.Names))
		return nil
	}
	out := &ir.Destructure{Value: val, Declare: s.Define}
	seen := map[string]bool{}
	for i, n := range s.Names {
		if n.Text != "_" && seen[n.Text] {
			c.errf(n.Pos, "%s aparece dos veces; usa nombres distintos", n.Text)
		}
		seen[n.Text] = true
		if s.Define {
			out.Vars = append(out.Vars, c.declare(n.Text, n.Pos, tup.Elems[i], false))
			continue
		}
		if n.Text == "_" {
			out.Vars = append(out.Vars, &ir.Var{Name: "_", Type: tup.Elems[i]})
			continue
		}
		vi := c.lookup(n.Text)
		if vi == nil {
			c.errf(n.Pos, "%s no existe; para declararla usa :=", n.Text)
			out.Vars = append(out.Vars, &ir.Var{Name: n.Text, Type: ir.Invalid})
			continue
		}
		if vi.v.Param {
			c.errf(n.Pos, "%s es un parámetro (préstamo); no se reasigna", n.Text)
		} else if vi.fixed {
			c.errf(n.Pos, "%s es fija (!); no se reasigna", n.Text)
		} else if c.borrowed(vi.v) {
			c.errf(n.Pos, "%s tiene un préstamo activo; modifica después", n.Text)
		}
		c.checkLoans(vi.v, "", "&", n.Pos)
		c.assignable(&ir.Const{T: tup.Elems[i]}, vi.v.Type, n.Pos)
		delete(c.st.moved, vi.v)
		delete(c.st.holes, vi.v)
		c.invalidate(vi.v)
		vi.v.Reassigned = true
		out.Vars = append(out.Vars, vi.v)
	}
	verified := false
	if call, ok := val.(*ir.Call); ok {
		verified = call.Func.ValueOrError
	}
	if _, ok := val.(*ir.EnumLookup); ok {
		verified = true
	}
	if verified && len(out.Vars) == 2 && out.Vars[0].Name != "_" && out.Vars[1].Name != "_" {
		a, b := out.Vars[0], out.Vars[1]
		c.st.pairs[a] = b
		c.st.pairs[b] = a
	}
	return out
}

// Los hechos de antes del loop no valen en vueltas posteriores si hay escrituras.
func (c *checker) invalidateLoop(b *syntax.Block) {
	for _, s := range b.Stmts {
		switch s := s.(type) {
		case *syntax.SwitchExpr:
			c.invalidateLoopExpr(s)
		case *syntax.DeclStmt:
			c.invalidateLoopExpr(s.Value)
		case *syntax.ExprStmt:
			c.invalidateLoopExpr(s.X)
		case *syntax.ReturnStmt:
			c.invalidateLoopExpr(s.Value)
		case *syntax.AssignStmt:
			c.invalidateLoopExpr(s.Target)
			c.invalidateLoopExpr(s.Value)
			if id, ok := s.Target.(*syntax.Ident); ok {
				if v := c.lookup(id.Name); v != nil {
					c.invalidate(v.v)
				}
			}
		case *syntax.MultiStmt:
			c.invalidateLoopExpr(s.Value)
			if !s.Define {
				for _, n := range s.Names {
					if v := c.lookup(n.Text); v != nil {
						c.invalidate(v.v)
					}
				}
			}
		case *syntax.IfStmt:
			c.invalidateLoopExpr(s.Cond)
			c.invalidateLoop(s.Then)
			switch e := s.Else.(type) {
			case *syntax.Block:
				c.invalidateLoop(e)
			case *syntax.IfStmt:
				c.invalidateLoop(&syntax.Block{Stmts: []syntax.Stmt{e}})
			}
		case *syntax.ForStmt:
			c.invalidateLoopExpr(s.Cond)
			c.invalidateLoopExpr(s.Iter)
			c.invalidateLoop(s.Body)
		case *syntax.Block:
			c.invalidateLoop(s)
		}
	}
}

// Prestar el opcional completo de forma exclusiva también puede cambiar su presencia.
func (c *checker) invalidateLoopExpr(e syntax.Expr) {
	if e == nil {
		return
	}
	switch e := unparen(e).(type) {
	case *syntax.GroupLit:
		for _, f := range e.Fields {
			c.invalidateLoopExpr(f.Value)
		}
	case *syntax.BlockExpr:
		c.invalidateLoop(e.Body)
	case *syntax.SwitchExpr:
		c.invalidateLoopExpr(e.Subject)
		for _, b := range e.Branches {
			c.invalidateLoopExpr(b.Value)
			if b.Body != nil {
				c.invalidateLoop(b.Body)
			}
		}
	case *syntax.Call:
		var fn *ir.Func
		switch f := e.Fun.(type) {
		case *syntax.Ident:
			fn = c.funcs[f.Name]
		case *syntax.Selector:
			if f.Associated {
				if id, ok := f.X.(*syntax.Ident); ok {
					fn = c.method(c.ownerType(id.Name), f.Name, true)
				}
			} else if st := c.typeHint(f.X); st.Kind() == ir.KStruct || st.Kind() == ir.KEnum {
				fn = c.method(st, f.Name, false)
			}
		}
		for i, a := range e.Args {
			if fn != nil && i < len(c.slots[fn]) {
				s := c.slots[fn][i]
				if s.group == nil {
					c.invalidatePassed(a, s.vars[0])
				} else if lit, ok := unparen(a).(*syntax.GroupLit); ok {
					for _, f := range lit.Fields {
						for j, n := range s.group.Names {
							if n == f.Name {
								c.invalidatePassed(f.Value, s.vars[j])
							}
						}
					}
				} else if g, ok := c.groupBinding(a); ok {
					for j, n := range s.group.Names {
						for k, got := range g.T.Names {
							if n == got {
								c.invalidatePassedRef(g.Elems[k], s.vars[j])
							}
						}
					}
				}
			}
			c.invalidateLoopExpr(a)
		}

		c.invalidateLoopExpr(e.Fun)
	case *syntax.Binary:
		c.invalidateLoopExpr(e.X)
		c.invalidateLoopExpr(e.Y)
	case *syntax.Unary:
		c.invalidateLoopExpr(e.X)
	case *syntax.CloneExpr:
		c.invalidateLoopExpr(e.X)
	case *syntax.Selector:
		c.invalidateLoopExpr(e.X)
	case *syntax.Index:
		c.invalidateLoopExpr(e.X)
		c.invalidateLoopExpr(e.At)
	case *syntax.Ternary:
		c.invalidateLoopExpr(e.Cond)
		c.invalidateLoopExpr(e.A)
		c.invalidateLoopExpr(e.B)
	case *syntax.StringLit:
		for _, p := range e.Parts {
			c.invalidateLoopExpr(p.Expr)
		}
	case *syntax.ArrayLit:
		for _, x := range e.Elems {
			c.invalidateLoopExpr(x)
		}
	case *syntax.TupleExpr:
		for _, x := range e.Elems {
			c.invalidateLoopExpr(x)
		}
	case *syntax.StructLit:
		for _, f := range e.Fields {
			c.invalidateLoopExpr(f.Value)
		}
	case *syntax.RangeExpr:
		c.invalidateLoopExpr(e.Lo)
		c.invalidateLoopExpr(e.Hi)
	}
}

func (c *checker) invalidatePassed(a syntax.Expr, p *ir.Var) {
	if id, ok := unparen(a).(*syntax.Ident); ok {
		if vi := c.lookup(id.Name); vi != nil {
			c.invalidatePassedRef(&ir.VarRef{Var: vi.v}, p)
		}
	} else if sel, ok := unparen(a).(*syntax.Selector); ok {
		if g, ok := c.groupBinding(sel.X); ok {
			for i, n := range g.T.Names {
				if n == sel.Name {
					c.invalidatePassedRef(g.Elems[i], p)
				}
			}
		}
	}
}
func (c *checker) invalidatePassedRef(x ir.Expr, p *ir.Var) {
	if p.Mode == "&" && p.Type.Kind() == ir.KOptional && !ir.IsCopy(p.Type) {
		if ref, ok := x.(*ir.VarRef); ok && ref.Var.Type == p.Type {
			c.invalidate(ref.Var)
		}
	}
}
