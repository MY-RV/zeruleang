package check

import (
	"sort"
	"strconv"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) structLit(e *syntax.StructLit, want ir.Type) ir.Expr {
	s := c.structs[e.Name]
	if s == nil {
		c.errf(e.Pos, "tipo desconocido %s", e.Name)
		return bad
	}
	if len(s.TypeParams) > 0 {
		sub := map[*ir.TypeParam]ir.Type{}
		args := []ir.Type{}
		if len(e.TypeArgs) > 0 {
			for _, a := range e.TypeArgs {
				args = append(args, c.resolveType(a))
			}
		} else if hint, ok := want.(*ir.Struct); ok && hint.Base == s {
			args = hint.Args
		} else {
			for _, f := range e.Fields {
				if field := s.FieldByName(f.Name); field != nil {
					c.inferStructField(field.Type, f.Value, sub)
				}
			}
			c.inferConstraints(s.TypeParams, sub)
			for _, tp := range s.TypeParams {
				t := sub[tp]
				if t == nil {
					c.errf(e.Pos, "no se puede inferir %s; escribe %s<T> { … }", tp.Name, s.Name)
					t = ir.Invalid
				}
				args = append(args, t)
			}
		}
		if len(args) != len(s.TypeParams) {
			c.errf(e.Pos, "%s pide %d tipos", s.Name, len(s.TypeParams))
			return bad
		}
		c.checkConstraints(s.TypeParams, args, e.Pos)
		s = ir.Instantiate(s, args)
	} else if len(e.TypeArgs) > 0 {
		c.errf(e.Pos, "%s no es genérico", s.Name)
	}
	return c.structFieldsLit(s, e.Pos, e.Fields)
}

func (c *checker) structFieldsLit(s *ir.Struct, pos syntax.Pos, fields []syntax.FieldValue) ir.Expr {
	if s.RustPath != "" {
		c.errf(pos, "%s es opaco: usa una función de la biblioteca para construirlo", s.Name)
		return bad
	}
	for _, field := range s.Fields {
		c.memberVisible(field.Vis, s, pos, "campo "+field.Name)
		if s.Module != c.module {
			c.typeVisible(field.Type, pos)
		}
	}
	out := &ir.StructLit{Struct: s}
	seen := map[string]bool{}
	for _, f := range fields {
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
			c.errf(pos, "falta el campo %s en %s", f.Name, s.Name)
		}
	}
	return out
}

// place identifica una variable y una ruta de campos, sin crear préstamos duraderos.
func place(x ir.Expr) (*ir.Var, string) {
	switch x := x.(type) {
	case *ir.Call:
		if x.Func.ReturnBorrow != nil && x.Func.ReturnBorrow.Mutable {
			return place(x.Receiver)
		}
	case *ir.InterfaceValue:
		return place(x.X)
	case *ir.SharedAccess:
		v, p := place(x.Key)
		for _, f := range x.Fields {
			if p != "" {
				p += "."
			}
			p += f.Name
		}
		return v, p
	case *ir.VarRef:
		return x.Var, ""
	case *ir.Unwrap:
		return place(x.X)
	case *ir.Index:
		v, p := place(x.X)
		if exclusiveResult(x.X) != nil {
			return v, p
		}
		if p != "" {
			p += "."
		}
		return v, p + "[]"
	case *ir.FieldRef:
		v, p := place(x.X)
		if exclusiveResult(x.X) != nil {
			return v, p
		}
		if p != "" {
			p += "."
		}
		return v, p + x.Field.Name
	}
	return nil, ""
}

func fixedField(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.FieldRef:
		return x.Field.Fixed
	case *ir.SharedAccess:
		return len(x.Fields) > 0 && x.Fields[len(x.Fields)-1].Fixed
	case *ir.Unwrap:
		return fixedField(x.X)
	}
	return false
}

func (c *checker) fieldReassignment(x ir.Expr, p syntax.Pos) bool {
	if fixedField(x) {
		c.errf(p, "el campo es fijo (!); no se reasigna")
		return false
	}
	return c.mutable(x, p)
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
		if m.copy != nil {
			c.cloneTransfer(m, v.Name+"."+h, p)
			delete(c.st.holes[v], h)
			c.usePath(v, path, p)
			return
		}
		c.errf(p, "%s no está completo: falta %s, movido en la línea %d; reasigna el campo o usa clone", v.Name, h, m.pos.Line)
	}
}

