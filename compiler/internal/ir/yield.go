package ir

// Yield is the prelude type for a lazy sequence.
type Yield struct{ Elem Type }

func (*Yield) Kind() Kind       { return KYield }
func (t *Yield) String() string { return "Yield<" + t.Elem.String() + ">" }

var yieldTypes = map[Type]*Yield{}

func YieldOf(elem Type) *Yield {
	if t := yieldTypes[elem]; t != nil {
		return t
	}
	t := &Yield{Elem: elem}
	yieldTypes[elem] = t
	return t
}

// LazyCursorElem gives the element type of an owning or borrowed lazy cursor.
func LazyCursorElem(t Type) Type {
	if y, ok := t.(*Yield); ok {
		return y.Elem
	}
	return nil
}

// Generator holds a suspended body; creating it never executes that body.
type Generator struct {
	T        *Yield
	Body     *Block
	Captures []*Var
	Borrowed map[*Var]string
	Label    string
}

func (e *Generator) Type() Type { return e.T }

type YieldStmt struct{ Value Expr }

func (*YieldStmt) isStmt() {}
