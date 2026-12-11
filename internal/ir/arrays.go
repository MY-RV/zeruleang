package ir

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
// X is an array view, or an iterator obtained by the normal [iterator] protocol.
type IterableCall struct {
	X        Expr
	Name     string
	Arg      Expr
	T        Type
	Elem     Type
	Equality *Func
	Order    *Func
}

func (e *IterableCall) Type() Type { return e.T }
