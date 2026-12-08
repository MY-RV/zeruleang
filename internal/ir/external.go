package ir

// ExternalModule is a checked public API supplied by a backend adapter.
// Bindings and target-language details belong to that adapter.
type ExternalModule struct {
	Declarations map[string]Declaration
	Methods      map[Type]map[string]*Func
	TraitMethods map[Declaration]map[Type]map[string]*Func
}

// Opaque defers representation and obligations to the final compiler.
type Opaque struct{ Name, Reason string }

func (*Opaque) Kind() Kind       { return KExternal }
func (t *Opaque) String() string { return t.Name }

type ExternalConstant struct {
	Value        Expr
	Vis          string
	ValueOrError bool
	ReturnBorrow *BorrowResult
	Name         string
	Module       *Module
	T            Type
}

func (v *ExternalConstant) DeclName() string    { return v.Name }
func (v *ExternalConstant) DeclModule() *Module { return v.Module }
func (v *ExternalConstant) Visibility() string {
	if v.Vis != "" {
		return v.Vis
	}
	return "pub"
}

type ConstantRef struct{ Decl *ExternalConstant }

func (e *ConstantRef) Type() Type { return e.Decl.T }

type ExternalTrait struct {
	Name   string
	Module *Module
}

func (v *ExternalTrait) DeclName() string    { return v.Name }
func (v *ExternalTrait) DeclModule() *Module { return v.Module }
func (*ExternalTrait) Visibility() string    { return "pub" }

type SourcePos struct {
	File      string
	Line, Col int
}

// BorrowResult identifies input borrows on which a foreign result depends.
// -1 is the receiver; other indices address Params. Static has no dependency.
type BorrowResult struct {
	Sources         []int
	Static, Mutable bool
}

// ViewValue preserves a borrowed value through an otherwise owning IR context.
type ViewValue struct{ X Expr }

func (v *ViewValue) Type() Type { return v.X.Type() }
