package ir

import "slices"

// Ref is an owning key. Accesses carry the content type, never the key type.
type Ref struct {
	Elem Type
	Auto bool
}

func (*Ref) Kind() Kind       { return KRef }
func (r *Ref) String() string { return "ref " + r.Elem.String() }

var refs = map[struct {
	T    Type
	Auto bool
}]*Ref{}

func RefOf(t Type, auto bool) *Ref {
	k := struct {
		T    Type
		Auto bool
	}{t, auto}
	if r := refs[k]; r != nil {
		return r
	}
	r := &Ref{t, auto}
	refs[k] = r
	return r
}

type RefNew struct {
	X      Expr
	T      *Ref
	Create bool
}

func (r *RefNew) Type() Type { return r.T }

type SharedAccess struct {
	Key       Expr
	Fields    []*Field
	T         Type
	Line, Col int
}

func (r *SharedAccess) Type() Type { return r.T }

// Un destino @global identifica el almacenamiento, no una llave ref del usuario.
func (r *SharedAccess) Global() *Global {
	if key, ok := r.Key.(*VarRef); ok {
		return key.Var.Global
	}
	return nil
}

// AccessRelation describes the first access relative to the second.
type AccessRelation uint8

const (
	SharedIndependent AccessRelation = iota
	SharedEqual
	SharedAncestor
	SharedDescendant
)

func (r AccessRelation) Covers() bool   { return r == SharedEqual || r == SharedAncestor }
func (r AccessRelation) Overlaps() bool { return r != SharedIndependent }

// SharedRelation compares field identities under a stable key. Resolving
// aliases, when appropriate, is the caller's responsibility.
func SharedRelation(a, b *SharedAccess) AccessRelation {
	if !SameSharedKey(a.Key, b.Key) {
		return SharedIndependent
	}
	n := min(len(a.Fields), len(b.Fields))
	if !slices.Equal(a.Fields[:n], b.Fields[:n]) {
		return SharedIndependent
	}
	switch {
	case len(a.Fields) < len(b.Fields):
		return SharedAncestor
	case len(a.Fields) > len(b.Fields):
		return SharedDescendant
	default:
		return SharedEqual
	}
}

type SharedAssign struct {
	Target *SharedAccess
	Op     string
	Value  Expr
}

func (*SharedAssign) isStmt() {}

// La portilla identifica la caja y su modo. Las proyecciones interiores
// parten de Value, tanto por .v como por el nombre del desarme.
type LockTarget struct {
	Port          Expr
	Value         *Var
	Write, Frozen bool
}

type Lock struct {
	Target    *LockTarget
	Suspend   bool
	Accesses  []*SharedAccess
	Line, Col int
	Body      *Block
	T         Type
	Label     string
	Value     bool
}

func (r *Lock) Type() Type {
	if r.Value {
		return ResultOf(r.T)
	}
	return r.T
}

// SameSharedKey compares stable storage routes without equating a nested key with
// the object containing that key. Locking a key field never locks its contents.
func SameSharedKey(a, b Expr) bool {
	switch a := a.(type) {
	case *VarRef:
		b, ok := b.(*VarRef)
		return ok && a.Var == b.Var
	case *Unwrap:
		b, ok := b.(*Unwrap)
		return ok && SameSharedKey(a.X, b.X)
	case *Index:
		b, ok := b.(*Index)
		if !ok || !SameSharedKey(a.X, b.X) {
			return false
		}
		// Un índice calculado podría cambiar entre la cabecera y el uso.
		i, left := a.At.(*Const)
		j, right := b.At.(*Const)
		return left && right && i.T == j.T && i.Text == j.Text
	case *SharedAccess:
		b, ok := b.(*SharedAccess)
		return ok && SharedRelation(a, b) == SharedEqual
	case *FieldRef:
		b, ok := b.(*FieldRef)
		return ok && a.Field == b.Field && SameSharedKey(a.X, b.X)
	}
	return false
}
