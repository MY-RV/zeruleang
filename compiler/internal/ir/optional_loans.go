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

// Una selección encadenada puede conservar el préstamo de un campo aunque
// el dueño sea Option<T>. No necesita construir un Option<T> intermedio.
func OptionalReadLoan(x Expr) bool {
	switch x := x.(type) {
	case *IterableCall:
		return x.Name == "get" && (x.X.Type().Kind() == KArray || CollectionElement(x.X.Type()) != nil) && !CollectionCopies(x.Elem)
	case *OptionalCall:
		return x.ReadView
	case *OptionalField:
		return !IsCopy(x.Type().(*Optional).Elem)
	case *VarRef:
		return x.Var.OptionalReadView
	}
	return false
}
