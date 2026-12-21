// Package ir es la IR propia de zerulean: lo que produce el frontend y lo único que ve el
// backend. No sabe nada de Rust.
package ir

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/internal/adapter"
)

// Kind clasifica un tipo.
type Kind int

const (
	KInvalid Kind = iota
	KVoid
	KNever
	KBool
	KI8
	KI16
	KI32
	KI64
	KI128
	KIsize
	KU8
	KU16
	KU32
	KU64
	KU128
	KUsize
	KF32
	KF64
	KRune
	KString
	KTextRunes
	KTextUnit
	KStruct
	KArray
	KOptional
	KTuple
	KGroup
	KEnum
	KUnion
	KInterface
	KTypeParam
	KIterator
	KAsync
	KFunction
	KRef
	KYield
	KResult
	KArrayLength
)

// Type es un tipo de zerulean o un largo usado como argumento genérico.
// Los tipos se internan y los largos constantes se comparan por valor.
type Type interface {
	Kind() Kind
	String() string
}

// Basic: primitivos (y los internos Invalid, Void, Never).
type Basic struct {
	kind Kind
	name string
}

func (b *Basic) Kind() Kind     { return b.kind }
func (b *Basic) String() string { return b.name }

var (
	Invalid   Type = &Basic{KInvalid, "?"}
	Void      Type = &Basic{KVoid, "nada"}
	Never     Type = &Basic{KNever, "never"}
	Bool      Type = &Basic{KBool, "bool"}
	I8        Type = &Basic{KI8, "i8"}
	I16       Type = &Basic{KI16, "i16"}
	I32       Type = &Basic{KI32, "i32"}
	I64       Type = &Basic{KI64, "i64"}
	I128      Type = &Basic{KI128, "i128"}
	Isize     Type = &Basic{KIsize, "isize"}
	U8        Type = &Basic{KU8, "u8"}
	U16       Type = &Basic{KU16, "u16"}
	U32       Type = &Basic{KU32, "u32"}
	U64       Type = &Basic{KU64, "u64"}
	U128      Type = &Basic{KU128, "u128"}
	Usize     Type = &Basic{KUsize, "usize"}
	F32       Type = &Basic{KF32, "f32"}
	F64       Type = &Basic{KF64, "f64"}
	Rune      Type = &Basic{KRune, "rune"}
	String    Type = &Basic{KString, "text"}
	Utf16     Type = &Basic{KString, "utf16"}
	Utf32     Type = &Basic{KString, "utf32"}
	UTF            = &Interface{Name: "UTF"}
	TextRunes Type = &Basic{KTextRunes, "rune view"}
)

var byName = map[string]Type{}

func init() {
	for _, t := range []Type{Bool, I8, I16, I32, I64, I128, Isize, U8, U16, U32, U64, U128, Usize, F32, F64, Rune, String, Utf16, Utf32} {
		byName[t.String()] = t
	}
	byName["utf8"] = String
	byName["byte"] = U8
}

// Lookup busca un tipo primitivo por nombre ("i32", "string"…).
func Lookup(name string) (Type, bool) {
	t, ok := byName[name]
	return t, ok
}

func IsText(t Type) bool {
	if t == nil {
		return false
	}
	if p, ok := t.(*TypeParam); ok {
		return p.Has("UTF")
	}
	return t == String || t == Utf16 || t == Utf32 || t == UTF
}

type TextUnitType struct{ Text Type }

func (t *TextUnitType) Kind() Kind     { return KTextUnit }
func (t *TextUnitType) String() string { return t.Text.String() + ".unit" }

var textUnits = map[Type]*TextUnitType{}

func TextUnit(t Type) Type {
	if _, ok := t.(*TypeParam); ok {
		if textUnits[t] == nil {
			textUnits[t] = &TextUnitType{Text: t}
		}
		return textUnits[t]
	}
	if t == Utf16 {
		return U16
	}
	if t == Utf32 {
		return Rune
	}
	return U8
}

func IsInt(t Type) bool     { return t.Kind() >= KI8 && t.Kind() <= KUsize }
func IsSigned(t Type) bool  { return t.Kind() >= KI8 && t.Kind() <= KIsize }
func IsFloat(t Type) bool   { return t.Kind() == KF32 || t.Kind() == KF64 }
func IsNumeric(t Type) bool { return IsInt(t) || IsFloat(t) }

