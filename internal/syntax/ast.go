package syntax

// File es un archivo .zr.
type ConstDecl struct {
	Pos       Pos
	Name, Vis string
	Value     Expr
}

type File struct {
	Package    string // Identidad del paquete asignada por el driver.
	Constants  []*ConstDecl
	Interfaces []*InterfaceDecl
	Types      []*TypeDecl
	Path       string
	Imports    []*ImportDecl
	Funcs      []*FuncDecl
	Structs    []*StructDecl
	Enums      []*EnumDecl
}

type TypeParam struct {
	Pos         Pos
	Name        string
	Constraints []*TypeExpr
}

type ImportDecl struct {
	Extend bool
	Pos    Pos
	Path   string
	Names  []ImportName
	Target *File
}

type ImportName struct {
	Pos         Pos
	Name, Alias string
}

type InterfaceDecl struct {
	Vis      string
	Pos      Pos
	Name     string
	Explicit bool
	Methods  []*FuncDecl
}

type StructDecl struct {
	Interfaces []*TypeExpr
	TypeParams []*TypeParam
	Vis        string
	Pos        Pos
	Name       string
	Fields     []*FieldDecl
}

type FieldDecl struct {
	Anonymous       *StructDecl
	Vis             string
	Pos             Pos
	Name            string
	Type            *TypeExpr
	Fixed, Optional bool
}

type FuncDecl struct {
	TypeParams     []*TypeParam
	ReceiverParams []*TypeParam
	ReceiverArgs   []*TypeExpr
	Protocol       bool
	Receiver       string
	ReceiverMark   string
	Associated     bool
	Pos            Pos
	Vis            string // "", "pub", "prv", "loc", "itn"
	Name           string
	Params         []*Param
	Ret            *TypeExpr // nil = no devuelve nada
	Body           *Block
}

type TypeDecl struct {
	Vis  string
	Pos  Pos
	Name string
	Type *TypeExpr
}

type Param struct {
	Variadic bool
	Optional bool
	Default  Expr
	Pos      Pos
	Name     string
	Type     *TypeExpr
}

// TypeExpr: [&|*]Tipo con sufijos [] y ?.
type TypeExpr struct {
	Ref      *TypeExpr
	Function bool
	Params   []*Param
	Ret      *TypeExpr
	Union    []*TypeExpr
	Literal  Expr
	Args     []*TypeExpr
	Fields   []*Param // nil para tipos que no son grupos
	Group    bool
	Pos      Pos
	Mark     string // "", "&", "*"
	Name     string
	Elem     *TypeExpr // T[]
	Optional bool
	Elems    []*TypeExpr // retorno múltiple
}

type Block struct {
	Arrow  bool
	Label  string
	Rescue *Rescue
	Pos    Pos
	Stmts  []Stmt
	End    Pos
}

type Stmt interface{ stmtPos() Pos }

// DeclStmt: x := v · x: T = v · x! := v · x!: T = v
type DeclStmt struct {
	Pos   Pos
	Name  string
	Fixed bool
	Type  *TypeExpr
	Value Expr
}

// AssignStmt: x = v · x += v …
type AssignStmt struct {
	Pos    Pos
	Target Expr
	Op     Kind // ASSIGN, ADD_ASSIGN…
	Value  Expr
}

type ExprStmt struct {
	Pos Pos
	X   Expr
}

type ReturnStmt struct {
	Composed bool
	Label    string
	Function bool
	Pos      Pos
	Value    Expr // nil si no hay
}

type IfStmt struct {
	Type   *TypeExpr
	Rescue *Rescue
	Label  string
	Pos    Pos
	Cond   Expr
	Then   *Block
	Else   Stmt // nil, *Block o *IfStmt (elif)
}

type ForKind int

const (
	ForInfinite ForKind = iota // for { }
	ForCond                    // for x > 0 { }
	ForIn                      // for v in xs { } · for i, v in xs { }
)

type ForStmt struct {
	Type  *TypeExpr
	Pos   Pos
	Label string
	Kind  ForKind
	Cond  Expr
	Key   string // for i, v in: i
	Value string // for v in: v
	Iter  Expr
	Body  *Block
}

// BranchStmt: break / continue, con #etiqueta opcional.
type BranchStmt struct {
	Pos   Pos
	Tok   Kind
	Label string
}

