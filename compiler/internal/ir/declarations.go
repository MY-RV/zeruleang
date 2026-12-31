// Declaraciones de programa y módulos, y contrato Declaration.
package ir

import (
	"github.com/my-rv/zeruleang/compiler/internal/adapter"
)

type Program struct {
	Dispatch   Dispatch
	Textable   TextableUses
	Error      *Interface
	Interfaces []*Interface
	Unions     []*Union
	Modules    []*Module
	Structs    []*Struct
	Enums      []*Enum
	Funcs      []*Func
}

type UnsafeLevel uint8

const (
	UnsafeNone UnsafeLevel = iota
	UnsafeStructured
	UnsafeUnstructured
)

func (level UnsafeLevel) String() string {
	switch level {
	case UnsafeStructured:
		return "structured"
	case UnsafeUnstructured:
		return "unstructured"
	default:
		return ""
	}
}

type Func struct {
	Loose                bool  // extensión sin tipo dueño: su receptor es el primer parámetro
	Concrete             bool  // copia de una función genérica para un tipo ya conocido
	ListMethod           bool  // firma común de una lista de tipos
	IteratorNext         *Func // paso del cursor devuelto por [iterator]
	LockBorrowsReceiver  bool  // el permiso de [lock] conserva una portilla de this
	Label                string
	UnsafeLevel          UnsafeLevel
	ExplicitCleanupOnly  bool // el cuerpo de [dispose] puede esperar
	Bridge               adapter.Bridge
	ReceiverParams       []*TypeParam
	ReceiverArgs         []Type
	ConditionalReceiver  bool
	CopyBorrowResult     bool // bodyless signature with multiple possible borrow sources
	BorrowedReturn       bool // the signature requests a borrowed result
	ReturnBorrow         *BorrowResult
	CursorBorrow         *BorrowResult
	MemoryBorrow         *BorrowResult // el resultado posee su valor y presta la memoria
	ReturnsAwaitableSend bool          // returned callback can suspend in a Send future
	ReturnsAwaitable     bool          // ABI of a returned function value
	Waits                bool
	LockWait             bool // solo puede suspender al adquirir una portilla
	TypeParams           []*TypeParam
	Origin               *Func
	TypeArgs             []Type
	Extension            bool
	Protocol             bool
	Module               *Module
	Vis                  string
	ValueOrError         bool // cada retorno tiene exactamente un valor o un error
	Owner                Type
	Receiver             *Var
	Associated           bool
	Name                 string
	Params               []*Var
	Ret                  Type // Void si no devuelve
	Body                 *Block
}

// Una declaración y un solo lugar, también al importarla con otro nombre.
type Global struct {
	Var    *Var
	Module *Module
	Vis    string
	Value  Expr
}

func (g *Global) DeclName() string    { return g.Var.Name }
func (g *Global) DeclModule() *Module { return g.Module }
func (g *Global) Visibility() string  { return g.Vis }

type Var struct {
	OptionalReadView    bool // Option<&T> para una selección con ?.
	OptionalMutableView bool // almacena un opcional de préstamos exclusivos

	TargetArch      bool          // variable fija que guarda Asm:arch()
	KeyTargets      []*LockTarget // destinos conocidos de unas llaves locales
	KeyValue        bool          // desarmado al crear las llaves, solo visible con su permiso
	LockAddress     bool          // retirar las marcas de la dirección local al salir
	LockValue       bool          // lugar prestado durante el cuerpo de lock
	MemoryBacked    bool          // el almacenamiento lo proporciona una Memory prestada
	Global          *Global
	AddressParam    bool // la función necesita la dirección del valor, no solo su vista
	CloneCallback   bool // preserve Clone when erasing this callable's concrete type
	DeferredTake    bool // un defer toma el valor vivo al salir
	AwaitableSend   bool // awaitable function returns a Send future
	Awaitable       bool // ABI of a function value
	Delayed         bool // se declara antes de recibir su primer valor
	ThreadSafe      bool // los valores de función preservan Send al borrar su tipo concreto
	VariadicGeneric bool
	Variadic        bool
	VariadicMode    string
	ViewElement     bool
	ContainerViews  ContainerViews
	ViewOwners      []*Var // dueños de los préstamos que puede conservar esta vista
	IsView          bool
	MutableView     bool
	MixedView       bool
	InitiallyOwned  bool // initialized with a value before a later assignment borrows
	CallbackPattern *Function
	Generic         bool
	Mode            string // "" préstamo, "&" exclusivo, "*" valor
	Name            string
	Type            Type
	Param           bool // parámetro
	Borrowed        bool // elemento prestado de un for; los parámetros usan Mode
	Reassigned      bool // se reasigna o modifica después de declararla
}
type Declaration interface {
	DeclName() string
	DeclModule() *Module
	Visibility() string
}

func (s *Struct) DeclName() string    { return s.Name }
func (s *Struct) DeclModule() *Module { return s.Module }
func (s *Struct) Visibility() string  { return s.Vis }
func (f *Func) DeclName() string      { return f.Name }
func (f *Func) DeclModule() *Module   { return f.Module }
func (f *Func) Visibility() string    { return f.Vis }

func (e *Enum) DeclName() string    { return e.Name }
func (e *Enum) DeclModule() *Module { return e.Module }
func (e *Enum) Visibility() string  { return e.Vis }

type Module struct {
	Package string

	Interfaces []*Interface
	Unions     []*Union
	Globals    []*Global
	Defaults   []*Func
	Enums      []*Enum
	Path       string
	Structs    []*Struct
	Funcs      []*Func
	Imports    []Import
}
type Import struct {
	Name string
	Decl Declaration
}

// GroupDecl da identidad de módulo a un nombre de forma; no existe en ejecución.
type GroupDecl struct {
	Name, Vis string
	Module    *Module
	Shape     Type
}

func (g *GroupDecl) DeclName() string    { return g.Name }
func (g *GroupDecl) DeclModule() *Module { return g.Module }
func (g *GroupDecl) Visibility() string  { return g.Vis }

func BorrowedVariadic(v *Var) bool {
	a, ok := v.Type.(*Array)
	return ok && v.Variadic && v.VariadicMode != "*" && (v.VariadicGeneric || !IsCopy(a.Elem) || a.Elem.Kind() == KStruct)
}
