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
	group *ir.GroupValue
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
	holes map[*ir.Var]map[string]movedAt
	dead  bool // después de return/break/continue: no se llega aquí
}

func (s *state) copy() *state {
	n := &state{moved: make(map[*ir.Var]movedAt, len(s.moved)), dead: s.dead, holes: map[*ir.Var]map[string]movedAt{}}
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
	for v, hs := range s.holes {
		n.holes[v] = map[string]movedAt{}
		for path, m := range hs {
			n.holes[v][path] = m
		}
	}
	return n
}

// merge une caminos: una variable movida en cualquiera queda movida.
func merge(ss ...*state) *state {
	out := &state{moved: map[*ir.Var]movedAt{}, holes: map[*ir.Var]map[string]movedAt{}, known: map[*ir.Var]bool{}, pairs: map[*ir.Var]*ir.Var{}, dead: true}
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
		for v, hs := range s.holes {
			if out.holes[v] == nil {
				out.holes[v] = map[string]movedAt{}
			}
			for path, m := range hs {
				out.holes[v][path] = m
			}
		}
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
	out          *ir.Loop
	label        string
	depth        int
	breaks       []*state
	conts        []*state
	borrowed     *ir.Var
	borrowedPath string
}

type loan struct {
	v          *ir.Var
	path, mode string
}

type checker struct {
	aliasActive   map[string]bool
	aliasTypes    map[string]ir.Type
	reserved      map[string]bool
	aliases       map[string]*syntax.TypeExpr
	slots         map[*ir.Func][]paramSlot
	blockReturn   *blockReturn
	serial        int
	defaultActive map[syntax.Expr]bool
	loans         []loan
	structs       map[string]*ir.Struct
	errs          []syntax.Error
	funcs         map[string]*ir.Func
	fpos          map[string]syntax.Pos
	scope         *scope
	fn            *ir.Func
	st            *state
	loops         []*loopCtx
	depth         map[*ir.Var]int
}

