package rust

import (
	"strconv"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// Las piezas ordinarias se normalizan juntas y cuentan como un destino más.
// El runtime llama a cada uno por su número y decide el orden de la toma.
func (e *emitter) customPermit(l *ir.Lock, exit, list string, custom []string, views []lockView) string {
	index, options, batch := e.fresh("index"), e.fresh("options"), e.fresh("batch")
	var takes []string
	if list != "" {
		keys := e.fresh("keys")
		e.line("let %s = ::zrrt::refs::LockKey::__zr_keys(%s);", keys, list)
		plain := keys + ".__zr_manual(" + options + ", |_| true)"
		if e.usesTasks {
			plain = e.blockOnCallback(keys + ".__zr_manual_async(" + options + ", |_| true)")
		}
		takes = append(takes, plain+".map_err(|msg| "+e.errorName()+"::from(::std::string::String::from(msg)))")
	}
	for _, method := range custom {
		takes = append(takes, method+"("+options+")")
	}
	take := e.buffered(func() {
		if len(takes) == 1 {
			e.line("|_, %s| %s", options, takes[0])
			return
		}
		e.line("|%s, %s| match %s {", index, options, index)
		e.ind++
		for i, call := range takes {
			pattern := strconv.Itoa(i)
			if i == len(takes)-1 {
				pattern = "_"
			}
			e.line("%s => %s,", pattern, call)
		}
		e.ind--
		e.line("}")
	})
	method := "::zrrt::refs::dynamic"
	if e.usesTasks {
		method += "_async"
	}
	acquire := method + "::<" + e.errorName() + ">(" + e.activeOptions(l.Options) + ", " + strconv.Itoa(len(takes)) + ", " + strings.TrimSpace(take) + ", " + e.lockTest(l.Options.Until, views) + ")"
	if e.usesTasks {
		if e.async {
			acquire += ".await"
		} else {
			acquire = e.blockOnCallback(acquire)
		}
	}
	failure := "break '" + exit
	if l.Value {
		failure += " ::std::result::Result::Err(err)"
	}
	e.line("let %s = match %s { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => %s };", batch, acquire, failure)
	permit := e.fresh("permit")
	e.line("let %s = %s.__zr_permit();", permit, batch)
	return permit
}

// Las portillas y las llaves pasan por el mismo protocolo al recibirlas
// prestadas por interfaz. El permiso devuelve la vida del receptor.
func (e *emitter) nativeLockImpl(i *ir.Interface, kind string) {
	name := e.declarationName(i)
	generics, typ := "<T: 'static>", kind+"<T>"
	if e.usesTasks || e.globalTypes[i] {
		generics = "<T: 'static + Send + Sync>"
	}
	keys := "::zrrt::refs::LockKey::__zr_keys(::std::vec![self.__zr_target()])"
	clone, bound := "self.clone()", ""
	if kind == "LockKey" {
		generics, typ = "<'a>", "LockKey<'a>"
		keys = "self"
		clone, bound = "::zrrt::refs::LockKey::__zr_keys(self.__zr_targets())", " where Self: 'static"
	}
	e.line("impl%s %s for ::zrrt::refs::%s {", generics, name, typ)
	e.ind++
	e.line("fn %s(&self) -> ::std::boxed::Box<dyn %s>%s { ::std::boxed::Box::new(%s) }", e.interfaceClone(i), name, bound, clone)
	e.line("fn %s(&self) -> &dyn %s { self }", e.interfaceView(i, false), name)
	e.line("fn %s(&mut self) -> &mut dyn %s { self }", e.interfaceView(i, true), name)
	f := i.Methods[0]
	e.line("fn %s(&self, opts: %s) -> %s {", e.funcName(f), e.paramType(f.Params[0]), e.rustType(f.Ret, false))
	e.ind++
	e.line("%s.__zr_manual(opts, |_| true).map_err(|msg| %s)", keys, e.basicError(e.stringType+"::from(msg)"))
	e.ind--
	e.line("}")
	e.ind--
	e.line("}")
}
