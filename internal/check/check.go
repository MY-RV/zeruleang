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
