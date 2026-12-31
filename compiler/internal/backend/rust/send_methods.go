package rust

import "github.com/my-rv/zeruleang/compiler/internal/ir"

// launch_task! admite futuros locales y las fibras no cambian de hilo.
// Los productores de Yield y los callbacks con futuro Send sí lo exigen,
// incluidas las llamadas que hacen las implementaciones seleccionadas.
func (p *plan) planSendMethods() {
	needs := false
	for _, f := range p.formats {
		needs = needs || f.Waits()
	}
	for method := range p.program.Dispatch {
		needs = needs || ir.FuncWaits(method)
	}
	if !needs {
		return
	}
	p.sendMethods = map[*ir.Func]bool{}
	var visit func(*ir.Func)
	var scan func(*ir.Block, bool)
	visit = func(f *ir.Func) {
		f = ir.FuncOrigin(f)
		if !ir.FuncWaits(f) || p.sendMethods[f] {
			return
		}
		p.sendMethods[f] = true
		if textableMethod(f) && !p.sendText {
			p.sendText = true
			for other := range p.program.Dispatch {
				if textableMethod(other) {
					visit(other)
				}
			}
		}
		for impl := range p.program.Dispatch[f] {
			visit(impl)
		}
		scan(f.Body, true)
	}
	scan = func(body *ir.Block, send bool) {
		ir.Walk(body, func(node any) bool {
			if send {
				ir.ProtocolCalls(node, visit)
			}
			switch x := node.(type) {
			case *ir.CompositeText:
				if send && x.Format.Waits() {
					p.sendPrint = true
				}
			case *ir.Task:
				scan(x.Body, false)
				return false
			case *ir.Generator:
				scan(x.Body, true)
				return false
			case *ir.Arrow:
				scan(x.Func.Body, x.AwaitableSend)
				return false
			case *ir.FuncRef:
				if x.AwaitableSend || x.RustCallback {
					visit(x.Func)
				}
			case *ir.Call:
				if send {
					visit(x.Func)
				}
			}
			return true
		})
	}
	for _, f := range p.program.Funcs {
		scan(f.Body, false)
	}
	// Todas las implementaciones de un mismo trait deben devolver un
	// futuro Send, incluidas las que se invocan desde otros contextos.
	if p.sendPrint || p.sendText {
		for _, format := range p.formats {
			for _, call := range format.Calls {
				visit(call.Method)
			}
		}
		for _, call := range p.printMethods {
			visit(call.Method)
		}
	}
}
