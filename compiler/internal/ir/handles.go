package ir

// Las declaraciones del preludio describen las proyecciones públicas.
// La representación física no contiene esos campos por valor.
func HandleName(t Type) string {
	s, ok := t.(*Struct)
	if ok && s != nil && s.Module != nil && s.Module.Package == "zr:prelude" {
		switch s.Name {
		case "Ref", "IRef", "VRef", "RefLock":
			return s.Name
		}
	}
	return ""
}

func IsHandleType(t Type) bool { return HandleName(t) != "" }

// HandleNew mueve X a una caja salvo para VRef, que presta X y conserva
// la caja de origen. Duplicar la misma clase de manija usa Clone.
type HandleNew struct {
	X Expr
	T *Struct
}

func (h *HandleNew) Type() Type { return h.T }

// PortProjection excluye .v aunque el dato guardado sea otra portilla.
func PortProjection(x Expr) *FieldRef {
	f, ok := x.(*FieldRef)
	if ok && (f.Field.Name == "read" || f.Field.Name == "write") && IsHandleType(f.X.Type()) {
		return f
	}
	return nil
}

// HandleProjection identifica el campo que presta el lugar, aunque esté
// seguido de otros campos o índices. La portilla no proyecta su contenido.
func HandleProjection(x Expr) *FieldRef {
	switch x := x.(type) {
	case *FieldRef:
		if IsHandleType(x.X.Type()) {
			return x
		}
		return HandleProjection(x.X)
	case *Index:
		return HandleProjection(x.X)
	case *Unwrap:
		return HandleProjection(x.X)
	case *Call:
		if x.Func.ReturnBorrow != nil && x.Func.ReturnBorrow.Mutable {
			return HandleProjection(x.Receiver)
		}
	}
	return nil
}
