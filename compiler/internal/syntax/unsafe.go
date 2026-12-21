package syntax

// Nivel de unsafe en declaraciones.

func unsafeDeclLevel(config Expr) UnsafeLevel {
	if config == nil {
		return UnsafeStructured
	}
	space, ok := withoutParens(config).(*GroupLit)
	if !ok || len(space.Fields) != 1 || space.Fields[0].Name != "level" {
		return ""
	}
	level, _ := UnsafeLevelLiteral(space.Fields[0].Value)
	return level
}
