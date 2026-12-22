package ir

// IsBuiltinOrdered reports the primitive types with a total order.
func IsBuiltinOrdered(t Type) bool {
	return IsInt(t) || t == Rune || t == String
}
