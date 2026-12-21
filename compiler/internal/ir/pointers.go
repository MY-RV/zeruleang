package ir

// TargetPointerBits es el ancho de usize y de las direcciones en el destino.
// zrrt no compila para otro ancho: un destino nuevo, como Wasm, tiene que
// pasar por aquí antes de calcular tamaños.
const TargetPointerBits = 64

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

type Address struct {
	X Expr
	// La cabecera conserva el origen. Solo necesita su identidad, sin
	// fabricar un puntero con permiso para modificar el lugar.
	ForLock bool
}

func (a *Address) Type() Type { return AddressType(a.X.Type()) }

func AddressType(t Type) Type {
	switch storage := t.(type) {
	case *Owner:
		t = storage.Elem
	case *Uninit:
		t = storage.Elem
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

// PointerCall conserva el receptor y los argumentos en orden de evaluación.
type PointerCall struct {
	X    Expr
	Name string
	Args []Expr
	T    Type
}

func (x *PointerCall) Type() Type { return x.T }
