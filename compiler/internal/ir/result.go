package ir

// ResultValue constructs one branch of a Result. X is nil for return nil
// in a function that returns Result<void>.
type ResultValue struct {
	X      Expr
	T      *Result
	Failed bool
}

func (x *ResultValue) Type() Type { return x.T }
