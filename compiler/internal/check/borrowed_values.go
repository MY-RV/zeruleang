package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// El aviso se decide al cerrar el ámbito, cuando ya vimos las escrituras
// del nuevo nombre. Con dos vistas en uso tampoco es un simple renombre.
func (c *checker) renameSource(s *syntax.DeclStmt, value ir.Expr) string {
	if s.Type != nil || s.Fixed || s.Name == "_" || value.Type() == ir.Invalid {
		return ""
	}
	id, ok := unparen(s.Value).(*syntax.Ident)
	if !ok || id.Name == s.Name {
		return ""
	}
	info := c.lookup(id.Name)
	if info == nil {
		return ""
	}
	v := info.v
	if v.Global != nil || v.Borrowed || v.Param && v.Mode != "*" ||
		v.Type.Kind() == ir.KEnum || ir.IsPrimitive(v.Type) && !ir.IsText(v.Type) ||
		v.IsView && c.liveViewAfter[id.Name] {
		return ""
	}
	return id.Name
}

// El nombre sigue siendo un parámetro. Solo cambia el lugar al que se
// escribe en los receptores y los parámetros escalares o genéricos.
func (c *checker) replaceParam(v *ir.Var) bool {
	return v.Param && v.Mode == "&" && !v.Variadic &&
		(c.fn != nil && v == c.fn.Receiver || ir.IsCopy(v.Type) || v.Type.Kind() == ir.KTypeParam || v.Type.Kind() == ir.KEnum)
}

// Un índice y el nombre de un for sobre un array designan el mismo tipo
// de préstamo. Los iteradores que entregan sus elementos no lo crean.
func (c *checker) rejectBorrowedMove(x ir.Expr, to transferPurpose, pos syntax.Pos) bool {
	v, path := place(x)
	if to.kind == moveDefer {
		return false
	}
	if loop := c.varIterations[v]; loop != nil && v.Borrowed && loop.out.Iter != nil && ir.CollectionElement(loop.out.Iter.Type()) != nil {
		c.needClone(x, pos, "element is still in the collection; use clone")
		return true
	}
	if indexed(x) || v != nil && v.Borrowed && c.varIterations[v] != nil {
		if v != nil && path == "" {
			c.errf(pos, "element is still in the array; use clone %s or remove it from the array", v.Name)
		} else {
			c.needClone(x, pos, "element is still in the array; use clone or remove it from the array")
		}
		return true
	}
	switch to.kind {
	case moveAssignment, moveDestructure, moveElement, moveArray, moveTuple:
		borrowed := v != nil && (v.Param && v.Mode != "*" || v.Borrowed || v.IsView && path != "")
		if field, ok := x.(*ir.FieldRef); ok && v == nil {
			view, _ := c.viewOf(field.X)
			borrowed = view != nil
		}
		if borrowed {
			c.needClone(x, pos, "cannot move "+x.Type().String()+" out of a borrow; use clone")
			return true
		}
	}
	return false
}
