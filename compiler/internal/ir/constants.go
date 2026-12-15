package ir

type Constant struct {
	Value  Expr
	Vis    string
	Name   string
	Module *Module
	T      Type
}

func (v *Constant) DeclName() string    { return v.Name }
func (v *Constant) DeclModule() *Module { return v.Module }
func (v *Constant) Visibility() string  { return v.Vis }

type ConstantRef struct{ Decl *Constant }

func (e *ConstantRef) Type() Type { return e.Decl.T }
