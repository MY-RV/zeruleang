package check

import (
	"testing"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func TestCaptureContexts(t *testing.T) {
	v := &ir.Var{Name: "x"}
	c := &checker{module: &ir.Module{}}
	c.bodyContext = newBodyContext(&scope{vars: map[string]*varInfo{"x": {v: v}}}, newFlowState())
	c.fn = &ir.Func{Receiver: &ir.Var{}}
	c.cloneOwner = c.fn
	c.depth = map[*ir.Var]int{v: 2}
	c.unsafeLevel = syntax.UnsafeStructured
	c.st.fields = map[fieldPlace]bool{{v: v, path: "a"}: true}
	c.st.moved[v] = movedAt{}
	c.loops = []*loopCtx{{}}
	c.loans = []loan{{v: v}}
	c.failureFrames = append(c.failureFrames, c.st)
	c.deferDepth = 1
	c.deferViews[v] = true
	c.locks = []*ir.SharedAccess{{}}
	c.yieldElem = ir.Bool
	c.taskReturn = &blockReturn{}
	c.taskReceiptWaits = map[taskReceipt]bool{{}: true}

	arrow := c.arrowChecker()
	task, visible := c.taskChecker()
	for name, inner := range map[string]*checker{"arrow": arrow, "task": task} {
		if !inner.arrow.outer[v] || inner.lookup("x") != c.lookup("x") || inner.cloneOwner != c.fn || inner.unsafeLevel != c.unsafeLevel {
			t.Errorf("%s lost lexical context", name)
		}
		if len(inner.loops) != 0 || len(inner.loans) != 0 || len(inner.failureFrames) != 0 ||
			len(inner.deferViews) != 0 || inner.deferDepth != 0 || len(inner.locks) != 0 ||
			inner.yieldElem != nil || inner.taskReturn != nil {
			t.Errorf("%s inherited control flow, cleanups or locks", name)
		}
		if _, moved := inner.st.moved[v]; !moved || len(inner.st.fields) != 0 {
			t.Errorf("%s must retain moves and forget field facts", name)
		}
		delete(inner.st.moved, v)
	}
	if _, moved := c.st.moved[v]; !moved || len(c.st.fields) != 1 {
		t.Error("capture changed outer flow")
	}
	if arrow.fn == c.fn || arrow.fn.Receiver != c.fn.Receiver || arrow.scope.parent != c.scope ||
		arrow.depth[v] != 0 || arrow.taskReceiptWaits != nil {
		t.Error("arrow needs its own function, scope and loop depth without task waits")
	}
	if !visible[v] || task.fn != c.fn || task.scope != c.scope || task.depth[v] != 2 ||
		task.taskReceiptWaits == nil || len(task.taskReceiptWaits) != 0 {
		t.Error("task must inherit its function and scope with fresh task waits")
	}
}

func TestFunctionEscapeDiagnosticsBeforeScopeReset(t *testing.T) {
	_, got := Check(moduleFile(t, "main.zr", `bad(Array: i32) {}
main() {
    xs: Array<i32> = []
    stdo.line(xs.len())
}`))
	if len(got) != 3 || got[0].Msg != "Array es del preludio; usa otro nombre" ||
		got[1].Msg != "tipo desconocido Array" || got[2].Msg != got[1].Msg {
		t.Fatalf("unexpected diagnostics: %v", got)
	}
}
