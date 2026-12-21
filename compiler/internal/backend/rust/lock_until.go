package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

type lockView struct {
	target    *ir.LockTarget
	key, name string
}

// El runtime vuelve a prestar una View en cada intento. Los GroupRead
// terminan con la llamada, antes de dormir o de prestar el valor al cuerpo.
func (e *emitter) lockUntil(u *ir.LockUntil, key, options string, views []lockView) string {
	timeout := e.none
	if u.Timeout != nil {
		timeout = e.some + "(" + e.timeTicks(u.Timeout) + ")"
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
	args := "(" + timeout + ", " + options + ".poisoned_error, " + strings.TrimSpace(condition) + ")"
	if !e.usesTasks {
		return key + ".__zr_lock_until" + args
	}
	future := key + ".__zr_lock_until_async" + args
	if e.async {
		return future + ".await"
	}
	return e.blockOnCallback(future)
}
