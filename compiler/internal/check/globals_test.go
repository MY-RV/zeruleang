package check

import (
	"strings"
	"testing"
)

func TestGlobalReachability(t *testing.T) {
	for _, tc := range []struct{ name, source string }{
		{"callback", `aplicar(f: () => i32): i32 => f()
main() {
  stdo.line(aplicar(() => privada))
  f := () => compartida
  t := thread aplicar(f)
  _ := t.wait()
}`},
		{"interface", `interface Lectura { leer(): i32 }
struct Uno {}
struct Dos {}
Uno.leer(): i32 => privada
Dos.leer(): i32 => compartida
leer(x: Lectura): i32 => x.leer()
main() {
  stdo.line(leer(Uno {}))
  t := async leer(Dos {})
  _ := t.wait()
}`},
		{"generic", `interface Lectura { leer(): i32 }
struct Uno {}
struct Dos {}
Uno.leer(): i32 => privada
Dos.leer(): i32 => compartida
leer<T: Lectura>(x: T): i32 => x.leer()
main() {
  stdo.line(leer(Uno {}))
  t := thread leer(Dos {})
  _ := t.wait()
}`},
		{"recursion", `leer(x: i32): i32 {
  if x == 0 { return compartida }
  return leer(x - 1)
}
main() {
  stdo.line(privada)
  t := thread leer(3)
  _ := t.wait()
}`},
		{"cleanup", `struct Recurso {}
Recurso.[dispose]() { compartida += 1 }
usar<T>(x: *T) {}
main() {
  stdo.line(privada)
  t := thread usar(Recurso {})
  _ := t.wait()
}`},
		{"unknown", `lanzar(f: *() => i32): Async<i32> => thread f()
main() { stdo.line(compartida) }`},
	} {
		t.Run(tc.name, func(t *testing.T) {
			_, errs := Check(moduleFile(t, "main.zr", "privada := 0\ncompartida := 1\n"+tc.source))
			if len(errs) != 1 || !strings.Contains(errs[0].Msg, "compartida is shared") {
				t.Fatalf("expected exactly one access without a permit: %v", errs)
			}
		})
	}
}
