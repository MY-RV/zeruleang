package rust

import (
	"strconv"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

func (e *emitter) popValue(option, method, empty string) string {
	if strings.HasPrefix(method, "try") {
		return option + ".ok_or_else(|| " + e.errorName() + " { msg: " + e.stringType + "::from(" + quote(empty+": comprueba len()") + ") })"
	}
	tryMethod := "try" + strings.ToUpper(method[:1]) + method[1:]
	return option + ".expect(" + quote(empty+": usa "+tryMethod+"()") + ")"
}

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
