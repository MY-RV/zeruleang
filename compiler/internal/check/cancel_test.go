package check

import (
	"testing"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

func TestCancelWaitOptions(t *testing.T) {
	p, errs := checkedSource(t, `import { CancelToken as Aviso } from "zr:sync"
import { Time } from "zr:time"
probar(t: Async<text>, c: Aviso) {
  _ := t.wait({ cancel: c, timeout: Time:asMillis(1) })
  _ := t.wait({ timeout: Time:asMillis(2), cancel: c })
  c.cancel()
}
main() {
  t := async { return "hola" }
  c := Aviso:new()
  probar(t, c)
  _ := t.wait()
}`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	var waits []*ir.TaskJoin
	for _, fn := range p.Funcs {
		ir.Walk(fn.Body, func(node any) bool {
			if join, ok := node.(*ir.TaskJoin); ok && join.Interruptible() {
				waits = append(waits, join)
			}
			return true
		})
	}
	if len(waits) != 2 || !waits[0].CancelFirst || waits[1].CancelFirst {
		t.Fatalf("option order: %+v", waits)
	}
	for _, join := range waits {
		if join.Cancel.Type() != ir.CancelToken || join.Timeout.Type() != ir.Time {
			t.Fatalf("opciones: %+v", join.WaitOptions)
		}
	}
}
