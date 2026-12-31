package rust

import "github.com/my-rv/zeruleang/compiler/internal/ir"

func (e *emitter) errorWaits() bool {
	return ir.FuncWaits(e.errorInterface.Methods[0])
}

// Los errores del runtime obedecen la misma firma que los del programa.
// Las envolturas reenvían el futuro sin volver a empaquetarlo.
func (e *emitter) errorMessageImpl(basic bool) string {
	method := e.errorInterface.Methods[0]
	name := e.funcName(method)
	args := []string{interfaceReceiver(method)}
	generic, ret := "", " -> String"
	body := "self.0." + name + "()"
	if basic {
		ret = " -> " + e.stringType
		body = "self.0.clone()"
		if e.errorWaits() {
			body = "::std::boxed::Box::pin(async move { " + body + " })"
		}
	}
	if e.errorWaits() {
		generic, ret = e.interfaceSignature(method, args)
	}
	return "fn " + name + generic + "(" + args[0] + ")" + ret + " { " + body + " }"
}

// Display y el informe final son síncronos. execute también da curso a las
// fibras del hilo y permite al grupo sustituir a un trabajador bloqueado.
func (e *emitter) syncErrorMessage() string {
	call := "self." + e.funcName(e.errorInterface.Methods[0]) + "()"
	if e.errorWaits() {
		return e.blockOnCallback(call)
	}
	return call
}
