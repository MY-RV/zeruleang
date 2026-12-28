// Package ir es la IR propia de zerulean: lo que produce el frontend y lo único que ve el
// backend. No sabe nada de Rust.
package ir

type Block struct {
	EnterSelection string // activa el rescue común al entrar en esta rama
	Manual         map[Stmt]*ManualRegion
	Diverges       bool // todos los caminos salen del bloque
	Label          string
	Rescue         *Rescue
	Stmts          []Stmt
}

type Stmt interface{ isStmt() }

type Let struct {
	Var   *Var
	Value Expr
}

type Assign struct {
	Protocol *Func
	Var      *Var
	Op       string // "=", "+=", …
	Value    Expr
}

type IndexAssign struct {
	Protocol *Func
	Target   Expr // *Index o llamada a &[[]] que presta el elemento
	Op       string
	Value    Expr
}

type ExprStmt struct {
	X       Expr
	Discard bool // una flecha de efecto no mueve el lugar que lee
}

type Return struct {
	Value  Expr
	Label  string
	Borrow *BorrowResult
} // Value nil = sin valor

type If struct {
	Cond Expr
	Then *Block
	Else Stmt // nil, *Block o *If
}

type LoopKind int

const (
	LoopInfinite LoopKind = iota
	LoopWhile
	LoopRange
	LoopArray
	LoopIterator
)

type Loop struct {
	Next   *Func
	Label  string
	Kind   LoopKind
	Cond   Expr   // LoopWhile
	Var    *Var   // elemento del recorrido
	Parts  []*Let // proyecciones de la tupla al entrar en cada vuelta
	Lo, Hi Expr   // LoopRange
	Incl   bool
	Body   *Block
	Iter   Expr // LoopArray
	Key    *Var // índice opcional, usize
}

type Break struct{ Label string }
type Continue struct{ Label string }

// Print: stdo.line / stdo.write / stde.line / stde.write.
type Print struct {
	Stderr  bool
	Newline bool
	Arg     Expr // nil = solo salto de línea
}

func (*Let) isStmt()         {}
func (*Assign) isStmt()      {}
func (*IndexAssign) isStmt() {}
func (*ExprStmt) isStmt()    {}
func (*Return) isStmt()      {}
func (*If) isStmt()          {}
func (*Loop) isStmt()        {}
func (*Break) isStmt()       {}
func (*Continue) isStmt()    {}
func (*Print) isStmt()       {}
func (*Block) isStmt()       {}

type Expr interface{ Type() Type }

// Const: literal numérico o bool. Text son los dígitos tal como se escribieron
// (sin sufijo). FromInt: entero usado donde se esperaba decimal (x: f64 = 1).
type Const struct {
	T       Type
	Text    string
	FromInt bool
}

// Str: literal de string sin interpolación (vista que vive todo el programa).
type Str struct {
	Value string
	T     Type
}

// Interp: "hola {name}". Partes literales (Expr nil) o expresiones.
type Interp struct {
	Parts []Part
	T     Type
}

type Part struct {
	Lit  string
	Expr Expr
}

type VarRef struct{ Var *Var }

type Binary struct {
	Protocol *Func
	Op       string // "+", "==", "&&", …
	X, Y     Expr
	T        Type
}

type Unary struct {
	Op string // "-", "!"
	X  Expr
}

type CallPreparation struct {
	At      int
	Binding *Let
}

type Call struct {
	NativeResult Type
	Site         SourcePos
	File         string
	Prepare      []CallPreparation
	ArgTemps     map[int]*Var
	Checked      bool
	Receiver     Expr
	Func         *Func
	Args         []Expr
}

// Cond: c ? a : b
type Cond struct {
	C, A, B Expr
}

// Clone: copia desvinculada.
type Clone struct {
	X        Expr
	CaseOnly bool // repetir el discriminante de un enum sin ejecutar [clone]
}

func (e *Const) Type() Type { return e.T }
func (e *Str) Type() Type {
	if e.T != nil {
		return e.T
	}
	return String
}
func (e *Interp) Type() Type {
	if e.T != nil {
		return e.T
	}
	return String
}
func (e *VarRef) Type() Type { return e.Var.Type }
func (e *Binary) Type() Type { return e.T }
func (e *Unary) Type() Type  { return e.X.Type() }
func (e *Call) Type() Type {
	if e.NativeResult != nil {
		return e.NativeResult
	}
	if e.Func.ReturnBorrow != nil {
		return ProjectedType(e.Func.Ret)
	}
	return e.Func.Ret
}
func (e *Cond) Type() Type {
	if e.A.Type() == Never {
		return e.B.Type()
	}
	return e.A.Type()
}
func (e *Clone) Type() Type { return e.X.Type() }

