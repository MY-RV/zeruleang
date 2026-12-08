package check

import (
	"sort"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) structDecls(f *syntax.File, p *ir.Program) {
	decls := map[*ir.Struct]*syntax.StructDecl{}
	for _, d := range f.Structs {
		_, primitive := ir.Lookup(d.Name)
		if primitive || prelude[d.Name] || d.Name == "this" || c.structs[d.Name] != nil || c.aliases[d.Name] != nil {
			c.errf(d.Pos, "%s ya existe o está reservado; usa otro nombre", d.Name)
			continue
		}
		s := &ir.Struct{Name: d.Name}
		c.structs[d.Name] = s
		p.Structs = append(p.Structs, s)
		decls[s] = d
	}
	for _, s := range p.Structs {
		for _, d := range decls[s].Fields {
			if s.FieldByName(d.Name) != nil {
				c.errf(d.Pos, "campo %s repetido en %s", d.Name, s.Name)
				continue
			}
			t := c.resolveType(d.Type)
			if t.Kind() == ir.KGroup {
				c.errf(d.Pos, "un grupo no se guarda en campos; usa un struct")
				t = ir.Invalid
			}
			if d.Optional {
				t = ir.OptionalOf(t)
			}
			s.Fields = append(s.Fields, &ir.Field{Name: d.Name, Type: t, Fixed: d.Fixed, Optional: d.Optional})
		}
		s.Small = true
		for _, f := range s.Fields {
			if !smallField(f.Type) {
				s.Small = false
			}
		}
	}
	// Los campos poseen sus valores: un ciclo no tiene tamaño finito.
	visiting, done := map[*ir.Struct]bool{}, map[*ir.Struct]bool{}
	var visit func(*ir.Struct)
	visit = func(s *ir.Struct) {
		if done[s] {
			return
		}
		visiting[s] = true
		for _, f := range s.Fields {
			if child, ok := layoutType(f.Type).(*ir.Struct); ok {
				if visiting[child] {
					c.errf(decls[s].Pos, "%s contiene un ciclo de campos por valor; usa otro tipo", s.Name)
				} else {
					visit(child)
				}
			}
		}
		visiting[s], done[s] = false, true
	}
	for _, s := range p.Structs {
		visit(s)
	}
}

func (c *checker) structLit(e *syntax.StructLit) ir.Expr {
	s := c.structs[e.Name]
	if s == nil {
		c.errf(e.Pos, "tipo desconocido %s", e.Name)
		return bad
	}
	out := &ir.StructLit{Struct: s}
	seen := map[string]bool{}
	for _, f := range e.Fields {
		field := s.FieldByName(f.Name)
		if field == nil {
			c.errf(f.Pos, "%s no tiene el campo %s", s.Name, f.Name)
			c.expr(f.Value, ir.Invalid)
			continue
		}
		if seen[f.Name] {
			c.errf(f.Pos, "campo %s repetido; escríbelo una sola vez", f.Name)
		}
		seen[f.Name] = true
		x := c.expr(f.Value, field.Type)
		c.assignable(x, field.Type, f.Value.ExprPos())
		x = c.consume(x, "el campo "+f.Name, f.Value.ExprPos())
		out.Fields = append(out.Fields, ir.FieldValue{Field: field, Value: x})
	}
	for _, f := range s.Fields {
		if !seen[f.Name] {
			if f.Optional {
				out.Fields = append(out.Fields, ir.FieldValue{Field: f, Value: &ir.Nil{T: f.Type}})
				continue
			}
			c.errf(e.Pos, "falta el campo %s en %s", f.Name, s.Name)
		}
	}
	return out
}

// place identifica una variable y una ruta de campos, sin crear préstamos duraderos.
func place(x ir.Expr) (*ir.Var, string) {
	switch x := x.(type) {
	case *ir.VarRef:
		return x.Var, ""
	case *ir.Unwrap:
		return place(x.X)
	case *ir.Index:
		v, p := place(x.X)
		if p != "" {
			p += "."
		}
		return v, p + "[]"
	case *ir.FieldRef:
		v, p := place(x.X)
		if p != "" {
			p += "."
		}
		return v, p + x.Field.Name
	}
	return nil, ""
}

