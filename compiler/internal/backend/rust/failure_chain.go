package rust

// Durante la propagación conservamos los payloads sin convertirlos: checked
// aún necesita reconocer una limitación aritmética en el fallo más reciente.
const failureChainRuntime = `
struct FailureChain { latest: CleanupFailure, previous: CleanupFailure }
pub(super) fn cleanup_failed<T>(result: &mut Result<T, CleanupFailure>, error: CleanupFailure) {
    match result {
        Ok(_) => *result = Err(error),
        Err(current) => {
            let previous = ::std::mem::replace(current, Box::new(()));
            *current = Box::new(FailureChain { latest: error, previous });
        }
    }
}
`

// Error solo publica errmsg(). La caja interna conserva las dos causas al
// rescatar, clonar y relanzar. El informe completo se usa al salir sin rescate.
func (e *emitter) chainedErrorSupport() {
	name, typ := "super::"+e.errorTrait, "super::"+e.errorType
	msg := e.funcName(e.errorInterface.Methods[0])
	e.line("#[derive(Clone)]")
	e.line("struct ChainedError(%s, %s);", typ, typ)
	e.line("impl %s for ChainedError {", name)
	e.ind++
	e.line("fn %s(&self) -> %s { Box::new(self.clone()) }", e.errorClone, typ)
	e.line("fn %s(&self) -> &dyn %s { self }", e.errorViews[0], name)
	e.line("fn %s(&mut self) -> &mut dyn %s { self }", e.errorViews[1], name)
	e.line("fn %s(&self) -> String { self.0.%s() }", msg, msg)
	e.line("fn __zr_report(&self) -> String { format!(\"{}\\nfallo anterior: {}\", self.0.as_ref().__zr_report(), self.1.as_ref().__zr_report()) }")
	e.ind--
	e.line("}")
}
