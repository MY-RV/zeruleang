package ir

// Exclusive conserva & en un argumento de tipo. No cambia el modo de acceso
// al struct que lo contiene ni el de los parámetros de una función.
type Exclusive struct{ Elem Type }

func (*Exclusive) Kind() Kind       { return KExclusive }
func (t *Exclusive) String() string { return "&" + t.Elem.String() }

// ProjectedType es el tipo del valor al que se accede a través del campo.
// La marca permanece en Field.Type para distinguir el préstamo del dueño.
func ProjectedType(t Type) Type {
	if x, ok := t.(*Exclusive); ok {
		return x.Elem
	}
	return t
}

func ContainsExclusive(t Type) bool {
	return ContainsOwned(t, func(t Type) bool { return t.Kind() == KExclusive })
}