func (s *DeclStmt) stmtPos() Pos   { return s.Pos }
func (s *AssignStmt) stmtPos() Pos { return s.Pos }
func (s *ExprStmt) stmtPos() Pos   { return s.Pos }
func (s *ReturnStmt) stmtPos() Pos { return s.Pos }
func (s *IfStmt) stmtPos() Pos     { return s.Pos }
func (s *ForStmt) stmtPos() Pos    { return s.Pos }
func (s *BranchStmt) stmtPos() Pos { return s.Pos }
func (s *Block) stmtPos() Pos      { return s.Pos }

type Expr interface{ ExprPos() Pos }

type Ident struct {
	Pos  Pos
	Name string
}

type IntLit struct {
	Pos    Pos
	Text   string
	Suffix string
}

type FloatLit struct {
	Pos    Pos
	Text   string
	Suffix string
}

type BoolLit struct {
	Pos   Pos
	Value bool
}

type NilLit struct{ Pos Pos }

type RuneLit struct {
	Pos   Pos
	Value string
}

func (e *RuneLit) ExprPos() Pos { return e.Pos }

// StringLit: partes literales y expresiones interpoladas ("hola {name}").
type StringLit struct {
	Pos   Pos
	Parts []StrPart
}

type StrPart struct {
	Lit  string // si Expr == nil
	Expr Expr
}

type Binary struct {
	Pos  Pos
	Op   Kind
	X, Y Expr
}

type Unary struct {
	Pos Pos
	Op  Kind // SUB, NOT
	X   Expr
}

type CloneExpr struct {
	Pos Pos
	X   Expr
}

type TypeApply struct {
	Pos  Pos
	X    Expr
	Args []*TypeExpr
}

func (e *TypeApply) ExprPos() Pos { return e.Pos }

// Spread is accepted in argument lists; the receiving operation validates it.
type Spread struct {
	Pos Pos
	X   Expr
}

func (e *Spread) ExprPos() Pos { return e.Pos }

// ArrayType names a suffix array in an associated constructor expression.
type ArrayType struct {
	Pos  Pos
	Elem Expr
}

func (e *ArrayType) ExprPos() Pos { return e.Pos }

type Call struct {
	Pos  Pos
	Fun  Expr
	Args []Expr
}

type StructLit struct {
	TypeArgs []*TypeExpr
	Pos      Pos
	Name     string
	Fields   []FieldValue
}

type FieldValue struct {
	Pos   Pos
	Name  string
	Value Expr
}

type Selector struct {
	Optional   bool
	Protocol   bool
	Associated bool
	Pos        Pos
	X          Expr
	Name       string
}

type ArrayLit struct {
	Pos   Pos
	Elems []Expr
}

type Index struct {
	More  []Expr
	Pos   Pos
	X, At Expr
}

type Paren struct {
	Pos Pos
	X   Expr
}

// Ternary: c ? a : b
type Ternary struct {
	Pos        Pos
	Cond, A, B Expr
}

// RangeExpr: a..b · a..=b
type RangeExpr struct {
	Pos    Pos
	Lo, Hi Expr
	Incl   bool
}

func (e *Ident) ExprPos() Pos     { return e.Pos }
func (e *IntLit) ExprPos() Pos    { return e.Pos }
func (e *FloatLit) ExprPos() Pos  { return e.Pos }
func (e *BoolLit) ExprPos() Pos   { return e.Pos }
func (e *NilLit) ExprPos() Pos    { return e.Pos }
func (e *StringLit) ExprPos() Pos { return e.Pos }
func (e *Binary) ExprPos() Pos    { return e.Pos }
func (e *Unary) ExprPos() Pos     { return e.Pos }
func (e *CloneExpr) ExprPos() Pos { return e.Pos }
func (e *Call) ExprPos() Pos      { return e.Pos }
func (e *Selector) ExprPos() Pos  { return e.Pos }
func (e *Paren) ExprPos() Pos     { return e.Pos }
func (e *Ternary) ExprPos() Pos   { return e.Pos }
func (e *RangeExpr) ExprPos() Pos { return e.Pos }

// MultiStmt desarma un retorno múltiple, declarando o asignando variables.
type TuplePattern struct {
	Name  Token
	Elems []*TuplePattern
}