// Nil y Some representan el vacío y la promoción de T a T?.
type Nil struct{ T Type }

func (e *Nil) Type() Type { return e.T }

type Some struct{ X Expr }

func (e *Some) Type() Type { return OptionalOf(e.X.Type()) }

// Unwrap solo aparece cuando el flujo probó que el valor está presente.
type Unwrap struct{ X Expr }

func (e *Unwrap) Type() Type { return e.X.Type().(*Optional).Elem }

type OptionalTruth struct{ X Expr }

func (e *OptionalTruth) Type() Type { return Bool }

type AlwaysTrue struct{ X Expr }

func (*AlwaysTrue) Type() Type { return Bool }

type ChoiceTruth struct{ X Expr }

func (*ChoiceTruth) Type() Type { return Bool }

type HasValue struct{ X Expr }

func (e *HasValue) Type() Type { return Bool }

// ReadLine reads a line from standard input; nil marks end of input.
type ReadLine struct{}

func (*ReadLine) Type() Type { return OptionalOf(String) }

// ProcessCall lee los argumentos o el entorno del proceso, o lo termina.
type ProcessCall struct {
	Name string // args, env, exit
	Arg  Expr
}

func (e *ProcessCall) Type() Type {
	switch e.Name {
	case "args":
		return ArrayOf(String)
	case "env":
		return OptionalOf(String)
	}
	return Never
}

type ErrorValue struct {
	Msg Expr
	T   *Interface
}

func (e *ErrorValue) Type() Type { return e.T }

type TupleValue struct {
	Elems        []Expr
	Prepared     bool
	ValueOrError bool
}

func (e *TupleValue) Type() Type {
	ts := make([]Type, len(e.Elems))
	for i, x := range e.Elems {
		ts[i] = x.Type()
	}
	return TupleOf(ts...)
}

type Destructure struct {
	Vars    []*Var
	Value   Expr
	Declare bool
}

func (*Destructure) isStmt() {}

// ResultOpen projects a success into the requested tuple positions and appends
// the error. Without Paths, it selects just the error from a Result<void>.
type ResultOpen struct {
	X     Expr
	Paths [][]int
	T     Type
}

func (e *ResultOpen) Type() Type { return e.T }

// ArrayLit crea un array dueño; Index lee un elemento sin moverlo.
type ArrayLit struct {
	SingleArg bool // envoltorio de un solo elemento en push/pushAt/pushStart
	T         *Array
	Elems     []Expr
}
type Index struct {
	X, At Expr
	T     Type
}
type Len struct{ X Expr }
type Push struct{ X, Value Expr }

func (e *ArrayLit) Type() Type { return e.T }
func (e *Index) Type() Type    { return ProjectedType(e.T) }
func (e *Len) Type() Type      { return Usize }
func (e *Push) Type() Type     { return Void }
func IsOwned(t Type) bool      { return !IsCopy(t) && t != Invalid && t != Void && t != Never }

type FieldRef struct {
	X         Expr
	Field     *Field
	Take      bool // this use moves the field
	NeedsSlot bool // this field lies under a destructor
}

func (e *FieldRef) Type() Type { return ProjectedType(e.Field.Type) }

type StructLit struct {
	Struct *Struct
	Fields []FieldValue
}

type FieldValue struct {
	Field *Field
	Value Expr
}

func (e *StructLit) Type() Type { return e.Struct }

type FieldAssign struct {
	Protocol *Func
	Target   *FieldRef
	Op       string
	Value    Expr
}

func (*FieldAssign) isStmt() {}

// Group es una forma de nombres de compilación; solo los retornos se materializan.
type GroupValue struct {
	Prepared bool
	T        *Group
	Elems    []Expr
}

func (e *GroupValue) Type() Type { return e.T }

// MutableTemp da almacenamiento propio a un argumento exclusivo sintetizado.
type MutableTemp struct{ X Expr }

func (e *MutableTemp) Type() Type { return e.X.Type() }

type BlockExpr struct {
	ValueOrError bool
	CheckedScope bool
	T            Type
	Body         *Block
	Label        string
}

func (e *BlockExpr) Type() Type { return e.T }

// Sequence agrupa declaraciones aplanadas sin introducir un scope.
type Sequence struct{ Stmts []Stmt }

func (*Sequence) isStmt()      {}
func (e *EnumCase) Type() Type { return e.Enum }

