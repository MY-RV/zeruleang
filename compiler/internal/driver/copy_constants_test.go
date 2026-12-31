package driver

import (
	"strings"
	"testing"
)

func TestDestructureCopiesEnumCase(t *testing.T) {
	code, err := CompileSource("main.zr", `enum E { A }
E.[dispose]() {}
main() {
  p := (E.A, 1)
  a, b := p
  c, d := p
}`)
	if err != nil || strings.Count(code, "E::A => E::A") < 2 {
		t.Fatalf("expected two copies of the case: %v\n%s", err, code)
	}
}

func TestIntegerZeroWidensWithoutSign(t *testing.T) {
	code, err := CompileSource("main.zr", `A! := -0i8 * 1f32
B! := -0i32 * 1f64
main() { stdo.line(A); stdo.line(B) }`)
	if err != nil || strings.Contains(code, "-0f32") || strings.Contains(code, "-0f64") {
		t.Fatalf("expected positive zeros: %v\n%s", err, code)
	}
}

func TestDestructureBorrowedEnumCase(t *testing.T) {
	code, err := CompileSource("main.zr", `enum E { A }
E.[dispose]() {}
read(p: (E, i32)): (E, i32) => p
main() {
  p := (E.A, 1)
  a, b := read(p)
  stdo.line("{a} {b}")
}`)
	if err != nil || !strings.Contains(code, "E::A => E::A") {
		t.Fatalf("expected a copy of the borrowed case: %v\n%s", err, code)
	}
}

func TestDestructureOptionalEnumCase(t *testing.T) {
	code, err := CompileSource("main.zr", `enum E { A }
E.[dispose]() {}
main() {
  p: (E, i32)? = (E.A, 1)
  if p != nil {
    a, b := p
    c, d := p
    stdo.line("{a} {b} {c} {d}")
  }
}`)
	if err != nil || strings.Count(code, "match *((p).as_ref().unwrap()) { (ref ") != 2 {
		t.Fatalf("expected a tuple place: %v\n%s", err, code)
	}
}
