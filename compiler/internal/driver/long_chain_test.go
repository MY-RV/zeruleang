package driver

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

// Cada eslabón de una expresión larga debe costar lo mismo que el anterior.
// Con el trabajo duplicado por eslabón, estos programas no terminarían.
func TestLongChainsStayFast(t *testing.T) {
	repeat := func(s string, n int) string { return strings.Repeat(s, n) }
	cases := map[string]string{
		"sum":     "main() {\n  a := 1\n  stdo.line(a" + repeat(" + a", 200) + ")\n}\n",
		"text":    "main() {\n  a := \"h\"\n  stdo.line(a" + repeat(" + a", 200) + ")\n}\n",
		"unary":   "main() {\n  a := 1\n  stdo.line(" + repeat("-(", 40) + "a" + repeat(")", 40) + ")\n}\n",
		"index":   "main() {\n  xs := " + repeat("[", 12) + "1" + repeat("]", 12) + "\n  stdo.line(xs" + repeat("[0]", 12) + ")\n}\n",
		"methods": "struct C { n: i32 }\n*C.next(): C => C { n: this.n + 1 }\nmain() {\n  x := C { n: 0 }" + repeat(".next()", 40) + "\n  stdo.line(x.n)\n}\n",
		"map":     "main() {\n  xs := [1]\n  ys := xs" + repeat(".map((n) => n + 1)", 30) + "\n  stdo.line(ys[0])\n}\n",
	}
	for name, source := range cases {
		t.Run(name, func(t *testing.T) {
			file := filepath.Join(t.TempDir(), "main.zr")
			if err := os.WriteFile(file, []byte(source), 0o644); err != nil {
				t.Fatal(err)
			}
			done := make(chan error, 1)
			go func() { _, err := Compile(file); done <- err }()
			select {
			case err := <-done:
				if err != nil {
					t.Fatal(err)
				}
			case <-time.After(20 * time.Second):
				t.Fatal("the compiler did not finish: the work grows with each link")
			}
		})
	}
}