// IsPrimitive: bool, números o string.
func IsPrimitive(t Type) bool {
	return t.Kind() == KTextUnit || t.Kind() >= KBool && t.Kind() <= KString
}

// IsPrintable: se puede interpolar o imprimir.
func IsPrintable(t Type) bool {
	if o, ok := t.(*Optional); ok {
		return IsPrintable(o.Elem)
	}
	if p, ok := t.(*TypeParam); ok {
		return p.Has("Stringable") || p.Has("UTF")
	}
	if s, ok := t.(*Struct); ok {
		if s.Base != nil {
			s = s.Base
		}
		return s.Protocols["[text]"] != nil
	}
	return IsPrimitive(t) || t == UTF || IsError(t) || t.Kind() == KEnum || t.Kind() == KUnion && t.(*Union).LiteralOnly()
}

// IsCopy indica valores que se pueden usar sin moverlos.
func IsCopy(t Type) bool {
	return isCopy(t, false)
}

func isCopy(t Type, contained bool) bool {
	if u, ok := t.(*Union); ok {
		for _, m := range u.Members {
			if m.Literal == nil && !isCopy(m.Type, true) {
				return false
			}
		}
		return true
	}
	if s, ok := t.(*Struct); ok {
		// Rust's Copy layout is also used by the existing aggregate copy rules.
		return s.Small && (contained || s.EnumData)
	}
	if en, ok := t.(*Enum); ok {
		return !en.Disposable
	}
	return t.Kind() == KTextUnit || t == Bool || t == Rune || IsNumeric(t)
}

// Bits: tamaño de un entero.
func Bits(t Type) uint {
	switch t.Kind() {
	case KI8, KU8:
		return 8
	case KI16, KU16:
		return 16
	case KI32, KU32:
		return 32
	case KI64, KIsize, KU64, KUsize:
		return 64
	case KI128, KU128:
		return 128
	}
	return 0
}

// Struct: nominal, un puntero por declaración.
type Struct struct {
	RustPath, RustPublic string
	Parent               *Struct
	Children             map[string]*Struct
	Interfaces           []*Interface
	CopyGeneric          bool
	EnumData             bool
	IteratorElem         Type
	TypeParams           []*TypeParam
	Base                 *Struct
	Args                 []Type
	Protocols            map[string]*Func
	Module               *Module
	Vis                  string
	Small                bool
	Name                 string
	Fields               []*Field
}

type Field struct {
	CallbackPattern *Function
	Vis             string
	Name            string
	Type            Type
	Fixed           bool // n!: T
	Optional        bool // n?: T
}

func (s *Struct) Kind() Kind { return KStruct }
func (s *Struct) String() string {
	if len(s.Args) == 0 {
		return s.Name
	}
	var args []string
	for _, a := range s.Args {
		args = append(args, a.String())
	}
	return s.Name + "<" + strings.Join(args, ", ") + ">"
}

// FieldByName busca un campo.
func (s *Struct) FieldByName(n string) *Field {
	for _, f := range s.Fields {
		if f.Name == n {
			return f
		}
	}
	return nil
}

// Array: T[] o T[N].
type Array struct {
	Elem Type
	Len  Type // nil para T[]; ArrayLength o un TypeParam numérico para T[N]
}

func (a *Array) Kind() Kind { return KArray }
func (a *Array) String() string {
	length := ""
	if a.Len != nil {
		length = a.Len.String()
	}
	return a.Elem.String() + "[" + length + "]"
}

// Optional: T?.
type Optional struct{ Elem Type }

func (o *Optional) Kind() Kind     { return KOptional }
func (o *Optional) String() string { return o.Elem.String() + "?" }

// Result holds a success value or an error.
type Result struct{ Elem Type }

func (r *Result) Kind() Kind     { return KResult }
func (r *Result) String() string { return "Result<" + r.Elem.String() + ">" }

var results = map[Type]*Result{}

func ResultOf(elem Type) *Result {
	if r := results[elem]; r != nil {
		return r
	}
	r := &Result{Elem: elem}
	results[elem] = r
	return r
}

