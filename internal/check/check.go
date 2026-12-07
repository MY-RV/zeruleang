// Package check revisa el AST (tipos, nombres, movimientos) y lo baja a la IR.
package check

import (
	"fmt"
	"sort"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// Nombres del preludio: no se pueden declarar.
var prelude = map[string]bool{"stdo": true, "stde": true, "stdi": true, "ref": true, "zr": true, "error": true}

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
	known map[*ir.Var]bool    // presencia comprobada de una local opcional
	pairs map[*ir.Var]*ir.Var // pareja o valor o error, mientras ninguno cambie
	dead  bool                // después de return/break/continue: no se llega aquí
}

func (s *state) copy() *state {
	n := &state{moved: make(map[*ir.Var]movedAt, len(s.moved)), dead: s.dead}
	for k, v := range s.moved {
		n.moved[k] = v
	}
	n.known = map[*ir.Var]bool{}
	n.pairs = map[*ir.Var]*ir.Var{}
	for k, v := range s.known {
		n.known[k] = v
	}
	for k, v := range s.pairs {
		n.pairs[k] = v
	}
	return n
}

// merge une caminos: una variable movida en cualquiera queda movida.
func merge(ss ...*state) *state {
	out := &state{moved: map[*ir.Var]movedAt{}, known: map[*ir.Var]bool{}, pairs: map[*ir.Var]*ir.Var{}, dead: true}
	for _, s := range ss {
		if s.dead {
			continue
		}
		if out.dead {
			for k, v := range s.known {
				out.known[k] = v
			}
			for k, v := range s.pairs {
				out.pairs[k] = v
			}
		} else {
			for k, v := range out.known {
				if x, ok := s.known[k]; !ok || x != v {
					delete(out.known, k)
				}
			}
			for k, v := range out.pairs {
				if s.pairs[k] != v {
					delete(out.pairs, k)
				}
			}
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

func (c *checker) invalidate(v *ir.Var) {
	delete(c.st.known, v)
	if mate := c.st.pairs[v]; mate != nil {
		delete(c.st.pairs, mate)
		delete(c.st.pairs, v)
	}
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
		for _, p := range d.Params {
			fn.Params = append(fn.Params, &ir.Var{Name: p.Name, Type: c.resolveType(p.Type), Param: true})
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
	headerErrs := append([]syntax.Error(nil), c.errs...)
	// Calcular la propiedad antes de la pasada final también admite llamadas adelantadas.
	for pass := 0; pass <= len(prog.Funcs); pass++ {
		c.errs = append([]syntax.Error(nil), headerErrs...)
		changed := false
		for _, fn := range prog.Funcs {
			c.funcBody(fn, decls[fn])
			if !fn.ValueOrError && valueOrError(fn) {
				fn.ValueOrError = true
				changed = true
			}
		}
		if !changed {
			break
		}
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

func (c *checker) funcBody(fn *ir.Func, d *syntax.FuncDecl) {
	c.fn = fn
	c.scope = &scope{vars: map[string]*varInfo{}}
	c.st = &state{moved: map[*ir.Var]movedAt{}, known: map[*ir.Var]bool{}, pairs: map[*ir.Var]*ir.Var{}}
	c.loops = nil
	for i, p := range d.Params {
		v := c.declare(p.Name, p.Pos, fn.Params[i].Type, true)
		v.Param = true
		fn.Params[i] = v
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
	switch x := x.(type) {
	case *ir.Some:
		c.consume(x.X, to, p)
	case *ir.TupleValue:
		for _, e := range x.Elems {
			c.consume(e, to, p)
		}
	case *ir.Unwrap:
		c.consume(x.X, to, p)
	case *ir.VarRef:
		if x.Var.Param || ir.IsCopy(x.Var.Type) {
			return
		}
		c.st.moved[x.Var] = movedAt{pos: p, to: to}
		c.invalidate(x.Var)
	}
}

func valueOrError(f *ir.Func) bool {
	t, ok := f.Ret.(*ir.Tuple)
	if !ok || len(t.Elems) != 2 {
		return false
	}
	if _, ok := t.Elems[0].(*ir.Optional); !ok || t.Elems[1] != ir.OptionalOf(ir.Error) {
		return false
	}
	count, valid := 0, true
	var walk func(ir.Stmt)
	walk = func(s ir.Stmt) {
		switch s := s.(type) {
		case *ir.Return:
			count++
			tup, ok := s.Value.(*ir.TupleValue)
			if !ok || len(tup.Elems) != 2 {
				valid = false
				return
			}
			_, n0 := tup.Elems[0].(*ir.Nil)
			_, n1 := tup.Elems[1].(*ir.Nil)
			_, v0 := tup.Elems[0].(*ir.Some)
			_, v1 := tup.Elems[1].(*ir.Some)
			if !(n0 && v1 || v0 && n1) {
				valid = false
			}
		case *ir.Block:
			for _, st := range s.Stmts {
				walk(st)
			}
		case *ir.If:
			walk(s.Then)
			if s.Else != nil {
				walk(s.Else)
			}
		case *ir.Loop:
			walk(s.Body)
		}
	}
	walk(f.Body)
	return valid && count > 0
}
