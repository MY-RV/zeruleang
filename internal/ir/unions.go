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

func (v *UnionLookup) Type() Type { return TupleOf(OptionalOf(v.Union), OptionalOf(Error)) }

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

type InterfaceValue struct {
	Interface *Interface
	X         Expr
}

func (v *InterfaceValue) Type() Type { return v.Interface }

var Self Type = &Basic{KSelf, "Self"}

func HasSelf(t Type) bool {
	switch t := t.(type) {
	case *Yield:
		return HasSelf(t.Elem)
	case *Async:
		return HasSelf(t.Elem)
	case *Function:
		if HasSelf(t.Ret) {
			return true
		}
		for _, p := range t.Params {
			if HasSelf(p.Type) {
				return true
			}
		}
	case *Array:
		return HasSelf(t.Elem)
	case *Optional:
		return HasSelf(t.Elem)
	case *Group:
		for _, e := range t.Types {
			if HasSelf(e) {
				return true
			}
		}
	case *Tuple:
		for _, e := range t.Elems {
			if HasSelf(e) {
				return true
			}
		}
	}
	return t == Self
}

// SelfResult preserves the concrete result until its interface boundary.
type SelfResult struct {
	X         Expr
	Interface *Interface
	T         Type
}

func (v *SelfResult) Type() Type { return v.T }

type UnionTest struct {
	X     Expr
	Value Expr
	Index int
	Neg   bool
}

func (*UnionTest) Type() Type { return Bool }

// SelfArgument keeps a proven concrete identity across a Self parameter boundary.
type SelfArgument struct {
	X         Expr
	Interface *Interface
}

func (*SelfArgument) Type() Type { return Self }

// Stringify conserva el protocolo elegido para imprimir una interface o un parámetro de tipo.
type Stringify struct {
	X      Expr
	Method *Func
}

func (*Stringify) Type() Type { return String }
