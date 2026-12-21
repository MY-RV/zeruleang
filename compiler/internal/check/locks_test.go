package check

import (
	"testing"

	"github.com/my-rv/zeruleang/internal/syntax"
)

func TestFailedLockDoesNotRefineFlow(t *testing.T) {
	_, got := Check(moduleFile(t, "main.zr", `read(value: i32?) {
  key := ref(1)
  lock(key) {
    if value == nil { return }
    stdo.line(value + 1)
  }
  stdo.line(value + 1)
}
main() { read(nil) }`))
	if len(got) != 1 || got[0].Severity == syntax.Warning || got[0].Pos.Line != 7 ||
		got[0].Msg != "value puede estar vacío; revisa value != nil antes" {
		t.Fatalf("expected an optional value error only after lock, got %v", got)
	}
}
