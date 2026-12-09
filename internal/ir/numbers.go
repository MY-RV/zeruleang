package ir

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

// NumberLookup validates a numeric conversion or parses text, preserving the
// exclusive value/error pair used by other checked conversions.
type NumberLookup struct {
	X Expr
	T Type
}

func (x *NumberLookup) Type() Type { return TupleOf(OptionalOf(x.T), OptionalOf(Error)) }
