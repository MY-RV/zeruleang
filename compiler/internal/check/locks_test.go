package check

import (
	"testing"

	"github.com/my-rv/zeruleang/internal/syntax"
	"github.com/my-rv/zeruleang/stdlib"
)

func TestFailedLockDoesNotRefineFlow(t *testing.T) {
	refs, _ := stdlib.Source("zr:refs")
	prelude := moduleFile(t, "refs.zr", refs)
	prelude.Package = "zr:prelude"
	main := moduleFile(t, "main.zr", `read(value: i32?) {
  key := Ref:new(1)
  lock(key.read) {
    if value == nil { return }
    stdo.line(value + 1)
  }
  stdo.line(value + 1)
}
main() { read(nil) }`)
	_, got := CheckProgramWithPrelude([]*syntax.File{main}, prelude)
	if len(got) != 1 || got[0].Severity == syntax.Warning || got[0].Pos.Line != 7 ||
		got[0].Msg != "value puede estar vacío; revisa value != nil antes" {
		t.Fatalf("expected an optional value error only after lock, got %v", got)
	}
}
