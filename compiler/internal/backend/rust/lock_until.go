package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

type lockView struct {
	target    *ir.LockTarget
	key, name string
}

// El runtime vuelve a prestar una View en cada intento. Los GroupRead
// terminan con la llamada, antes de dormir o de prestar el valor al cuerpo.
func (e *emitter) lockUntil(u *ir.LockUntil, key string, views []lockView) string {
	timeout := e.none
	method := key + ".__zr_lock_until"
	if u.Cancel != nil {
		method += "_cancel"
		timeout = "&" + e.cancelOptions(u.WaitOptions)
	} else if u.Timeout != nil {
		timeout = e.some + "(" + e.timeTicks(u.Timeout) + ")"
	}
	args := "(" + timeout + ", " + e.lockTest(u, views) + ")"
	if !e.usesTasks {
		return method + args
	}
	future := method + "_async" + args
	if e.async {
		return future + ".await"
	}
	return e.blockOnCallback(future)
}
func (e *emitter) lockTest(u *ir.LockUntil, views []lockView) string {
	if u == nil {
		return "|_| true"
	}
	probe := e.fresh("view")
	condition := e.buffered(func() {
		e.line("|%s| {", probe)
		e.ind++
		for _, v := range views {
			port := v.key
			if v.target.Write || v.target.Frozen {
				port += ".__zr_read()"
			}
			e.line("let %s = &*%s.__zr_get(%s);", v.name, probe, port)
			e.captureNames[v.target.Value] = "(*" + v.name + ")"
		}
		switch x := u.Condition.(type) {
		case *ir.Arrow:
			e.line("%s", e.arrowCode(x, natural, true))
		case *ir.FuncRef:
			e.line("%s()", e.functionTarget(x))
		}
		for _, v := range views {
			delete(e.captureNames, v.target.Value)
		}
		e.ind--
		e.line("}")
	})
	return strings.TrimSpace(condition)
}
