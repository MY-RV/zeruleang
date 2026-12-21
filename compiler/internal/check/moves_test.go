package check

import (
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/internal/syntax"
)

func TestTransferPurpose(t *testing.T) {
	for _, tt := range []struct {
		name, source, wantError string
	}{
		{"optional argument then assignment", `take(value: *text?) {}
main() {
  x := "a"
  take(x)
  stdo.line(x)
  y: text? = x
  stdo.line(x)
  stdo.line(y)
}`, "x ya no tiene valor: se movió a y (línea 6)"},
		{"fixed array and text in optionals", `take(a: *text[1]?, b: *text?) {}
main() {
  xs: text[1] = ["a"]
  x := "b"
  take(xs, x)
  stdo.line(x)
  stdo.line(xs.len())
}`, "xs ya no tiene valor: se movió a take() (línea 5)"},
		{"escaping capture then field", `struct Caja { item: text }
main() {
  x := "a"
  fs: Array<() => text> = []
  fs.push(() => "{x}")
  stdo.line(x)
  box := Caja { item: x }
  stdo.line(x)
  stdo.line(box.item)
}`, "x ya no tiene valor: se movió a el campo item (línea 7)"},
		{"function named dispose", `dispose(value: *text) {}
main() {
  x := "a"
  dispose(x)
  stdo.line(x)
  y := "b"
  defer { stdo.line(y); stdo.line("ok") }
  dispose(y)
}`, "y tiene un defer pendiente; usa dispose() después de esa limpieza"},
	} {
		t.Run(tt.name, func(t *testing.T) {
			_, got := Check(moduleFile(t, "moves.zr", tt.source))
			if len(got) != 2 {
				t.Fatalf("expected a copy warning and a move error, got %v", got)
			}
			if got[0].Severity != syntax.Warning || !strings.HasPrefix(got[0].Msg, "x se clona en la línea ") {
				t.Errorf("expected a copy warning for x, got %v", got[0])
			}
			if got[1].Severity == syntax.Warning || !strings.HasPrefix(got[1].Msg, tt.wantError) {
				t.Errorf("expected error %q, got %v", tt.wantError, got[1])
			}
		})
	}
}
