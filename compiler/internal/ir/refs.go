package ir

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

type SharedAssign struct {
	Target *SharedAccess
	Op     string
	Value  Expr
}

func (*SharedAssign) isStmt() {}

type Lock struct {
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
	case *SharedAccess:
		b, ok := b.(*SharedAccess)
		if !ok || !SameSharedKey(a.Key, b.Key) || len(a.Fields) != len(b.Fields) {
			return false
		}
		for i, f := range a.Fields {
			if f != b.Fields[i] {
				return false
			}
		}
		return true
	case *FieldRef:
		b, ok := b.(*FieldRef)
		return ok && a.Field == b.Field && SameSharedKey(a.X, b.X)
	}
	return false
}
