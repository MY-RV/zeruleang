package ir

import (
	"slices"
	"strconv"
)

// nil significa datos propios. Una hoja vacía es una vista y los nodos
// interiores describen los campos, casos o el elemento de un array u opcional.
type ContainerViews []ContainerViews

func (v ContainerViews) Leaf() bool { return v != nil && len(v) == 0 }

func (v ContainerViews) Equal(other ContainerViews) bool {
	return (v == nil) == (other == nil) && slices.EqualFunc(v, other, ContainerViews.Equal)
}

func (v ContainerViews) Field(index int) ContainerViews {
	if index < 0 || index >= len(v) {
		return nil
	}
	return v[index]
}

// ContainerProjection sigue un acceso desde la variable que elige el almacenamiento.
func ContainerProjection(x Expr, storage func(*Var) ContainerViews) ContainerViews {
	switch x := x.(type) {
	case *VarRef:
		return storage(x.Var)
	case *Index:
		return ContainerProjection(x.X, storage).Field(0)
	case *Unwrap:
		return ContainerProjection(x.X, storage).Field(0)
	case *FieldRef:
		i, err := strconv.Atoi(x.Field.Name)
		if err == nil {
			return ContainerProjection(x.X, storage).Field(i)
		}
	}
	return nil
}

func ProjectedViews(x Expr) ContainerViews {
	return ContainerProjection(x, func(v *Var) ContainerViews { return v.ContainerViews })
}
