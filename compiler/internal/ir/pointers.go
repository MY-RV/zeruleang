package ir

// Pointer representa una dirección sin vínculo de préstamo con el dueño.
type Pointer struct{ Elem Type }

func (*Pointer) Kind() Kind       { return KPointer }
func (p *Pointer) String() string { return "@" + p.Elem.String() }

var pointers = map[Type]*Pointer{}

func PointerOf(elem Type) *Pointer {
	if pointers[elem] == nil {
		pointers[elem] = &Pointer{Elem: elem}
	}
	return pointers[elem]
}

type Address struct{ X Expr }

func (a *Address) Type() Type { return AddressType(a.X.Type()) }

func AddressType(t Type) Type {
	if owner, ok := t.(*Owner); ok {
		t = owner.Elem
	}
	return PointerOf(t)
}

type Deref struct{ X Expr }

func (d *Deref) Type() Type { return d.X.Type().(*Pointer).Elem }

type PointerAssign struct {
	Protocol *Func
	Target   *Deref
	Op       string
	Value    Expr
}

func (*PointerAssign) isStmt() {}
