package rust

import (
	"strconv"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

// Errors use the normal interface dispatch and a single boxed representation.
func (e *emitter) errorSupport() {
	i := e.errorInterface
	e.trait(i)
	name := e.declIdent(i)
	msg := e.funcName(i.Methods[0])
	clone := e.interfaceClone(i)
	basic := e.errorBasic
	typ := e.errorType

	e.line("pub(crate) type %s = ::std::boxed::Box<dyn %s>;", typ, name)
	e.line("#[derive(Clone)]")
	e.line("struct %s(%s);", basic, e.stringType)
	e.line("impl %s for %s {", name, basic)
	e.ind++
	e.line("fn %s(&self) -> %s { ::std::boxed::Box::new(self.clone()) }", clone, typ)
	e.line("fn %s(&self) -> &dyn %s { self }", e.interfaceView(i, false), name)
	e.line("fn %s(&mut self) -> &mut dyn %s { self }", e.interfaceView(i, true), name)
	e.line("fn %s(&self) -> %s { self.0.clone() }", msg, e.stringType)
	e.ind--
	e.line("}")
	e.line("impl ::std::convert::From<%s> for %s {", e.stringType, typ)
	e.line("    fn from(message: %s) -> Self { ::std::boxed::Box::new(%s(message)) }", e.stringType, basic)
	e.line("}")
	e.line("impl ::std::fmt::Display for dyn %s {", name)
	e.line("    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { f.write_str(&self.%s()) }", msg)
	e.line("}")
	e.line("impl ::std::fmt::Debug for dyn %s {", name)
	e.line("    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { ::std::fmt::Display::fmt(self, f) }")
	e.line("}")
}

func (e *emitter) basicError(message string) string {
	return e.errorName() + "::from(" + message + ")"
}

func (e *emitter) popValue(option, method, empty string) string {
	if strings.HasPrefix(method, "try") {
		return option + ".ok_or_else(|| " + e.basicError(e.stringType+"::from("+quote(empty+": comprueba len()")+")") + ")"
	}
	tryMethod := "try" + strings.ToUpper(method[:1]) + method[1:]
	return option + ".expect(" + quote(empty+": usa "+tryMethod+"()") + ")"
}

func (e *emitter) resultValue(x *ir.ResultValue, c ctx) string {
	ctor, value := "Ok", "()"
	if x.Failed {
		ctor = "Err"
	}
	if x.X != nil {
		value = e.expr(x.X, owned)
	}
	return e.valueAdapt("::std::result::Result::"+ctor+"("+value+")", x.T, c)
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
