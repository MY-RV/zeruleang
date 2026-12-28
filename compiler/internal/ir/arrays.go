package ir

import "strconv"

// ArrayLength is a constant argument in a generic substitution.
type ArrayLength uint64

func (n ArrayLength) Kind() Kind     { return KArrayLength }
func (n ArrayLength) String() string { return strconv.FormatUint(uint64(n), 10) }

func IsFixedArray(t Type) bool {
	a, ok := t.(*Array)
	return ok && a.Len != nil
}

// ArrayCall includes the header methods and compiler-provided library extensions.
// pushStart/pushAt/popStart/popAt conceptually are library methods with & receivers.
type ArrayCall struct {
	X     Expr
	Name  string
	Args  []Expr
	T     Type
	Pos   SourcePos
	Order *Func
}

func (e *ArrayCall) Type() Type { return e.T }

type ArrayNew struct {
	T              *Array
	Cap, Len, Fill Expr
}

func (e *ArrayNew) Type() Type { return e.T }

// IterableCall provisions library extensions without an import for now.
// X is an array, text, or an iterator obtained by the normal [iterator] protocol.
type IterableCall struct {
	Next     *Func
	X        Expr
	Name     string
	Arg      Expr
	T        Type
	Elem     Type
	Equality *Func
	Order    *Func
	Found    *Var // get marca aquí si halló el elemento
}

func (e *IterableCall) Type() Type { return e.T }

// Los casos de enum se pueden repetir aunque [clone] o [dispose] impidan
// representar su discriminante con el trait Copy de Rust.
func CollectionCopies(t Type) bool {
	return IsCopy(t) || t.Kind() == KEnum
}
