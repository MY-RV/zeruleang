package ir

// OptionalMutableLoan distingue Option<&mut T> de &mut Option<T>.
func OptionalMutableLoan(x Expr) bool {
	switch x := x.(type) {
	case *OptionalCall:
		return x.Exclusive
	case *VarRef:
		return x.Var.OptionalMutableView
	}
	return false
}
