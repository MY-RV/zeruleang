package check

import (
	"fmt"
	"sort"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Identidad y rutas de lugares (variables y campos).

// state: qué variables ya no tienen valor en este punto del flujo.
type fieldPlace struct {
	v    *ir.Var
	path string
}

func root(x ir.Expr) *ir.Var { v, _ := place(x); return v }

func lockedPlace(x ir.Expr) bool {
	v := root(x)
	return v != nil && v.LockValue
}

// Incluso el dueño de Caja<&T> solo tiene prestado el valor tras el campo.
func throughExclusive(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.FieldRef:
		return x.Field.Type.Kind() == ir.KExclusive || throughExclusive(x.X)
	case *ir.Index:
		return x.T.Kind() == ir.KExclusive || throughExclusive(x.X)
	case *ir.Unwrap:
		return throughExclusive(x.X)
	}
	return false
}

func structField(x ir.Expr) *ir.FieldRef {
	if u, ok := x.(*ir.Unwrap); ok {
		x = u.X
	}
	if f, ok := x.(*ir.FieldRef); ok && f.X.Type().Kind() == ir.KStruct {
		return f
	}
	return nil
}
func indexed(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.Call:
		return x.Func.Name == "[[]]" && x.Func.Receiver.Mode == "&"
	case *ir.Index:
		return true
	case *ir.FieldRef:
		return indexed(x.X)
	case *ir.Unwrap:
		return indexed(x.X)
	}
	return false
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
func disposableParent(x ir.Expr) (*ir.Struct, string) {
	switch x := x.(type) {
	case *ir.FieldRef:
		if st, ok := x.X.Type().(*ir.Struct); ok {
			base := st
			if base.Base != nil {
				base = base.Base
			}
			if base.Protocols["[dispose]"] != nil {
				_, path := place(x.X)
				return base, path
			}
		}
		return disposableParent(x.X)
	case *ir.Index:
		return disposableParent(x.X)
	case *ir.Unwrap:
		return disposableParent(x.X)
	}
	return nil, ""
}

// place identifica una variable y una ruta de campos, sin crear préstamos duraderos.
func place(x ir.Expr) (*ir.Var, string) {
	switch x := x.(type) {
	case *ir.Call:
		if x.Func.ReturnBorrow != nil && x.Func.ReturnBorrow.Mutable {
			return place(x.Receiver)
		}
	case *ir.OptionalCall:
		if x.Exclusive {
			return place(x.X)
		}
	case *ir.InterfaceValue:
		return place(x.X)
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
		if m.to.argument {
			c.reusedArgument(m, v.Name+"."+h, p)
			delete(c.st.holes[v], h)
			c.usePath(v, path, p)
			return
		}
		if m.to.kind == moveFilter && ir.IsCloneable(v.Type) {
			c.reusedFilter(v.Name+"."+h, m, p)
			return
		}
		c.errf(p, "%s is incomplete: %s was moved on line %d; reassign the field or use clone", v.Name, h, m.pos.Line)
	}
}
func (c *checker) syntaxFieldPlace(e syntax.Expr) (fieldPlace, bool) {
	switch x := unparen(e).(type) {
	case *syntax.Ident:
		if vi := c.lookup(x.Name); vi != nil {
			return fieldPlace{v: vi.v}, true
		}
	case *syntax.Selector:
		if key, ok := c.syntaxFieldPlace(x.X); ok {
			if key.path != "" {
				key.path += "."
			}
			key.path += x.Name
			return key, true
		}
	}
	return fieldPlace{}, false
}

// A fixed index in a read-only array parameter denotes the same element at each read.
func (c *checker) readIndexPlace(ix *syntax.Index) (fieldPlace, bool) {
	key, ok := c.syntaxFieldPlace(ix.X)
	if !ok || key.path != "" || !key.v.Param || key.v.Mode != "" || len(ix.More) != 0 {
		return fieldPlace{}, false
	}
	if _, ok := key.v.Type.(*ir.Array); !ok {
		return fieldPlace{}, false
	}
	index, stable := c.stableIndex(ix.At)
	if !stable {
		return fieldPlace{}, false
	}
	key.path = "[" + index + "]"
	return key, true
}
func (c *checker) stableIndex(e syntax.Expr) (string, bool) {
	switch n := unparen(e).(type) {
	case *syntax.IntLit:
		return strings.ReplaceAll(n.Text, "_", "") + n.Suffix, true
	case *syntax.Ident:
		if vi := c.lookup(n.Name); vi != nil && vi.fixed && ir.IsInt(vi.v.Type) {
			return fmt.Sprintf("%p", vi.v), true
		}
		if k := c.constants[n.Name]; k != nil && k.T != nil && ir.IsInt(k.T) {
			return n.Name, true
		}
	case *syntax.Binary:
		if ir.IsInt(c.typeHint(n.X)) && ir.IsInt(c.typeHint(n.Y)) {
			a, ok := c.stableIndex(n.X)
			b, other := c.stableIndex(n.Y)
			if ok && other {
				return "(" + a + n.Op.String() + b + ")", true
			}
		}
	}
	return "", false
}

// Seguir un puntero da otro lugar, independiente de la variable que guarda
// la dirección. Los campos e índices conservan esa condición.
func indirectPlace(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.Deref:
		return true
	case *ir.FieldRef:
		return indirectPlace(x.X)
	case *ir.Index:
		return indirectPlace(x.X)
	case *ir.Unwrap:
		return indirectPlace(x.X)
	}
	return false
}

func addressable(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.Deref, *ir.VarRef:
		return true
	case *ir.FieldRef:
		return addressable(x.X)
	case *ir.Index:
		return x.X.Type().Kind() == ir.KArray && addressable(x.X)
	case *ir.Unwrap:
		return addressable(x.X)
	}
	return false
}
