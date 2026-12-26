package check

import (
	"strconv"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) structLit(e *syntax.StructLit, want ir.Type) ir.Expr {
	if name := c.importedName(e.Name); lockTypes[name] != nil || name == "LockToken" {
		c.errf(e.Pos, "%s no se fabrica con un literal; usa Lock:keys de zr:sync o as {key}", name)
		return bad
	}
	s := c.namedStruct(e.Name)
	if s == nil {
		c.unknownType(e.Pos, e.Name)
		return bad
	}
	if len(s.TypeParams) > 0 {
		sub := map[*ir.TypeParam]ir.Type{}
		args := []ir.Type{}
		if len(e.TypeArgs) > 0 {
			for _, a := range e.TypeArgs {
				args = append(args, c.valueTypeArg(a))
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
	if ir.IsHandleType(s) {
		c.errf(pos, "%s no se construye con un literal; usa una manija y sus portillas", s.Name)
		return bad
	}
	if ir.IsArenaMem(s) {
		c.errf(pos, "ArenaMem es opaca; usa ArenaMem:new()")
		return bad
	}
	if s == ir.CancelToken {
		c.errf(pos, "CancelToken es opaco; usa CancelToken:new()")
		return bad
	}
	if ir.IsCollection(s) {
		c.errf(pos, "%s es opaco; usa %s:new()", s.Name, s)
		return bad
	}
	if ir.IsAtomic(s) {
		c.errf(pos, "Atomic es opaco; usa Atomic<T>:new(v)")
		return bad
	}
	if s.RustPath != "" || s.COpaque {
		c.errf(pos, "%s es opaco: usa una función de la biblioteca para construirlo", s.Name)
		return bad
	}
	if ir.ContainsExclusive(s) {
		c.errf(pos, "los campos de %s guardan sus propios datos; recibe el préstamo exclusivo en un parámetro", s)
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
		c.bindStoredField(s, field, x)
		c.assignable(x, field.Type, f.Value.ExprPos())
		c.checkCallbackView(x, field.CallbackPattern, f.Value.ExprPos())
		x = c.consume(x, fieldTarget(f.Name), f.Value.ExprPos())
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

func fixedField(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.FieldRef:
		return x.Field.Fixed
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
		c.globalAccess(vi, e.Pos)
		c.useRoot(vi, e.Pos)
		return c.refineLocal(vi.v)
	case *syntax.Selector:
		if e.Optional {
			return c.optionalField(e)
		}
		x := c.field(e, false)
		if ref, ok := x.(*ir.VarRef); ok && ref.Var.LockValue {
			return c.refineLocal(ref.Var)
		}
		return c.refinedField(x)
	default:
		return c.expr(e, ir.Invalid)
	}
}

func (c *checker) field(e *syntax.Selector, read bool) ir.Expr {
	if e.Associated {
		c.errf(e.Pos, "%s es una función asociada; llámala con (…)", e.Name)
		return bad
	}
	if id, ok := unparen(e.X).(*syntax.Ident); ok && id.Name == "zr" && !c.implicitField(id.Name) && c.nameHint(id.Pos, "zr."+e.Name) {
		return bad
	}
	if g, ok := c.groupBinding(e.X); ok {
		return c.groupField(g, e.Name, e.Pos, read)
	}
	x := c.placeExpr(e.X)
	if x.Type() == ir.ActiveLock || x.Type() == ir.OptionalOf(ir.ActiveLock) {
		return c.activeField(x, e.Name, e.Pos, read)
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
		c.errf(e.Pos, "%s no tiene el campo %s%s", s.Name, e.Name, handleHint(s))
		return bad
	}
	if arg := mustLockArg(s); arg != nil && c.lockAddressField != e && !c.hasCustomLock(x) {
		c.errf(e.Pos, "el campo %s de %s requiere lock porque cumple MustLock", f.Name, s)
		return bad
	}
	return c.structField(x, s, f, e.Pos, read)
}

func (c *checker) structField(x ir.Expr, s *ir.Struct, f *ir.Field, p syntax.Pos, read bool) ir.Expr {
	if ir.HandleName(s) == "RefLock" {
		ports := c.activePorts()
		for i := len(ports) - 1; i >= 0; i-- {
			port := ports[i]
			if ir.SameSharedKey(port.Port, x) {
				v := port.Value
				if read {
					c.capture(v, "")
					c.checkLoans(v, "", "", p)
					return c.refineLocal(v)
				}
				return &ir.VarRef{Var: v}
			}
		}
	}
	if c.needsLock(s, p) {
		return bad
	}
	c.memberVisible(f.Vis, s, p, "campo "+f.Name)
	if s.Module != c.module {
		c.typeVisible(f.Type, p)
	}
	out := &ir.FieldRef{X: x, Field: f}
	if v, path := place(out); v != nil && read {
		c.capturePlace(out, "")
		c.usePath(v, path, p)
		c.checkLoans(v, path, "", p)
	}
	if read {
		return c.refinedField(out)
	}
	return out
}

func (c *checker) refinedField(x ir.Expr) ir.Expr {
	if v, path := place(x); v != nil {
		if binding := c.narrowed(fieldPlace{v, path}); binding != nil {
			return &ir.VarRef{Var: binding}
		}
	}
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
	return c.mutablePlace(x, p, "&")
}

// Escribir un elemento no cambia el largo ni la dirección del array.
func (c *checker) mutablePlace(x ir.Expr, p syntax.Pos, mode string) bool {
	if !c.writableCustom(x, p) {
		return false
	}
	if projection := ir.HandleProjection(x); projection != nil {
		c.errf(p, "%s es un préstamo de lectura; no se puede modificar ni prestar con &", projectionName(projection))
		return false
	}
	if !c.arrayCapability(x, p) {
		return false
	}

	if indirectPlace(x) {
		return true
	}
	if _, ok := x.(*ir.Arrow); ok {
		return true
	}
	v, path := place(x)
	if v != nil {
		c.invalidateFields(v, path)
	}
	if v == nil {
		c.errf(p, "el préstamo exclusivo necesita una variable mutable")
		return false
	}
	// El nombre de una variable importada puede ser otro en este módulo.
	fixed := false
	if v.Global == nil {
		vi := c.lookup(v.Name)
		if vi == nil {
			return false
		}
		fixed = vi.fixed
	}
	_, hasLoan := c.st.viewLoans[v]
	if v.IsView && !v.MutableView && (!v.InitiallyOwned || hasLoan) {
		c.errf(p, "%s es una vista de lectura; usa clone para modificarla", v.Name)
		return false
	}
	if v.LockValue && v.Mode == "" {
		c.errf(p, "el permiso de lectura de lock no permite modificar ni prestar con &")
		return false
	}
	if v.Borrowed || v.Param && v.Mode == "" {
		c.errf(p, "%s es un préstamo de lectura; usa &%s en la firma", v.Name, v.Type)
		return false
	}
	if ir.IsCopy(x.Type()) {
		if path == "" && fixed && !v.Param {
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
	c.checkLoans(v, path, mode, p)
	c.capturePlace(x, "&")
	if path != "" || mode == "[]" {
		c.ownContainer(v)
	}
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
		val = c.consume(val, fieldTarget(e.Name), s.Value.ExprPos())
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
	if op != "=" && (indexed(f) && exclusiveResult(f) != nil || c.method(f.Type(), operatorProtocol[op[:len(op)-1]], false) != nil) {
		defer c.hold(f)()
	}
	if val == nil {
		val = c.expr(s.Value, c.compoundWant(f.Type(), op))
	}
	if st, ok := f.X.Type().(*ir.Struct); ok {
		c.bindStoredField(st, f.Field, val)
	}
	c.assignable(val, c.compoundWant(f.Type(), op), s.Value.ExprPos())
	c.checkCallbackView(val, f.Field.CallbackPattern, s.Value.ExprPos())
	val = c.compoundValue(f.Type(), op, val, s.Value.ExprPos())
	if v != nil && v.Global == nil {
		if vi := c.lookup(v.Name); vi != nil {
			c.useRoot(vi, e.Pos)
		}
	}
	if op != "=" && f.Type() != ir.Invalid && c.method(f.Type(), operatorProtocol[op[:len(op)-1]], false) == nil && !builtinOperator(f.Type(), op) {
		c.errf(s.Pos, "%s no aplica a %s", op, f.Type())
	}
	if op == "=" && !syntaxIndexed(e) {
		val = c.consume(val, fieldTarget(path), s.Value.ExprPos())
	}
	if op == "=" {
		c.recordPlaceCleanup(f.Type(), s.Pos, fieldPlace{v, path}, false)
		c.releaseReturnedViews(v, path)
		c.fieldReassignment(f, s.Target.ExprPos())
		c.st.bindTaskReceipts(f, val)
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

func syntaxIndexed(e syntax.Expr) bool {
	switch e := unparen(e).(type) {
	case *syntax.Index, *syntax.DerefExpr:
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