// Check revisa un archivo y devuelve la IR, o los errores.
func Check(f *syntax.File) (*ir.Program, []syntax.Error) {
	c := &checker{funcs: map[string]*ir.Func{}, fpos: map[string]syntax.Pos{}, depth: map[*ir.Var]int{}, structs: map[string]*ir.Struct{}}
	c.aliases = map[string]*syntax.TypeExpr{}
	c.aliasActive = map[string]bool{}
	c.aliasTypes = map[string]ir.Type{}
	c.reserved = map[string]bool{}
	c.reserveSyntax(f)
	c.slots = map[*ir.Func][]paramSlot{}
	c.defaultActive = map[syntax.Expr]bool{}
	for _, d := range f.Types {
		_, primitive := ir.Lookup(d.Name)
		if c.aliases[d.Name] != nil || prelude[d.Name] || primitive || d.Name == "this" {
			c.errf(d.Pos, "%s ya existe o está reservado", d.Name)
			continue
		}
		c.aliases[d.Name] = d.Type
	}

	prog := &ir.Program{}
	c.structDecls(f, prog)
	for _, d := range f.Types {
		if c.aliases[d.Name] == d.Type {
			t := c.resolveType(&syntax.TypeExpr{Pos: d.Pos, Name: d.Name})
			if t != ir.Invalid && t.Kind() != ir.KGroup {
				c.errf(d.Pos, "type necesita una forma de grupo: type %s = { campos }", d.Name)
			}
		}
	}
	decls := map[*ir.Func]*syntax.FuncDecl{}
	for _, d := range f.Funcs {
		key := d.Name
		var owner *ir.Struct
		if d.Receiver != "" {
			owner = c.structs[d.Receiver]
			if owner == nil {
				c.errf(d.Pos, "tipo desconocido %s", d.Receiver)
				continue
			}
			sep := "."
			if d.Associated {
				sep = ":"
			}
			key = d.Receiver + sep + d.Name
		} else if prelude[d.Name] || c.structs[d.Name] != nil || c.aliases[d.Name] != nil || d.Name == "this" {
			c.errf(d.Pos, "%s ya está reservado; usa otro nombre", d.Name)
			continue
		}
		if owner != nil {
			alternate := d.Receiver + "." + d.Name
			if !d.Associated {
				alternate = d.Receiver + ":" + d.Name
			}
			if prev, ok := c.fpos[alternate]; ok {
				c.errf(d.Pos, "%s ya existe en %s (línea %d)", d.Name, d.Receiver, prev.Line)
				continue
			}
		}
		if p, ok := c.fpos[key]; ok {
			c.errf(d.Pos, "%s() ya existe (línea %d)", key, p.Line)
			continue
		}
		fn := &ir.Func{Name: d.Name, Ret: ir.Void, Owner: owner, Associated: d.Associated}
		if d.Ret != nil {
			fn.Ret = c.resolveType(d.Ret)
		}
		if owner != nil && !d.Associated {
			fn.Receiver = &ir.Var{Name: "this", Type: owner, Param: true, Mode: d.ReceiverMark}
		}
		c.signature(fn, d)

		c.funcs[key], c.fpos[key], decls[fn] = fn, d.Pos, d
		prog.Funcs = append(prog.Funcs, fn)
	}
	if main, ok := c.funcs["main"]; !ok {
		c.errf(syntax.Pos{Line: 1, Col: 1}, "falta main(): el programa arranca ahí")
	} else if d := decls[main]; len(d.Params) > 0 || d.Ret != nil {
		c.errf(d.Pos, "main() no recibe parámetros ni devuelve nada")
	}
	for _, d := range f.Types {
		if te := c.groupSyntax(d.Type); te != nil {
			g, ok := c.resolveType(d.Type).(*ir.Group)
			if ok {
				for i, f := range te.Fields {
					if f.Default != nil {
						x := c.defaultExpr(f.Default, g.Types[i])
						c.assignable(x, g.Types[i], f.Default.ExprPos())
					}
				}
			}
		}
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
	c.st = &state{moved: map[*ir.Var]movedAt{}, known: map[*ir.Var]bool{}, pairs: map[*ir.Var]*ir.Var{}, holes: map[*ir.Var]map[string]movedAt{}}
	c.loops = nil
	c.loans = nil
	if fn.Receiver != nil {
		c.scope.vars["this"] = &varInfo{v: fn.Receiver, pos: d.Pos, fixed: fn.Receiver.Mode == ""}
		c.depth[fn.Receiver] = 0
	}
	c.blockReturn = nil
	c.bindParams(fn, d)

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
	case c.aliases[name] != nil:
		c.errf(pos, "%s ya existe: es una forma de grupo", name)
	case c.structs[name] != nil:
		c.errf(pos, "%s ya existe: es un struct", name)
	case name == "this":
		c.errf(pos, "this está reservado para el receptor de un método")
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
	c.useRoot(vi, p)
	c.usePath(vi.v, "", p)
}

func (c *checker) useRoot(vi *varInfo, p syntax.Pos) {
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
func (c *checker) consume(x ir.Expr, to string, p syntax.Pos) ir.Expr {
	switch x := x.(type) {
	case *ir.Some:
		x.X = c.consume(x.X, to, p)
		return x
	case *ir.GroupValue:
		if x.Prepared {
			return x
		}
		x.Prepared = true
		for i, elem := range x.Elems {
			x.Elems[i] = c.consume(elem, to, p)
		}
		return x
	case *ir.TupleValue:
		for i, elem := range x.Elems {
			x.Elems[i] = c.consume(elem, to, p)
		}
		return x
	}
	if x.Type() == ir.Invalid || ir.IsCopy(x.Type()) {
		return x
	}
	v, path := place(x)
	if v == nil {
		return x
	}
	if v.Borrowed || v.Param && v.Mode != "*" || fixedPath(x) || indexed(x) || optionalField(x) {
		_, directIndex := x.(*ir.Index)
		if _, unwrapped := x.(*ir.Unwrap); !unwrapped && ((x.Type() == ir.String || x.Type().Kind() == ir.KArray) && path == "" || x.Type().Kind() == ir.KArray && directIndex) {
			return x
		}
		c.checkLoans(v, path, "", p)
		return &ir.Clone{X: x}
	}
	if c.borrowedPath(v, path) {
		c.errf(p, "%s tiene un préstamo activo; usa clone %s", v.Name, v.Name)
		return x
	}
	c.useRoot(&varInfo{v: v}, p)
	c.usePath(v, path, p)
	c.checkLoans(v, path, "*", p)
	if path == "" {
		c.st.moved[v] = movedAt{pos: p, to: to}
		c.invalidate(v)
	} else {
		if c.st.holes == nil {
			c.st.holes = map[*ir.Var]map[string]movedAt{}
		}
		if c.st.holes[v] == nil {
			c.st.holes[v] = map[string]movedAt{}
		}
		c.st.holes[v][path] = movedAt{pos: p, to: to}
	}
	return x
}

func (c *checker) borrowed(v *ir.Var) bool { return c.borrowedPath(v, "") }

func (c *checker) borrowedPath(v *ir.Var, path string) bool {
	for _, loop := range c.loops {
		if loop.borrowed == v && overlap(loop.borrowedPath, path) {
			return true
		}
	}
	return false
}

func root(x ir.Expr) *ir.Var { v, _ := place(x); return v }

func indexed(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.Index:
		return true
	case *ir.FieldRef:
		return indexed(x.X)
	case *ir.Unwrap:
		return indexed(x.X)
	}
	return false
}

func (c *checker) usePlace(x ir.Expr, p syntax.Pos) {
	if v := root(x); v != nil {
		c.useRoot(&varInfo{v: v}, p)
	}
}

func (c *checker) hold(x ir.Expr) func() {
	n := len(c.loans)
	c.borrowExpr(x)
	return func() { c.loans = c.loans[:n] }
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

// Los campos de un payload opcional se leen como vistas; mover exige extraer el payload completo.
func optionalField(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.FieldRef:
		if _, ok := x.X.(*ir.Unwrap); ok {
			return true
		}
		return optionalField(x.X)
	case *ir.Index:
		return optionalField(x.X)
	}
	return false
}
