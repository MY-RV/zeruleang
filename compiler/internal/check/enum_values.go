package check

import (
	"strconv"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// La representación sigue la comparación por valor de fromValue. Cada parte
// lleva su longitud para distinguir datos anidados que contienen separadores.
func enumValueKey(x ir.Expr) (string, bool) {
	switch v := x.(type) {
	case *ir.NumberWiden:
		probe := checker{}
		return switchKey(probe.conditionLiteral(v))
	case *ir.ArrayLit:
		return enumCompoundKey("array", v.Elems)
	case *ir.StructLit:
		values := make(map[*ir.Field]ir.Expr, len(v.Fields))
		for _, f := range v.Fields {
			values[f.Field] = f.Value
		}
		fields := make([]ir.Expr, 0, len(v.Struct.Fields))
		for _, f := range v.Struct.Fields {
			fields = append(fields, values[f])
		}
		return enumCompoundKey("struct", fields)
	case *ir.Some:
		return enumCompoundKey("some", []ir.Expr{v.X})
	case *ir.Nil:
		return "nil", true
	case *ir.InterfaceValue:
		if v.Interface == ir.UTF {
			return enumValueKey(v.X)
		}
	}
	return switchKey(x)
}

func enumCompoundKey(kind string, values []ir.Expr) (string, bool) {
	var key strings.Builder
	key.WriteString(kind)
	for _, value := range values {
		part, ok := enumValueKey(value)
		if !ok {
			return "", false
		}
		key.WriteString(strconv.Itoa(len(part)))
		key.WriteByte(':')
		key.WriteString(part)
	}
	return key.String(), true
}
