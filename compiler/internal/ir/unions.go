package ir

import "strings"

// Union members carry either a full type or one literal of that type.
type UnionMember struct {
	Type    Type
	Literal Expr
}
type Union struct {
	Name     string
	Module   *Module
	Members  []UnionMember
	TypeList *TypeList
}

// TypeList is the exact set of types admitted by a named union constraint.
type TypeList struct {
	Name    string
	Module  *Module
	Members []Type
	Methods []*TypeListMethod
}

type TypeListMethod struct {
	Numeric         bool // operación interna de zr:math
	Signature       *Func
	Implementations []*Func // aligned with the members of the list
}

// Cada programa conserva sus propias firmas de métodos de Integer.
func IntegerList() *TypeList {
	return &TypeList{Name: "Integer", Members: []Type{I8, I16, I32, I64, Isize, U8, U16, U32, U64, Usize}}
}

func (l *TypeList) Contains(t Type) bool {
	for _, member := range l.Members {
		if member == t {
			return true
		}
	}
	return false
}

func (l *TypeList) Admits(t Type) bool {
	if param, ok := t.(*TypeParam); ok {
		members := param.ListMembers()
		if members == nil {
			return false
		}
		for _, member := range members {
			if !l.Contains(member) {
				return false
			}
		}
		return true
	}
	return l.Contains(t)
}

// ListMembers is nil when the parameter has no list constraint.
func (t *TypeParam) ListMembers() []Type {
	var members []Type
	for _, c := range t.Constraints {
		if c.List == nil {
			continue
		}
		if members == nil {
			members = append([]Type{}, c.List.Members...)
			continue
		}
		kept := members[:0]
		for _, member := range members {
			if c.List.Contains(member) {
				kept = append(kept, member)
			}
		}
		members = kept
	}
	return members
}

func TypeListSupports(members []Type, name string) bool {
	if len(members) == 0 {
		return false
	}
	for _, t := range members {
		switch name {
		case "Ordered":
			if !IsBuiltinOrdered(t) {
				return false
			}
		case "Hashable":
			if !IsInt(t) && t != Bool && t != Rune && t.Kind() != KString {
				return false
			}
		case "Equatable", "Textable":
			if !IsPrimitive(t) || IsText(t) && t != String {
				return false
			}
		default:
			return false
		}
	}
	return true
}

func (*Union) Kind() Kind { return KUnion }
func (u *Union) String() string {
	var names []string
	for _, m := range u.Members {
		if s, ok := m.Literal.(*Str); ok {
			names = append(names, "\""+s.Value+"\"")
		} else if v, ok := m.Literal.(*Const); ok {
			names = append(names, v.Text)
		} else {
			names = append(names, m.Type.String())
		}
	}
	return strings.Join(names, " | ")
}
func (u *Union) DeclName() string    { return u.Name }
func (u *Union) DeclModule() *Module { return u.Module }
func (*Union) Visibility() string    { return "itn" }
func (u *Union) LiteralOnly() bool {
	for _, m := range u.Members {
		if m.Literal == nil {
			return false
		}
	}
	return true
}

type UnionValue struct {
	ViewStorage bool // construcción de una unión local con vistas
	Union       *Union
	Index       int
	X           Expr
}

func (v *UnionValue) Type() Type { return v.Union }

// UnionConvert amplía un conjunto de casos, conservando el payload de cada uno.
type UnionConvert struct {
	X     Expr
	Union *Union
	Cases []int
}

func (v *UnionConvert) Type() Type { return v.Union }

type UnionLookup struct {
	Union *Union
	X     Expr
}

func (v *UnionLookup) Type() Type { return ResultOf(v.Union) }

type Interface struct {
	TypeParams                    []*TypeParam
	Base                          *Interface
	Args                          []Type
	Instances                     []*Interface
	Lockeable                     bool // Contrato nativo de zr:sync, aun si el usuario declara otro Lockeable.
	LockKeys, LockRead, LockWrite bool // implementaciones nativas usadas
	LockArg                       Type // T en el contrato explícito MustLock<T>
	ExternOnly                    bool // Solo aporta firmas, sin valores de interfaz en el programa.
	Name, Vis                     string
	Module                        *Module
	Explicit                      bool
	Methods                       []*Func
	Implementors                  []Type
	MethodSets                    map[Type][]*Func
}

func (*Interface) Kind() Kind            { return KInterface }
func (i *Interface) DeclName() string    { return i.Name }
func (i *Interface) DeclModule() *Module { return i.Module }
func (i *Interface) Visibility() string  { return i.Vis }

func IsError(t Type) bool {
	i, ok := t.(*Interface)
	return ok && i != nil && i.Module == nil && i.Name == "Error"
}

type InterfaceValue struct {
	Interface *Interface
	X         Expr
}

func (v *InterfaceValue) Type() Type { return v.Interface }

type UnionTest struct {
	X     Expr
	Value Expr
	Index int
	Neg   bool
}

func (*UnionTest) Type() Type { return Bool }

// Stringify conserva el protocolo elegido para imprimir una interface o un parámetro de tipo.
type Stringify struct {
	X      Expr
	Method *Func
}

func (*Stringify) Type() Type { return String }
