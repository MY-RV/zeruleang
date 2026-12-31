package check

import "github.com/my-rv/zeruleang/compiler/internal/ir"

// El análisis de afinidad, globales y errores debe entrar en el mismo
// cuerpo, tanto en una llamada escrita como al imprimir mediante [text].
func (s *threadBoundSources) dispatchTargets(x *ir.Call, call *threadBoundCall, find func(*ir.Func, *threadBoundCall) *threadBound) *threadBound {
	if fn := s.genericTaskMethod(x, call); fn != nil {
		frame := threadBoundFrame(fn, x.Receiver, x.Args, call)
		frame.site = x
		return find(fn, frame)
	}
	return s.callTargets(x, call, find)
}