func fixedPath(x ir.Expr) bool {
	if u, ok := x.(*ir.Unwrap); ok {
		return fixedPath(u.X)
	}
	if i, ok := x.(*ir.Index); ok {
		return fixedPath(i.X)
	}
	if f, ok := x.(*ir.FieldRef); ok {
		return f.Field.Fixed || fixedPath(f.X)
	}
	return false
}

func overlap(a, b string) bool {
	// No se separan préstamos de elementos de un array por sus índices ni campos.
	if i := strings.Index(a, "[]"); i >= 0 && strings.HasPrefix(b, a[:i]+"[]") {
		return true
	}
	return a == b || a == "" || b == "" || strings.HasPrefix(a, b+".") || strings.HasPrefix(b, a+".")
}

func (c *checker) usePath(v *ir.Var, path string, p syntax.Pos) {
	var paths []string
	for h := range c.st.holes[v] {
		if overlap(h, path) {
			paths = append(paths, h)
		}
	}
	sort.Strings(paths)
	if len(paths) > 0 && !c.st.dead {
		h := paths[0]
		m := c.st.holes[v][h]
		c.errf(p, "%s no está completo: falta %s, movido en la línea %d; reasigna el campo o usa clone", v.Name, h, m.pos.Line)
	}
}

// placeExpr lee los antecesores sin exigir que sus otros campos estén completos.
func (c *checker) placeExpr(e syntax.Expr) ir.Expr {
	switch e := unparen(e).(type) {
	case *syntax.Ident:
		vi := c.lookup(e.Name)
		if vi == nil {
			return c.ident(e)
		}
		c.useRoot(vi, e.Pos)
		ref := &ir.VarRef{Var: vi.v}
		if c.st.known[vi.v] && !vi.v.Param {
			if _, ok := vi.v.Type.(*ir.Optional); ok {
				return &ir.Unwrap{X: ref}
			}
		}
		return ref
	case *syntax.Selector:
		return c.field(e, false)
	default:
		return c.expr(e, ir.Invalid)
	}
}

func (c *checker) field(e *syntax.Selector, read bool) ir.Expr {
	if e.Associated {
		c.errf(e.Pos, "%s es una función asociada; llámala con (…)", e.Name)
		return bad
	}
	if g, ok := c.groupBinding(e.X); ok {
		return c.groupField(g, e.Name, e.Pos, read)
	}
	x := c.placeExpr(e.X)
	s, ok := x.Type().(*ir.Struct)
	if !ok {
		if x.Type().Kind() == ir.KOptional {
			c.emptyError(x, e.Pos)
		} else if x.Type() != ir.Invalid {
			c.errf(e.Pos, "%s no tiene campos", x.Type())
		}
		return bad
	}
	f := s.FieldByName(e.Name)
	if f == nil {
		c.errf(e.Pos, "%s no tiene el campo %s", s.Name, e.Name)
		return bad
	}
	out := &ir.FieldRef{X: x, Field: f}
	if v, path := place(out); v != nil && read {
		c.usePath(v, path, e.Pos)
		c.checkLoans(v, path, "", e.Pos)
	}
	return out
}

func (c *checker) mutable(x ir.Expr, p syntax.Pos) bool {
	v, path := place(x)
	if v == nil {
		c.errf(p, "el préstamo exclusivo necesita una variable mutable")
		return false
	}
	vi := c.lookup(v.Name)
	if vi == nil {
		return false
	}
	if v.Borrowed || v.Param && v.Mode == "" {
		c.errf(p, "%s es un préstamo de lectura; usa &%s en la firma", v.Name, v.Type)
		return false
	}
	if vi.fixed && !v.Param {
		c.errf(p, "%s es fija (!); sus campos no se modifican", v.Name)
		return false
	}
	if fixedPath(x) {
		c.errf(p, "el campo es fijo (!); no se modifica")
		return false
	}
	if c.borrowedPath(v, path) {
		c.errf(p, "%s tiene un préstamo activo; modifica después", v.Name)
		return false
	}
	c.checkLoans(v, path, "&", p)
	v.Reassigned = true
	return true
}

