// Representación de tipos: Kind, tipos concretos, predicados y utilidades.
package ir

import (
	"strings"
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
	KYield
	KResult
	KArrayLength
	KTime
	KPointer
	KOwner
	KUninit
	KExclusive
	KLockToken
	KLockKeys
	KLockKey
	KActiveLock
	KLockOptions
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
	Void      Type = &Basic{KVoid, "void"}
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
		return p.Has("Textable") || p.Has("UTF")
	}
	if s, ok := t.(*Struct); ok {
		if s.Base != nil {
			s = s.Base
		}
		return s.Protocols["[text]"] != nil
	}
	return IsPrimitive(t) || t == UTF || t == DateTime || IsError(t) || t.Kind() == KEnum || t.Kind() == KUnion && t.(*Union).LiteralOnly()
}

// IsCopy indica valores que se pueden usar sin moverlos.
func IsCopy(t Type) bool { return isCopy(t, false) }

// Un caso se puede repetir aunque su enum no admita Copy en Rust.
func CopiesAutomatically(t Type) bool { return isCopy(t, true) }

func NeedsCaseCopy(t Type) bool {
	return (t.Kind() == KEnum || t.Kind() == KUnion) && !IsCopy(t) && CopiesAutomatically(t)
}

func isCopy(t Type, cases bool) bool {
	if u, ok := t.(*Union); ok {
		for _, m := range u.Members {
			if m.Literal != nil || IsNumeric(m.Type) || m.Type == Bool || m.Type == Rune {
				continue
			}
			if m.Type.Kind() != KEnum || !isCopy(m.Type, cases) {
				return false
			}
		}
		return true
	}
	if s, ok := t.(*Struct); ok {
		return s.Small && s.EnumData
	}
	if en, ok := t.(*Enum); ok {
		return cases || !en.Disposable && en.CloneMethod == nil
	}
	return IsLockToken(t) || t.Kind() == KTextUnit || t == Bool || t == Rune || IsNumeric(t)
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

// StructAttrs contiene las marcas validadas de una declaración de struct.
type StructAttrs struct {
	LayoutC      bool
	SingleThread bool
}

// Struct: nominal, un puntero por declaración.
type Struct struct {
	COpaque              bool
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
	Attrs                StructAttrs
	Name                 string
	Fields               []*Field
}

type Field struct {
	Awaitable       bool
	AwaitableSend   bool
	CallbackPattern *Function
	Vis             string
	Name            string
	Type            Type
	Fixed           bool // n!: T
	Optional        bool // n?: T
}

func (s *Struct) Kind() Kind { return KStruct }
func (s *Struct) String() string {
	if IsCollectionView(s) {
		return "iteration over " + CollectionElement(s).String()
	}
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

type Enum struct {
	CloneMethod *Func
	Module      *Module
	Vis         string
	Name        string
	Cases       []*EnumCase
	ValueType   Type
	Disposable  bool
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

// TypeParam conserva un contrato mínimo independiente de las interfaces declaradas.
type TypeParam struct {
	StringMethod *Func // [text] del límite Textable
	Name         string
	Numeric      bool
	Constraints  []Constraint
}
type Constraint struct {
	Interface *Interface
	List      *TypeList
	Name      string
	Elem      Type
}

func (t *TypeParam) Kind() Kind     { return KTypeParam }
func (t *TypeParam) String() string { return t.Name }
func (t *TypeParam) Has(name string) bool {
	for _, c := range t.Constraints {
		if c.Interface == nil && c.List == nil && (c.Name == name || name == "Equatable" && (c.Name == "Ordered" || c.Name == "Hashable")) {
			return true
		}
	}
	return TypeListSupports(t.ListMembers(), name)
}

type Iterator struct {
	Elem      Type
	Iterable  bool
	Traversal bool // cursor without a Zerulean next method
}

func (t *Iterator) Kind() Kind { return KIterator }
func (t *Iterator) String() string {
	if t.Traversal {
		return "iteration over " + t.Elem.String()
	}
	n := "Iterator"
	if t.Iterable {
		n = "Iterable"
	}
	return n + "<" + t.Elem.String() + ">"
}

// Function es una firma internada. Mode indica lectura, exclusivo o una sola entrega.
type Function struct {
	CursorBorrow     *BorrowResult
	MemoryBorrow     *BorrowResult
	LendsCapture     bool // el origen -1 es el entorno de esta función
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
		if IsKeyType(t) || t == ActiveLock || t == LockOptionsType {
			return false
		}
		if seen[t] {
			return true
		}
		seen[t] = true
		switch t := t.(type) {
		case *Interface:
			return !IsMemoryInterface(t)
		case *Yield, *Owner, *Uninit, *Exclusive:
			return false
		case *Result:
			return !ContainsRustType(t.Elem) && check(t.Elem)
		case *Function:
			return false
		case *Array:
			return check(t.Elem)
		case *Optional:
			return check(t.Elem)
		case *Struct:
			if IsCollection(t) {
				return check(CollectionElement(t))
			}
			if IsCollectionView(t) {
				return false
			}
			if IsHandleType(t) || CloneProtocol(t) != nil {
				return true
			}
			if IsAtomic(t) || t.RustPath != "" {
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

// References own a handle, so scanning the owned fields stops at a ref.
func ContainsOwned(t Type, matches func(Type) bool) bool {
	return containsOwned(t, matches, false)
}

func containsOwned(t Type, matches func(Type) bool, cloning bool) bool {
	seen := map[Type]bool{}
	var visit func(Type) bool
	visit = func(t Type) bool {
		if t == nil || seen[t] {
			return false
		}
		seen[t] = true
		if matches(t) {
			return true
		}
		if IsHandleType(t) || cloning && CloneProtocol(t) != nil {
			return false
		}
		switch t := t.(type) {
		case *Owner:
			return visit(t.Elem)
		case *Array:
			return visit(t.Elem)
		case *Result:
			return visit(t.Elem)
		case *Optional:
			return visit(t.Elem)
		case *Struct:
			if IsCollection(t) {
				return visit(CollectionElement(t))
			}
			for _, f := range t.Fields {
				if visit(f.Type) {
					return true
				}
			}
		case *Tuple:
			for _, e := range t.Elems {
				if visit(e) {
					return true
				}
			}
		case *Group:
			for _, e := range t.Types {
				if visit(e) {
					return true
				}
			}
		case *Union:
			for _, m := range t.Members {
				if visit(m.Type) {
					return true
				}
			}
		}
		return false
	}
	return visit(t)
}

// RunsDispose dice si soltar un valor de este tipo corre algún [dispose].
func RunsDispose(t Type) bool {
	return ContainsOwned(t, func(t Type) bool {
		st, ok := t.(*Struct)
		if !ok {
			return false
		}
		if st.Base != nil {
			st = st.Base
		}
		return st.Protocols["[dispose]"] != nil
	})
}
