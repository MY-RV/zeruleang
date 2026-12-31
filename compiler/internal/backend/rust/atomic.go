package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

var atomicOrders = map[ir.MemoryOrder]string{
	ir.Relaxed: "Relaxed", ir.Acquire: "Acquire", ir.Release: "Release",
	ir.AcqRel: "AcqRel", ir.SeqCst: "SeqCst",
}

func (e *emitter) atomicCall(x *ir.AtomicCall, c ctx) string {
	if x.Receiver == nil {
		code := rustCtor(e.rustType(x.T, false)) + "::new(" + e.expr(x.Arg, owned) + ")"
		return e.valueAdapt(code, x.T, c)
	}
	recv := "(" + e.readPlace(x.Receiver) + ")"
	name, suffix := x.Name, ""
	var args []string
	if x.Arg != nil {
		args = append(args, e.expr(x.Arg, owned))
	}
	switch name {
	case "wakeAll":
		name = "wake_all"
	case "wake":
	default:
		args = append(args, "::std::sync::atomic::Ordering::"+atomicOrders[x.Order])
		if name == "waitWhileEq" {
			name = "wait_while_eq"
			if x.Blocking && e.usesFibers {
				// main y thread pueden necesitar a una fibra de su propia cola.
				future := recv + ".wait_while_eq_async(" + strings.Join(args, ", ") + ")"
				return e.valueAdapt("crate::zr_rt::execute("+future+")", x.T, c)
			}
			if !x.Blocking {
				// En una función compartida el ejecutor decide si se aparca
				// el hilo del llamador o se suspende la tarea.
				name, suffix = "wait_while_eq_async", ".await"
			}
		}
	}
	return e.valueAdapt(recv+"."+name+"("+strings.Join(args, ", ")+")"+suffix, x.T, c)
}
