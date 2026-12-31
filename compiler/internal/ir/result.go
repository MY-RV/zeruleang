package ir

// ResultValue constructs one branch of a Result. X is nil for return nil
// in a function that returns Result<void>.
type ResultValue struct {
	X      Expr
	T      *Result
	Failed bool
}

func (x *ResultValue) Type() Type { return x.T }

// GetResult es el Result de un get que entrega un valor propio.
type GetResult struct {
	X    Expr // get, o su clone
	Get  *IterableCall
	Elem Type
}

func (x *GetResult) Type() Type { return ResultOf(x.Elem) }

// MissingError es el error de un get que ya se abrió en valor y error.
type MissingError struct {
	Get *VarRef
	Key bool
	T   *Interface
}

func (x *MissingError) Type() Type { return OptionalOf(x.T) }

func MissingMessage(key bool) string {
	if key {
		return "the key is missing"
	}
	return "there is no element at that position"
}

func (x *IterableCall) ByKey() bool {
	s, ok := x.X.Type().(*Struct)
	return ok && s.Base == HashMap
}
