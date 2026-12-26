package ir

// IsBitInteger incluye los parámetros restringidos a la lista Integer.
func IsBitInteger(t Type) bool {
	return IsInt(t) || t.Kind() == KTypeParam && IntegerList().Admits(t)
}

func IsShift(op string) bool {
	return op == "<<" || op == ">>" || op == "<<=" || op == ">>="
}

// CanWiden lists the lossless primitive conversions, independent of pointer width.
// This is the numeric From table in core/convert/num.rs, excluding bool.
func CanWiden(from, to Type) bool {
	if !IsNumeric(from) || !IsNumeric(to) {
		return false
	}
	if from == to {
		return true
	}
	switch from {
	case U8:
		return to == U16 || to == U32 || to == U64 || to == U128 || to == Usize || to == I16 || to == I32 || to == I64 || to == I128 || to == Isize || to == F32 || to == F64
	case U16:
		return to == U32 || to == U64 || to == U128 || to == Usize || to == I32 || to == I64 || to == I128 || to == F32 || to == F64
	case U32:
		return to == U64 || to == U128 || to == I64 || to == I128 || to == F64
	case U64:
		return to == U128 || to == I128
	case I8:
		return to == I16 || to == I32 || to == I64 || to == I128 || to == Isize || to == F32 || to == F64
	case I16:
		return to == I32 || to == I64 || to == I128 || to == Isize || to == F32 || to == F64
	case I32:
		return to == I64 || to == I128 || to == F64
	case I64:
		return to == I128
	case F32:
		return to == F64
	}
	return false
}

type NumberWiden struct {
	X Expr
	T Type
}

func (x *NumberWiden) Type() Type { return x.T }

// NumberLookup returns the result of an explicit numeric conversion or text parse.
type NumberLookup struct {
	X Expr
	T Type
}

func (x *NumberLookup) Type() Type { return ResultOf(x.T) }

// IsNumberMethod reports whether f is a built-in method on a numeric primitive.
func (f *Func) IsNumberMethod() bool {
	return f.Module == nil && f.Owner != nil && IsNumeric(f.Owner)
}

// NumberListMethod identifica la firma sintética que reenvía a métodos
// numéricos. No es una función zerulean a la que se pueda pasar un origen extra.
func (f *Func) NumberListMethod() *TypeListMethod {
	param, ok := f.Owner.(*TypeParam)
	if !ok || f.Origin == nil {
		return nil
	}
	for _, constraint := range param.Constraints {
		if constraint.List == nil {
			continue
		}
		for _, method := range constraint.List.Methods {
			if method.Signature == f.Origin {
				for _, impl := range method.Implementations {
					if !impl.IsNumberMethod() {
						return nil
					}
				}
				return method
			}
		}
	}
	return nil
}

func (m *TypeListMethod) HasCheckedAbs() bool {
	if m != nil && m.Signature.Name == "abs" {
		for _, impl := range m.Implementations {
			if impl.IsNumberMethod() && IsSigned(impl.Owner) {
				return true
			}
		}
	}
	return false
}