// ResultPresence keeps the outer optional layer distinct from an optional payload.
func ResultPresence(elem Type) Type {
	if elem.Kind() != KOptional {
		return OptionalOf(elem)
	}
	if o := optionals[elem]; o != nil {
		return o
	}
	o := &Optional{Elem: elem}
	optionals[elem] = o
	return o
}

// Tuple: (A, B) — también el retorno T?, Error?.
type Tuple struct{ Elems []Type }

func (t *Tuple) Kind() Kind { return KTuple }
func (t *Tuple) String() string {
	var parts []string
	for _, e := range t.Elems {
		parts = append(parts, e.String())
	}
	return "(" + strings.Join(parts, ", ") + ")"
}

var (
	arrays    = map[Array]*Array{}
	optionals = map[Type]*Optional{}
	tuples    = map[string]*Tuple{}
)

// ArrayOf devuelve el tipo elem[] internado.
func ArrayOf(elem Type) *Array {
	return FixedArrayOf(elem, nil)
}

func FixedArrayOf(elem, length Type) *Array {
	key := Array{Elem: elem, Len: length}
	if a, ok := arrays[key]; ok {
		return a
	}
	arrays[key] = &key
	return &key
}

// OptionalOf devuelve el tipo elem? internado. T?? es T?.
func OptionalOf(elem Type) Type {
	if elem.Kind() == KOptional {
		return elem
	}
	if o, ok := optionals[elem]; ok {
		return o
	}
	o := &Optional{Elem: elem}
	optionals[elem] = o
	return o
}

// TupleOf devuelve la tupla internada.
func TupleOf(elems ...Type) *Tuple {
	key := ""
	for _, e := range elems {
		if n, ok := e.(ArrayLength); ok {
			key += ",#" + n.String()
		} else {
			key += fmt.Sprintf(",%p", e)
		}
	}
	if t, ok := tuples[key]; ok {
		return t
	}
	t := &Tuple{Elems: append([]Type(nil), elems...)}
	tuples[key] = t
	return t
}

type Program struct {
	Error      *Interface
	Interfaces []*Interface
	Unions     []*Union
	Modules    []*Module
	Structs    []*Struct
	Enums      []*Enum
	Funcs      []*Func
}

type Func struct {
	Label                string
	Unsafe               bool
	ExplicitCleanupOnly  bool // el cuerpo de [dispose] puede esperar
	Bridge               adapter.Bridge
	ReceiverParams       []*TypeParam
	CopyBorrowResult     bool // bodyless signature with multiple possible borrow sources
	BorrowedReturn       bool // the signature requests a borrowed result
	ReturnBorrow         *BorrowResult
	CursorBorrow         *BorrowResult
	ReturnsAwaitableSend bool // returned callback can suspend in a Send future
	ReturnsAwaitable     bool // ABI of a returned function value
	Waits                bool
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

type Var struct {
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

type Block struct {
	Diverges bool // todos los caminos salen del bloque
	Label    string
	Rescue   *Rescue
	Stmts    []Stmt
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
	Target   *Index
	Op       string
	Value    Expr
}

type ExprStmt struct{ X Expr }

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
	Cond   Expr // LoopWhile
	Var    *Var // LoopRange
	Lo, Hi Expr // LoopRange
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
type Clone struct{ X Expr }

// Transfer starts as a move; a later use at a call boundary requests a clone.
type Transfer struct {
	X     Expr
	Clone bool
}

func (e *Transfer) Type() Type { return e.X.Type() }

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
	T     *Array
	Elems []Expr
}
type Index struct {
	X, At Expr
	T     Type
}
type Len struct{ X Expr }
type Push struct{ X, Value Expr }

func (e *ArrayLit) Type() Type { return e.T }
func (e *Index) Type() Type    { return e.T }
func (e *Len) Type() Type      { return Usize }
func (e *Push) Type() Type     { return Void }
func IsOwned(t Type) bool      { return !IsCopy(t) && t != Invalid && t != Void && t != Never }

type FieldRef struct {
	X         Expr
	Field     *Field
	Take      bool // this use moves the field
	NeedsSlot bool // this field lies under a destructor
}

func (e *FieldRef) Type() Type { return e.Field.Type }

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
type Group struct {
	Names []string
	Types []Type
}

func (g *Group) Kind() Kind { return KGroup }
func (g *Group) String() string {
	var fields []string
	for i, n := range g.Names {
		fields = append(fields, n+": "+g.Types[i].String())
	}
	return "{" + strings.Join(fields, ", ") + "}"
}

var groups = map[string]*Group{}

func GroupOf(names []string, types []Type) *Group {
	key := ""
	for i, n := range names {
		key += fmt.Sprintf("%s:%p;", n, types[i])
	}
	if g := groups[key]; g != nil {
		return g
	}
	g := &Group{Names: append([]string(nil), names...), Types: append([]Type(nil), types...)}
	groups[key] = g
	return g
}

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

func (*Sequence) isStmt() {}

type Enum struct {
	Module     *Module
	Vis        string
	Name       string
	Cases      []*EnumCase
	ValueType  Type
	Disposable bool
}
type EnumCase struct {
	Enum  *Enum
	Name  string
	Value Expr
}

func (t *Enum) Kind() Kind     { return KEnum }
func (t *Enum) String() string { return t.Name }
func (t *Enum) Case(name string) *EnumCase {
	for _, c := range t.Cases {
		if c.Name == name {
			return c
		}
	}
	return nil
}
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
	Binding *Var
	Members []int
	Keys    []Expr
	Else    bool
	Body    *Block
}