type EnumData struct {
	X Expr
	T Type
}

func (e *EnumData) Type() Type { return e.T }

type EnumValues struct{ Enum *Enum }

func (e *EnumValues) Type() Type { return ArrayOf(e.Enum) }

type EnumLookup struct {
	Enum *Enum
	Key  bool
	X    Expr
	T    *Tuple
}

func (e *EnumLookup) Type() Type { return e.T }

type Switch struct {
	Fallback     Expr
	ValueOrError bool
	Rescue       *Rescue
	Label        string
	Subject      Expr
	Branches     []*SwitchBranch
	T            Type
	Exhaustive   bool
}
type SwitchBranch struct {
	Present bool // T en un match de T?
	Binding *Var
	Members []int
	Keys    []Expr
	Else    bool
	Body    *Block
}

func (e *Switch) Type() Type { return e.T }
func (*Switch) isStmt()      {}

// Declaration conserva la identidad de un nombre importado, cualquiera sea su clase.
// Rescue recibe la limitación detenida como error.
type Rescue struct {
	Selection string // vacío si protege el bloque completo
	Error     *Var
	Body      *Block
}
type Raise struct{ X Expr }

func (*Raise) Type() Type { return Never }

type Checked struct {
	Body  *Block
	Label string
	T     Type
}

func (e *Checked) Type() Type { return ResultOf(e.T) }

type OptionalField struct {
	X     Expr
	Field *Field
	Len   bool
	T     Type
}

func (e *OptionalField) Type() Type { return OptionalOf(e.T) }

type OptionalCall struct {
	ReadView  bool
	Borrowed  bool
	X         Expr
	Bind      *Var
	Body      Expr
	Mode      string
	Exclusive bool
}

func (e *OptionalCall) Type() Type {
	if t := e.Body.Type(); t == Void {
		return Void
	}
	return OptionalOf(e.Body.Type())
}

type Defer struct {
	Target   string
	Body     *Block
	Captures []*Var
	Moves    []*Var
}

func (*Defer) isStmt() {}

type IteratorValue struct {
	X Expr
	T *Iterator
}

func (e *IteratorValue) Type() Type { return e.T }

type Capture struct {
	Var   *Var
	Path  string
	Value Expr
	Mode  string
}
type Arrow struct {
	CloneCallback bool // preserve Clone when erasing this callable's concrete type
	AwaitableSend bool
	Awaitable     bool
	Line, Col     int
	T             *Function
	Func          *Func
	Captures      []Capture
	Own           bool
	ThreadSafe    bool
	Scope         string
}

func (e *Arrow) Type() Type { return e.T }

type FuncRef struct {
	CloneCallback bool // preserve Clone when erasing this callable's concrete type
	RustCallback  bool // A named function adapted by a call-site bridge.
	AwaitableSend bool
	Awaitable     bool
	ThreadSafe    bool
	Line, Col     int
	Func          *Func
	T             *Function
}

func (e *FuncRef) Type() Type { return e.T }

type Invoke struct {
	AtomicWait    bool // la espera debe poder ceder incluso con un futuro local
	AwaitableSend bool
	Waits         bool
	Checked       bool
	Mode          string
	Fun           Expr
	Args          []Expr
	T             *Function
}

func (e *Invoke) Type() Type { return e.T.Ret }

// Coalesce evaluates Y only when X is absent.
type Coalesce struct {
	Borrowed bool
	X, Y     Expr
	T        Type
}

func (e *Coalesce) Type() Type { return e.T }

// Slice is a read-only view of the source. Missing bounds mean its start/end.
type Slice struct {
	X, Lo, Hi Expr
	Incl      bool
	Pos       SourcePos
	T         Type
}

func (e *Slice) Type() Type {
	if e.T != nil {
		return e.T
	}
	return e.X.Type()
}

// StringCall is a built-in string operation; View operations borrow X.
type StringCall struct {
	Pos  SourcePos
	X    Expr
	Name string
	Args []Expr
	T    Type
	View bool
}

func (e *StringCall) Type() Type { return e.T }

// VariadicInput preserves source evaluation order and keeps borrowed temporaries alive.
type VariadicInput struct {
	Var   *Var
	Value Expr
	Param *Var
}

// VariadicArgs is a call-local slice; loose elements are stored on the stack.
type VariadicArgs struct {
	Generic bool
	Prepare []*VariadicInput
	T       *Array
	Mode    string
	Elems   []Expr
	Spread  []bool
}

func (e *VariadicArgs) Type() Type { return e.T }
