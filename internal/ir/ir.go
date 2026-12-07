// Package ir es la IR propia de zerulean: lo que produce el frontend y lo único que ve el
// backend. No sabe nada de Rust.
package ir

// Type: por ahora solo primitivos. Crecerá a structs, opcionales, genéricos…
type Type int

const (
	Invalid Type = iota
	Void
	Never
	Bool
	I8
	I16
	I32
	I64
	U8
	U16
	U32
	U64
	F32
	F64
	String
)

var typeNames = map[Type]string{
	Invalid: "?", Void: "nada", Never: "never", Bool: "bool",
	I8: "i8", I16: "i16", I32: "i32", I64: "i64",
	U8: "u8", U16: "u16", U32: "u32", U64: "u64",
	F32: "f32", F64: "f64", String: "string",
}

func (t Type) String() string { return typeNames[t] }

var byName = map[string]Type{}

func init() {
	for t, n := range typeNames {
		if t >= Bool {
			byName[n] = t
		}
	}
}

// Lookup busca un tipo por nombre ("i32", "string"…).
func Lookup(name string) (Type, bool) { t, ok := byName[name]; return t, ok }

func (t Type) IsInt() bool       { return t >= I8 && t <= U64 }
func (t Type) IsSigned() bool    { return t >= I8 && t <= I64 }
func (t Type) IsFloat() bool     { return t == F32 || t == F64 }
func (t Type) IsNumeric() bool   { return t.IsInt() || t.IsFloat() }
func (t Type) IsPrintable() bool { return t >= Bool }

type Program struct {
	Funcs []*Func
}

type Func struct {
	Name   string
	Params []*Var
	Ret    Type // Void si no devuelve
	Body   *Block
}

type Var struct {
	Name       string
	Type       Type
	Param      bool // parámetro: préstamo (vista)
	Reassigned bool // se le asigna después de declararla
}

type Block struct {
	Stmts []Stmt
}

type Stmt interface{ isStmt() }

type Let struct {
	Var   *Var
	Value Expr
}

type Assign struct {
	Var   *Var
	Op    string // "=", "+=", …
	Value Expr
}

type ExprStmt struct{ X Expr }

type Return struct{ Value Expr } // Value nil = sin valor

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
)

type Loop struct {
	Label  string
	Kind   LoopKind
	Cond   Expr // LoopWhile
	Var    *Var // LoopRange
	Lo, Hi Expr // LoopRange
	Incl   bool
	Body   *Block
}

type Break struct{ Label string }
type Continue struct{ Label string }

// Print: stdo.line / stdo.write / stde.line / stde.write.
type Print struct {
	Stderr  bool
	Newline bool
	Arg     Expr // nil = solo salto de línea
}

func (*Let) isStmt()      {}
func (*Assign) isStmt()   {}
func (*ExprStmt) isStmt() {}
func (*Return) isStmt()   {}
func (*If) isStmt()       {}
func (*Loop) isStmt()     {}
func (*Break) isStmt()    {}
func (*Continue) isStmt() {}
func (*Print) isStmt()    {}
func (*Block) isStmt()    {}

type Expr interface{ Type() Type }

// Const: literal numérico o bool. Text son los dígitos tal como se escribieron
// (sin sufijo). FromInt: entero usado donde se esperaba decimal (x: f64 = 1).
type Const struct {
	T       Type
	Text    string
	FromInt bool
}

// Str: literal de string sin interpolación (vista que vive todo el programa).
type Str struct{ Value string }

// Interp: "hola {name}". Partes literales (Expr nil) o expresiones.
type Interp struct{ Parts []Part }

type Part struct {
	Lit  string
	Expr Expr
}

type VarRef struct{ Var *Var }

type Binary struct {
	Op   string // "+", "==", "&&", …
	X, Y Expr
	T    Type
}

type Unary struct {
	Op string // "-", "!"
	X  Expr
}

type Call struct {
	Func *Func
	Args []Expr
}

// Cond: c ? a : b
type Cond struct {
	C, A, B Expr
}

// Clone: copia desvinculada.
type Clone struct{ X Expr }

func (e *Const) Type() Type  { return e.T }
func (e *Str) Type() Type    { return String }
func (e *Interp) Type() Type { return String }
func (e *VarRef) Type() Type { return e.Var.Type }
func (e *Binary) Type() Type { return e.T }
func (e *Unary) Type() Type  { return e.X.Type() }
func (e *Call) Type() Type   { return e.Func.Ret }
func (e *Cond) Type() Type   { return e.A.Type() }
func (e *Clone) Type() Type  { return e.X.Type() }