// placeExpr lee los antecesores sin exigir que sus otros campos estén completos.
func (c *checker) placeExpr(e syntax.Expr) ir.Expr {
	switch e := unparen(e).(type) {
	case *syntax.Ident:
		if c.constants[e.Name] != nil {
			return c.expr(e, ir.Invalid)
		}
		vi := c.lookup(e.Name)
		if vi == nil {
			return c.ident(e)
		}
		c.useRoot(vi, e.Pos)
		return c.refineLocal(vi.v)
	case *syntax.Selector:
		if e.Optional {
			return c.optionalField(e)
		}
		return c.refinedField(c.field(e, false))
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
	if _, ok := x.Type().(*ir.Ref); ok {
		x = c.sharedAccess(x, e.Pos)
	}
	if x.Type().Kind() == ir.KTuple || x.Type().Kind() == ir.KGroup {
		f := c.aggregateField(x.Type(), e.Name, e.Pos)
		if f == nil {
			return bad
		}
		out := &ir.FieldRef{X: x, Field: f}
		if v, path := place(out); v != nil && read {
			c.capturePlace(out, "")
			c.usePath(v, path, e.Pos)
			c.checkLoans(v, path, "", e.Pos)
		}
		return out
	}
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
	c.memberVisible(f.Vis, s, e.Pos, "campo "+f.Name)
	if s.Module != c.module {
		c.typeVisible(f.Type, e.Pos)
	}
	if access, ok := x.(*ir.SharedAccess); ok {
		out := *access
		out.Fields = append(append([]*ir.Field{}, access.Fields...), f)
		out.T = f.Type
		c.capturePlace(&out, "")
		if v, path := place(&out); read && v != nil {
			c.usePath(v, path, e.Pos)
			c.checkLoans(v, path, "", e.Pos)
		}
		return &out
	}
	out := &ir.FieldRef{X: x, Field: f}
	if v, path := place(out); v != nil && read {
		c.capturePlace(out, "")
		c.usePath(v, path, e.Pos)
		c.checkLoans(v, path, "", e.Pos)
	}
	if read {
		return c.refinedField(out)
	}
	return out
}

func (c *checker) refinedField(x ir.Expr) ir.Expr {
	if f, ok := x.(*ir.FieldRef); ok && f.Type().Kind() == ir.KOptional {
		if v, path := place(f); v != nil && c.st.fields[fieldPlace{v, path}] {
			return &ir.Unwrap{X: f}
		}
	}
	return x
}

func (c *checker) aggregateField(t ir.Type, name string, p syntax.Pos) *ir.Field {
	switch t := t.(type) {
	case *ir.Tuple:
		i, err := strconv.Atoi(name)
		if err == nil && i >= 0 && i < len(t.Elems) {
			return &ir.Field{Name: name, Type: t.Elems[i]}
		}
		c.errf(p, "la tupla %s no tiene la posición %s", t, name)
	case *ir.Group:
		for i, n := range t.Names {
			if name == n {
				return &ir.Field{Name: strconv.Itoa(i), Type: t.Types[i]}
			}
		}
		c.errf(p, "el space no tiene el campo %s", name)
	}
	return nil
}

func (c *checker) mutable(x ir.Expr, p syntax.Pos) bool {
	if !c.arrayCapability(x, p) {
		return false
	}

	if access := sharedAccessOf(x); access != nil {
		v, path := place(x)
		c.checkLoans(v, path, "&", p)
		c.capturePlace(x, "&")
		if ir.IsCopy(x.Type()) && fixedField(x) {
			c.errf(p, "el campo es fijo (!); no se reasigna")
			return false
		}
		if !access.Key.Type().(*ir.Ref).Auto && !c.hasLock(access) {
			c.errf(p, "%s se escribe sin candado; usa lock(%s) { … } o ref(x, { autolock: true })", sharedName(x), sharedName(x))
			return false
		}
		return true
	}
	if _, ok := x.(*ir.Arrow); ok {
		return true
	}
	v, path := place(x)
	if v != nil {
		c.invalidateFields(v)
	}
	if v == nil {
		c.errf(p, "el préstamo exclusivo necesita una variable mutable")
		return false
	}
	vi := c.lookup(v.Name)
	if vi == nil {
		return false
	}
	if v.IsView && !v.MutableView {
		c.errf(p, "%s es una vista de lectura; usa clone para modificarla", v.Name)
		return false
	}
	if v.Borrowed || v.Param && v.Mode == "" {
		c.errf(p, "%s es un préstamo de lectura; usa &%s en la firma", v.Name, v.Type)
		return false
	}
	if ir.IsCopy(x.Type()) {
		if path == "" && vi.fixed && !v.Param {
			c.errf(p, "%s es fija (!); no se reasigna", v.Name)
			return false
		}
		if fixedField(x) {
			c.errf(p, "el campo es fijo (!); no se reasigna")
			return false
		}
	}
	if c.borrowedPath(v, path) {
		c.errf(p, "%s tiene un préstamo activo; modifica después", v.Name)
		return false
	}
	c.checkLoans(v, path, "&", p)
	c.capturePlace(x, "&")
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
	if access, ok := x.(*ir.SharedAccess); ok {
		return c.sharedAssign(s, access)
	}
	f, ok := x.(*ir.FieldRef)
	if !ok {
		if val == nil {
			c.expr(s.Value, ir.Invalid)
		}
		return nil
	}
	v, path := place(f)
	if s.Op != syntax.ASSIGN {
		c.fieldReassignment(f, s.Target.ExprPos())
	}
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
		c.loans = append(c.loans, loan{v: v, path: path, mode: "&"})
	}
	if op != "=" && c.method(f.Type(), operatorProtocol[op[:len(op)-1]], false) != nil {
		defer c.hold(f)()
	}
	if val == nil {
		val = c.expr(s.Value, c.compoundWant(f.Type(), op))
	}
	c.assignable(val, c.compoundWant(f.Type(), op), s.Value.ExprPos())
	val = c.compoundValue(f.Type(), op, val, s.Value.ExprPos())
	if v != nil {
		if vi := c.lookup(v.Name); vi != nil {
			c.useRoot(vi, e.Pos)
		}
	}
	if op != "=" && f.Type() != ir.Invalid && c.method(f.Type(), operatorProtocol[op[:len(op)-1]], false) == nil && !(ir.IsNumeric(f.Type()) || f.Type() == ir.String && op == "+=") {
		c.errf(s.Pos, "%s no aplica a %s", op, f.Type())
	}
	if op == "=" && !syntaxIndexed(e) {
		val = c.consume(val, "el campo "+path, s.Value.ExprPos())
	}
	if op == "=" {
		c.recordPlaceCleanup(f.Type(), s.Pos, fieldPlace{v, path}, false)
		c.releaseReturnedViews(v, path)
		c.fieldReassignment(f, s.Target.ExprPos())
		c.bindTaskReceipts(f, val)
	}
	if v != nil && op == "=" {
		for h, move := range c.st.holes[v] {
			if h == path || strings.HasPrefix(h, path+".") {
				c.checkCleanupReplacement(move, path)
				delete(c.st.holes[v], h)
			}
		}
	}
	return &ir.FieldAssign{Target: f, Op: op, Value: val, Protocol: c.compoundProtocol(f.Type(), op, val, s.Pos)}
}

