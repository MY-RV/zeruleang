package ir

// Sync is a compiler-provided synchronization or lazy iteration type.
// Queue and Topic are imported; Yield belongs to the prelude, View is returned by Topic.view.
type Sync struct {
	Flavor string
	Elem   Type
}

func (*Sync) Kind() Kind { return KSync }
func (t *Sync) String() string {
	if t.Flavor == "CancelToken" {
		return t.Flavor
	}
	return t.Flavor + "<" + t.Elem.String() + ">"
}

var syncTypes = map[string]map[Type]*Sync{}

func SyncOf(flavor string, elem Type) *Sync {
	if syncTypes[flavor] == nil {
		syncTypes[flavor] = map[Type]*Sync{}
	}
	if t := syncTypes[flavor][elem]; t != nil {
		return t
	}
	t := &Sync{Flavor: flavor, Elem: elem}
	syncTypes[flavor][elem] = t
	return t
}

// Size is a u32 expression or a union of u32 and the literal "unbounded".
// A nil Size means the default zero; Unbounded represents a literal unbounded size.
type SyncNew struct {
	Parent        Expr
	OptionOrder   []string
	PreserveValue Expr
	ConsumeValue  Expr
	T             *Sync
	Size          Expr
	Unbounded     bool
	Preserve      string
	Consume       string
}

func (e *SyncNew) Type() Type { return e.T }

type SyncCall struct {
	X    Expr
	Name string
	Args []Expr
	T    Type
}

func (e *SyncCall) Type() Type { return e.T }

// LazyCursorElem gives the element type of an owning or borrowed lazy cursor.
func LazyCursorElem(t Type) Type {
	switch t := t.(type) {
	case *Sync:
		if t.Flavor == "Yield" {
			return t.Elem
		}
	case *Iterator:
		if t.Waiting {
			return t.Elem
		}
	}
	return nil
}

// Generator holds a suspended body; creating it never executes that body.
type Generator struct {
	T        *Sync
	Body     *Block
	Captures []*Var
	Borrowed map[*Var]string
	Label    string
}

func (e *Generator) Type() Type { return e.T }

type Yield struct{ Value Expr }

func (*Yield) isStmt() {}