func (c *checker) fieldAssign(s *syntax.AssignStmt, e *syntax.Selector) ir.Stmt {
	loanCount := len(c.loans)
	defer func() { c.loans = c.loans[:loanCount] }()
	var val ir.Expr
	// Un índice puede ejecutar código; = evalúa primero el valor completo.
	if s.Op == syntax.ASSIGN && syntaxIndexed(e) {
		val = c.expr(s.Value, c.typeHint(e))
		val = c.consume(val, "el campo "+e.Name, s.Value.ExprPos())
	}
	x := c.field(e, false)
	if ref, ok := x.(*ir.VarRef); ok {
		return c.assign(&syntax.AssignStmt{Pos: s.Pos, Target: &syntax.Ident{Pos: e.Pos, Name: ref.Var.Name}, Op: s.Op, Value: s.Value})
	}
	f, ok := x.(*ir.FieldRef)
	if !ok {
		if val == nil {
			c.expr(s.Value, ir.Invalid)
		}
		return nil
	}
	c.mutable(f, s.Target.ExprPos())
	v, path := place(f)
	// Asignar un hueco sí es válido; escribir dentro de un antecesor movido no.
	if v != nil {
		for h := range c.st.holes[v] {
			if h != path && strings.HasPrefix(path, h+".") {
				c.usePath(v, path, e.Pos)
				break
			}
		}
		if s.Op != syntax.ASSIGN {
			c.usePath(v, path, e.Pos)
		}
	}
	op := assignOps[s.Op]
	if f.Type() == ir.String && op != "=" && v != nil {
		c.loans = append(c.loans, loan{v, path, "&"})
	}
	if val == nil {
		val = c.expr(s.Value, f.Type())
	}
	c.assignable(val, f.Type(), s.Value.ExprPos())
	if v != nil {
		if vi := c.lookup(v.Name); vi != nil {
			c.useRoot(vi, e.Pos)
		}
	}
	if op != "=" && f.Type() != ir.Invalid && !(ir.IsNumeric(f.Type()) || f.Type() == ir.String && op == "+=") {
		c.errf(s.Pos, "%s no aplica a %s", op, f.Type())
	}
	if op == "=" && !syntaxIndexed(e) {
		val = c.consume(val, "el campo "+path, s.Value.ExprPos())
	}
	if v != nil && op == "=" {
		for h := range c.st.holes[v] {
			if h == path || strings.HasPrefix(h, path+".") {
				delete(c.st.holes[v], h)
			}
		}
	}
	return &ir.FieldAssign{Target: f, Op: op, Value: val}
}

func (c *checker) checkLoans(v *ir.Var, path, mode string, p syntax.Pos) {
	if v == nil {
		return
	}
	for _, l := range c.loans {
		if l.v == v && overlap(l.path, path) && (mode != "" || l.mode != "") {
			c.errf(p, "%s se usa con préstamos incompatibles en la misma expresión (préstamo activo); usa otra variable o clone", v.Name)
			return
		}
	}
}

func (c *checker) borrowExpr(x ir.Expr) {
	if v, path := place(x); v != nil {
		c.loans = append(c.loans, loan{v, path, ""})
	}
}

func syntaxIndexed(e syntax.Expr) bool {
	switch e := unparen(e).(type) {
	case *syntax.Index:
		return true
	case *syntax.Selector:
		return syntaxIndexed(e.X)
	}
	return false
}

func smallField(t ir.Type) bool {
	if o, ok := t.(*ir.Optional); ok {
		return smallField(o.Elem)
	}
	return ir.IsPrimitive(t) && t != ir.String
}
func layoutType(t ir.Type) ir.Type {
	if o, ok := t.(*ir.Optional); ok {
		return layoutType(o.Elem)
	}
	return t
}