func (c *checker) checkLoans(v *ir.Var, path, mode string, p syntax.Pos) {
	if v == nil {
		return
	}
	checkCursor := func(loans []loan) bool {
		for _, l := range loans {
			if l.v == v && overlap(l.path, path) && (mode != "" || l.mode != "") {
				c.errf(p, "%s tiene un préstamo activo de un iterador; termina el recorrido antes de modificar o mover", v.Name)
				return true
			}
		}
		return false
	}
	for _, loans := range c.st.cursorLoans {
		if checkCursor(loans) {
			return
		}
	}
	for _, loop := range c.loops {
		if checkCursor(loop.cursorLoans) {
			return
		}
	}
	for view, loans := range c.st.viewLoans {
		if !c.viewLive(view) {
			continue
		}
		for _, l := range loans {
			if l.v == v && overlap(l.path, path) && (mode != "" || l.mode != "") {
				if view.MutableView {
					c.errf(p, "%s tiene un préstamo exclusivo activo; termina de usar %s primero", v.Name, view.Name)
					return
				}
				c.errf(p, "%s tiene una vista prestada activa; usa clone o termina su scope antes de modificar o mover", v.Name)
				return
			}
		}
	}
	for _, loans := range c.st.arrowLoans {
		for _, l := range loans {
			if l.v == v && overlap(l.path, path) && (mode != "" || l.mode != "") {
				c.errf(p, "%s tiene un préstamo activo de una arrow; usa clone o termina su scope antes de modificar o mover", v.Name)
				return
			}
		}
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
		mode := ""
		if exclusiveResult(x) != nil {
			mode = "&"
		}
		c.loans = append(c.loans, loan{v: v, path: path, mode: mode})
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
	return ir.IsPrimitive(t) && !ir.IsText(t) || t.Kind() == ir.KEnum && ir.IsCopy(t)
}
func layoutType(t ir.Type) ir.Type {
	if o, ok := t.(*ir.Optional); ok {
		return layoutType(o.Elem)
	}
	return t
}

func genericCopyField(t ir.Type) bool {
	if _, ok := t.(*ir.TypeParam); ok {
		return true
	}
	if o, ok := t.(*ir.Optional); ok {
		return genericCopyField(o.Elem)
	}
	return smallField(t)
}

func (c *checker) fieldReplace(call *syntax.Call, sel *syntax.Selector) ir.Expr {
	field := c.placeExpr(sel.X)
	if _, ok := field.(*ir.FieldRef); !ok {
		c.errf(sel.Pos, "replace necesita un campo de struct")
		return bad
	}
	if len(call.Args) != 1 {
		c.errf(call.Pos, "replace pide un valor nuevo")
		return bad
	}
	if v, path := place(field); v != nil {
		c.usePath(v, path, sel.Pos)
	}
	c.fieldReassignment(field, sel.Pos)
	value := c.expr(call.Args[0], field.Type())
	c.assignable(value, field.Type(), call.Args[0].ExprPos())
	value = c.consume(value, "el campo reemplazado", call.Args[0].ExprPos())
	if v, path := place(field); v != nil {
		c.useRoot(&varInfo{v: v}, sel.Pos)
		c.usePath(v, path, sel.Pos)
	}
	return &ir.FieldReplace{X: field, Value: value}
}