func (e *Switch) Type() Type { return e.T }
func (*Switch) isStmt()      {}

// Declaration conserva la identidad de un nombre importado, cualquiera sea su clase.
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

// Rescue recibe la limitación detenida como error.
type Rescue struct {
	Error *Var
	Body  *Block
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
	X    Expr
	Bind *Var
	Body Expr
	Mode string
}

func (e *OptionalCall) Type() Type {
	if t := e.Body.Type(); t == Void {
		return Void
	}
	return OptionalOf(e.Body.Type())
}

type Defer struct {
	Inputs   []*Let
	Target   string
	Body     *Block
	Captures []*Var
	Moves    []*Var
}

func (*Defer) isStmt() {}

// TypeParam conserva un contrato mínimo independiente de las interfaces declaradas.
type TypeParam struct {
	Name        string
	Numeric     bool
	Constraints []Constraint
}
type Constraint struct {
	Interface *Interface
	Name      string
	Elem      Type
}

func (t *TypeParam) Kind() Kind     { return KTypeParam }
func (t *TypeParam) String() string { return t.Name }
func (t *TypeParam) Has(name string) bool {
	for _, c := range t.Constraints {
		if c.Interface == nil && (c.Name == name || name == "Equatable" && c.Name == "Ordered") {
			return true
		}
	}
	return false
}

type Iterator struct {
	Elem      Type
	Iterable  bool
	Traversal bool // cursor without a Zerulean next method
}

func (t *Iterator) Kind() Kind { return KIterator }
func (t *Iterator) String() string {
	if t.Traversal {
		return "recorrido de " + t.Elem.String()
	}
	n := "Iterator"
	if t.Iterable {
		n = "Iterable"
	}
	return n + "<" + t.Elem.String() + ">"
}

var iterators = map[string]*Iterator{}

func IteratorOf(elem Type, iterable bool) *Iterator {
	return iteratorOf(elem, iterable, false)
}

func TraversalOf(elem Type) *Iterator {
	return iteratorOf(elem, false, true)
}

func iteratorOf(elem Type, iterable, traversal bool) *Iterator {
	k := fmt.Sprintf("%p/%t/%t", elem, iterable, traversal)
	if t := iterators[k]; t != nil {
		return t
	}
	t := &Iterator{Elem: elem, Iterable: iterable, Traversal: traversal}
	iterators[k] = t
	return t
}

var instances = map[string]*Struct{}

