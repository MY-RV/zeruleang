package check

import "github.com/my-rv/zeruleang/internal/ir"

// Una firma por parámetro: dos genéricos con el mismo límite pueden recibir
// conjuntos distintos de implementaciones de [text].
func stringableMethod(tp *ir.TypeParam) *ir.Func {
	if tp.StringMethod == nil {
		tp.StringMethod = &ir.Func{
			Name: "[text]", Owner: tp, Ret: ir.String, Protocol: true,
			Receiver: &ir.Var{Name: "this", Type: tp, Param: true, Generic: true},
		}
	}
	return tp.StringMethod
}

func (c *checker) recordStringable(tp *ir.TypeParam, t ir.Type, format *ir.TextFormat) {
	method := stringableMethod(tp)
	if c.stringableUses[method] == nil {
		c.stringableUses[method] = map[ir.Type]*ir.TextFormat{}
	}
	c.stringableUses[method][t] = format
}
