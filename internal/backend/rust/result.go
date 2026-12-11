package rust

import (
	"strconv"

	"github.com/my-rv/zeruleang/internal/ir"
)

func (e *emitter) openResult(x *ir.ResultOpen, c ctx) string {
	input := e.expr(x.X, owned)
	t, pair := x.T.(*ir.Tuple)
	if !pair {
		return e.valueAdapt("("+input+").err()", x.T, c)
	}
	value, failure := e.fresh("value"), e.fresh("error")
	var success, failed []string
	for i, path := range x.Paths {
		if t.Elems[i] == ir.Void {
			success = append(success, "()")
			failed = append(failed, "()")
			continue
		}
		field := value
		for _, index := range path {
			field += "." + strconv.Itoa(index)
		}
		success = append(success, e.some+"("+field+")")
		failed = append(failed, e.none)
	}
	success = append(success, e.none)
	failed = append(failed, e.some+"("+failure+")")
	code := "match " + input + " { ::std::result::Result::Ok(" + value + ") => " + tupleCode(success) +
		", ::std::result::Result::Err(" + failure + ") => " + tupleCode(failed) + " }"
	return e.valueAdapt("("+code+")", x.T, c)
}
