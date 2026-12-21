package ir

import "strings"

// Union members carry either a full type or one literal of that type.
type UnionMember struct {
	Type    Type
	Literal Expr
}
type Union struct {
	Name    string
	Module  *Module
	Members []UnionMember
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
	Union *Union
	Index int
	X     Expr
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
	Name, Vis    string
	Module       *Module
	Explicit     bool
	Methods      []*Func
	Implementors []Type
	MethodSets   map[Type][]*Func
}

func (*Interface) Kind() Kind            { return KInterface }
func (i *Interface) String() string      { return i.Name }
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