type MultiStmt struct {
	Patterns []*TuplePattern
	Group    bool
	Pos      Pos
	Names    []Token
	Define   bool
	Value    Expr
}

func (s *MultiStmt) stmtPos() Pos { return s.Pos }

// TupleExpr is a positional tuple value.
type TupleExpr struct {
	Pos   Pos
	Elems []Expr
}

func (e *TupleExpr) ExprPos() Pos { return e.Pos }
func (e *ArrayLit) ExprPos() Pos  { return e.Pos }
func (e *Index) ExprPos() Pos     { return e.Pos }
func (e *StructLit) ExprPos() Pos { return e.Pos }

// GroupLit solo reúne nombres durante compilación.
type GroupLit struct {
	Pos    Pos
	Fields []FieldValue
}

func (e *GroupLit) ExprPos() Pos { return e.Pos }

type BlockExpr struct {
	Pos  Pos
	Body *Block
}

func (e *BlockExpr) ExprPos() Pos { return e.Pos }

// EnumDecl es una tabla nominal de constantes.
type EnumDecl struct {
	Vis    string
	Pos    Pos
	Name   string
	Fields []*FieldDecl
	Cases  []*EnumCaseDecl
}
type EnumCaseDecl struct {
	Pos   Pos
	Name  string
	Value Expr
}
type SwitchExpr struct {
	Type     *TypeExpr
	Label    string
	Rescue   *Rescue
	Pos      Pos
	Subject  Expr
	Branches []*SwitchBranch
}
type SwitchBranch struct {
	Binding   string
	MatchType *TypeExpr
	Pos       Pos
	Keys      []Expr
	Else      bool
	Value     Expr
	Body      *Block
}

func (e *SwitchExpr) ExprPos() Pos { return e.Pos }
func (e *SwitchExpr) stmtPos() Pos { return e.Pos }

// BraceValue conserva el literal ambiguo de un retorno hasta conocer el tipo esperado.
type BraceValue struct {
	Loose bool
	Pos   Pos
	Group *GroupLit
}

func (e *BraceValue) ExprPos() Pos { return e.Pos }

// Rescue maneja una limitación al salir de un bloque.
type Rescue struct {
	Pos  Pos
	Name string
	Body *Block
}
type RaiseExpr struct {
	Pos Pos
	X   Expr
}

func (e *RaiseExpr) ExprPos() Pos { return e.Pos }

type CheckedExpr struct {
	Type  *TypeExpr
	Call  *Call
	Pos   Pos
	Label string
	Body  *Block
}

func (e *CheckedExpr) ExprPos() Pos { return e.Pos }

type IfExpr struct {
	Pos Pos
	If  *IfStmt
}

func (e *IfExpr) ExprPos() Pos { return e.Pos }

type DeferStmt struct {
	Call     *Call
	Rescue   *Rescue
	Pos      Pos
	Label    string
	Function bool
	Body     *Block
}

func (s *DeferStmt) stmtPos() Pos { return s.Pos }

type AsExpr struct {
	Pos    Pos
	X      Expr
	Target *TypeExpr
}

func (e *AsExpr) ExprPos() Pos { return e.Pos }

// TaskExpr launches a separate return scope. Options follow the common block anatomy.
type TaskExpr struct {
	Type    *TypeExpr
	Value   Expr
	Call    *Call
	Target  Stmt
	Rescue  *Rescue
	Pos     Pos
	Thread  bool
	Label   string
	Options Expr
	Body    *Block
}

func (e *TaskExpr) ExprPos() Pos { return e.Pos }

// Arrow es una función anónima; un cuerpo de expresión devuelve su valor.
type Arrow struct {
	Pos    Pos
	Params []*Param
	Ret    *TypeExpr
	Body   *Block
	Value  Expr
}

func (e *Arrow) ExprPos() Pos { return e.Pos }

// YieldStmt suspends the containing lazy iterator with one element.
type YieldStmt struct {
	Pos   Pos
	Value Expr
}

func (s *YieldStmt) stmtPos() Pos { return s.Pos }

type ForExpr struct {
	Pos Pos
	For *ForStmt
}

func (e *ForExpr) ExprPos() Pos { return e.Pos }

// StatementPos exposes a statement location to source-map producers.
func StatementPos(s Stmt) Pos { return s.stmtPos() }
