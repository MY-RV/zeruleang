package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// El futuro vive mientras dure el préstamo más corto de la llamada. El
// resultado, en cambio, puede seguir prestado de su origen después del await.
func (e *emitter) waitingSignature(f *ir.Func, args []string, generic, ret string) (string, string) {
	for i, arg := range args {
		_, typ, named := strings.Cut(arg, ": ")
		if !named {
			typ = arg
		}
		if strings.HasPrefix(typ, "&") && !strings.HasPrefix(typ, "&'") {
			arg = strings.Replace(arg, "&", "&'fut ", 1)
		}
		args[i] = strings.ReplaceAll(arg, "'_", "'fut")
	}
	output := strings.TrimPrefix(ret, " -> ")
	if output == "" {
		output = "()"
	}
	send := ""
	if e.sendMethods[ir.FuncOrigin(f)] {
		send = " + Send"
	}
	if f.CursorBorrow != nil {
		generic = strings.Replace(generic, "'zr", "'zr: 'fut", 1)
	}
	return prependLifetimes(generic, []string{"'fut"}), " -> ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = " + output + ">" + send + " + 'fut>>"
}

// checked_arrow restaura su origen al devolver el futuro, antes del primer
// poll. Solo el adaptador concreto decide si hay una variante que invocar.
func (e *emitter) interfaceCall(want, got *ir.Func, owner string, values []string) string {
	call := owner + "::" + e.funcName(got) + "(" + strings.Join(values, ", ") + ")"
	prefix := ""
	if clone := e.checkedClones[baseFunc(got)]; clone != nil {
		origin := "crate::zr_rt::arrow_origin()"
		if ir.FuncWaits(want) {
			origin = e.fresh("dispatch_origin")
			prefix = "let " + origin + " = crate::zr_rt::arrow_origin(); "
		}
		call = e.checkedDispatch(origin, call, owner+"::"+e.funcName(clone), values, ir.FuncWaits(got))
	} else if ir.FuncWaits(got) {
		call += ".await"
	}
	borrow := got.ReturnBorrow
	if borrow != nil {
		if projectedGenericResult(want) {
			if !projectedGenericResult(got) {
				call = e.adaptBorrowedResult(call, got.Ret, borrow, nil)
				borrow = nil
			}
		} else {
			call = e.concreteReturnView(call, got)
		}
	}
	call = e.adaptBorrowedResult(call, got.Ret, borrow, want.ReturnBorrow)
	if ir.FuncWaits(want) {
		call = prefix + "::std::boxed::Box::pin(async move { " + call + " })"
	}
	return call
}

func (e *emitter) awaitCall(f *ir.Func, code string) string {
	if !e.async || e.generatorSink != "" && e.localFutures[baseFunc(f)] {
		return e.blockOnCallback(code)
	}
	if !checkedInterfaceDispatch(f) {
		code = "::std::boxed::Box::pin(" + code + ")"
	}
	return code + ".await"
}