func Instantiate(base *Struct, args []Type) *Struct {
	if len(args) == 0 {
		return base
	}
	key := fmt.Sprintf("%p", base)
	for _, a := range args {
		key += fmt.Sprintf("/%p", a)
	}
	if s := instances[key]; s != nil {
		return s
	}
	st := &Struct{Name: base.Name, Vis: base.Vis, Module: base.Module, Base: base, Args: append([]Type(nil), args...), Protocols: base.Protocols, Interfaces: base.Interfaces, Parent: base.Parent, Children: base.Children}
	instances[key] = st
	sub := map[*TypeParam]Type{}
	for i, p := range base.TypeParams {
		if i < len(args) {
			sub[p] = args[i]
		}
	}
	for _, f := range base.Fields {
		nf := *f
		nf.Type = Substitute(f.Type, sub)
		if ft, ok := f.Type.(*Function); ok {
			nf.CallbackPattern = ft
		}
		st.Fields = append(st.Fields, &nf)
	}
	st.Small = instanceSmall(st)
	st.IteratorElem = SubstituteMaybe(base.IteratorElem, sub)
	return st
}
func Substitute(t Type, sub map[*TypeParam]Type) Type {
	switch t := t.(type) {
	case *TextUnitType:
		return TextUnit(Substitute(t.Text, sub))
	case *Function:
		ps := make([]*Var, len(t.Params))
		for i, p := range t.Params {
			q := *p
			q.Type = Substitute(p.Type, sub)
			ps[i] = &q
		}
		return FunctionWithResult(ps, Substitute(t.Ret, sub), t.Mode, t.BorrowedReturn)
	case *TypeParam:
		if a := sub[t]; a != nil {
			return a
		}
	case *Yield:
		return YieldOf(Substitute(t.Elem, sub))
	case *Async:
		return AsyncOf(Substitute(t.Elem, sub))
	case *Result:
		return ResultOf(Substitute(t.Elem, sub))
	case *Ref:
		return RefOf(Substitute(t.Elem, sub), t.Auto)
	case *Array:
		return FixedArrayOf(Substitute(t.Elem, sub), Substitute(t.Len, sub))
	case *Optional:
		return OptionalOf(Substitute(t.Elem, sub))
	case *Tuple:
		var ts []Type
		for _, e := range t.Elems {
			ts = append(ts, Substitute(e, sub))
		}
		return TupleOf(ts...)
	case *Group:
		var ts []Type
		for _, e := range t.Types {
			ts = append(ts, Substitute(e, sub))
		}
		return GroupOf(t.Names, ts)
	case *Iterator:
		return iteratorOf(Substitute(t.Elem, sub), t.Iterable, t.Traversal)
	case *Struct:
		base, args := t.Base, t.Args
		if base == nil {
			base = t
			for _, p := range t.TypeParams {
				args = append(args, p)
			}
		}
		if len(args) > 0 {
			var ts []Type
			for _, a := range args {
				ts = append(ts, Substitute(a, sub))
			}
			return Instantiate(base, ts)
		}
	}
	return t
}

type IteratorValue struct {
	X Expr
	T *Iterator
}

func (e *IteratorValue) Type() Type { return e.T }

// RefreshInstances completa las instancias nombradas antes de conocer todos los campos.
func RefreshInstances() {
	for pass := 0; pass <= len(instances); pass++ {
		for _, st := range instances {
			base := st.Base
			sub := map[*TypeParam]Type{}
			for i, p := range base.TypeParams {
				sub[p] = st.Args[i]
			}
			fields := []*Field{}
			for _, f := range base.Fields {
				nf := *f
				nf.Type = Substitute(f.Type, sub)
				if ft, ok := f.Type.(*Function); ok {
					nf.CallbackPattern = ft
				}
				fields = append(fields, &nf)
			}
			st.Fields = fields
			st.Small = instanceSmall(st)
			st.Protocols = base.Protocols
			st.Interfaces = base.Interfaces
			st.IteratorElem = SubstituteMaybe(base.IteratorElem, sub)
		}
	}
}

func SubstituteMaybe(t Type, sub map[*TypeParam]Type) Type {
	if t == nil {
		return nil
	}
	return Substitute(t, sub)
}

func instanceSmall(st *Struct) bool {
	if st.Base == nil {
		return st.Small
	}
	if st.Base.Protocols["[dispose]"] != nil {
		return false
	}
	var small func(Type) bool
	small = func(t Type) bool {
		if o, ok := t.(*Optional); ok {
			return small(o.Elem)
		}
		return IsPrimitive(t) && !IsText(t) || t.Kind() == KEnum && IsCopy(t)
	}
	for _, f := range st.Fields {
		if !small(f.Type) {
			return false
		}
	}
	return true
}

