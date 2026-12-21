package ir

// Mem es el tipo interno de la instancia del preludio. No tiene nombre en zerulean.
var Mem Type = &Basic{KMem, "mem"}

type MemInstance struct{}

func (*MemInstance) Type() Type { return Mem }

// Owner mantiene la identidad del asignador y la del valor incluso al moverse.
type Owner struct{ Allocator, Elem Type }

func (*Owner) Kind() Kind     { return KOwner }
func (*Owner) String() string { return "el dueño de mem.create" }

var owners = map[Owner]*Owner{}

func OwnerOf(allocator, elem Type) *Owner {
	key := Owner{allocator, elem}
	if owners[key] == nil {
		owners[key] = &key
	}
	return owners[key]
}

type MemCreate struct {
	Receiver, Value Expr
	T               Type
	Try             bool
}

func (x *MemCreate) Type() Type { return x.T }

type MemAlloc struct {
	Receiver, Capacity Expr
	Fill, Map          Expr
	Elem, T            Type
	Try                bool
}

func (x *MemAlloc) Type() Type { return x.T }

// Uninit es una reserva, no un T. Solo assumeInit entrega el valor que se suelta.
type Uninit struct{ Elem Type }

func (*Uninit) Kind() Kind       { return KUninit }
func (t *Uninit) String() string { return "la reserva de mem.uninit<" + t.Elem.String() + ">" }

var uninitialized = map[Type]*Uninit{}

func UninitOf(elem Type) *Uninit {
	if uninitialized[elem] == nil {
		uninitialized[elem] = &Uninit{Elem: elem}
	}
	return uninitialized[elem]
}

type RawMem struct {
	Receiver, Arg Expr
	Name          string
	T             Type
}

func (x *RawMem) Type() Type { return x.T }
