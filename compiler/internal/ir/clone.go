package ir

// CloneProtocol devuelve la declaración original, también para X<T>.
func CloneProtocol(t Type) *Func {
	switch t := t.(type) {
	case *Struct:
		return t.Protocols["[clone]"]
	case *Enum:
		return t.CloneMethod
	}
	return nil
}

// ContainsCloned recorre solo lo que el Clone estructural va a duplicar.
// Al llegar a una manija o a un [clone], sus campos son asunto de ese tipo.
func ContainsCloned(t Type, matches func(Type) bool) bool {
	return containsOwned(t, matches, true)
}

// Rust solo puede derivar Clone si ninguna de las copias necesita esperar.
func SyncClone(t Type) bool {
	return IsCloneable(t) && !ContainsCloned(t, func(part Type) bool { return FuncWaits(CloneProtocol(part)) })
}