// Function es una firma internada. Mode indica lectura, exclusivo o una sola entrega.
type Function struct {
	CopyBorrowResult bool
	BorrowedReturn   bool
	ReturnBorrow     *BorrowResult
	Params           []*Var
	Ret              Type
	Mode             string
}

func (*Function) Kind() Kind { return KFunction }
func (t *Function) String() string {
	var ps []string
	for _, p := range t.Params {
		ps = append(ps, p.Mode+p.Type.String())
	}
	mark := ""
	if t.BorrowedReturn {
		mark = "&"
	}
	return t.Mode + "(" + strings.Join(ps, ", ") + ") => " + mark + t.Ret.String()
}

var functions = map[string]*Function{}

func FunctionOf(params []*Var, ret Type, mode string) *Function {
	return FunctionWithResult(params, ret, mode, false)
}

func FunctionWithResult(params []*Var, ret Type, mode string, borrowed bool) *Function {
	key := fmt.Sprintf("%s/%p/%t", mode, ret, borrowed)
	for _, p := range params {
		mode := p.Mode
		if IsPrimitive(p.Type) && !IsText(p.Type) {
			mode = ""
		}
		key += fmt.Sprintf("/%s:%p:%t:%s", mode, p.Type, p.Variadic, p.VariadicMode)
	}
	if t := functions[key]; t != nil {
		return t
	}
	ps := make([]*Var, len(params))
	for i, p := range params {
		q := &Var{Type: p.Type, Mode: p.Mode, Param: true, Variadic: p.Variadic, VariadicMode: p.VariadicMode}
		if IsPrimitive(p.Type) && !IsText(p.Type) {
			q.Mode = ""
		}
		_, q.Generic = p.Type.(*TypeParam)
		ps[i] = q
	}
	t := &Function{Params: ps, Ret: ret, Mode: mode, BorrowedReturn: borrowed}
	if borrowed {
		t.ReturnBorrow, t.CopyBorrowResult = SignatureBorrow(nil, ps)
	}
	functions[key] = t
	return t
}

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
	AwaitableSend bool
	Waits         bool
	Checked       bool
	Mode          string
	Fun           Expr
	Args          []Expr
	T             *Function
}

func (e *Invoke) Type() Type { return e.T.Ret }

// ContainsRustType identifies values whose concrete type or ownership traits
// may depend on generic arguments that only rustc knows.
func ContainsRustType(t Type) bool {
	switch t := t.(type) {
	case *Struct:
		return t.RustPath != ""
	case *Array:
		return ContainsRustType(t.Elem)
	case *Optional:
		return ContainsRustType(t.Elem)
	case *Result:
		return ContainsRustType(t.Elem)
	case *Tuple:
		for _, elem := range t.Elems {
			if ContainsRustType(elem) {
				return true
			}
		}
	}
	return false
}

// IsCloneable excluye funciones: la firma no promete una copia de sus capturas.
func IsCloneable(t Type) bool {
	seen := map[Type]bool{}
	var check func(Type) bool
	check = func(t Type) bool {
		if seen[t] {
			return true
		}
		seen[t] = true
		switch t := t.(type) {
		case *Yield:
			return false
		case *Result:
			return !ContainsRustType(t.Elem)
		case *Function:
			return false
		case *Array:
			return check(t.Elem)
		case *Optional:
			return check(t.Elem)
		case *Struct:
			if t.RustPath != "" {
				return false
			}
			for _, f := range t.Fields {
				if !check(f.Type) {
					return false
				}
			}
		case *Tuple:
			for _, e := range t.Elems {
				if !check(e) {
					return false
				}
			}
		case *Group:
			for _, e := range t.Types {
				if !check(e) {
					return false
				}
			}
		case *Union:
			for _, m := range t.Members {
				if !check(m.Type) {
					return false
				}
			}
		}
		return true
	}
	return check(t)
}

// Coalesce evaluates Y only when X is absent.
type Coalesce struct {
	X, Y Expr
	T    Type
}

func (e *Coalesce) Type() Type { return e.T }

// Slice is a read-only view of the source. Missing bounds mean its start/end.
type Slice struct {
	X, Lo, Hi Expr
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
