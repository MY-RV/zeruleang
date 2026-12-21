package driver

import (
	"strings"
	"testing"
)

func TestHandleRuntime(t *testing.T) {
	for _, src := range []string{
		"main() { r := Ref:new(1) }",
		"main() { r := ref 1; s := ref(r) }",
		"a := 0\nb := 0\nmain() { lock (@a, @b) { a += 1 } }",
		"main() { i := iref 2; v := vref i }",
		"leer(p: RefLock<i32>) {}\nmain() {}",
		"escribir(p: RefLock<&i32>) {}\nmain() {}",
	} {
		out, err := compileSource("main.zr", src, Options{Runtime: "std"})
		if err != nil {
			t.Fatal(err)
		}
		if !out.NeedsZrrt || !strings.Contains(out.Code, "::zrrt::refs::") {
			t.Fatalf("falta el runtime para %s", src)
		}
		for _, old := range []string{"SharedGuard", "lock_implicit", "Storage::", "Shared<", ".take()"} {
			if strings.Contains(out.Code, old) {
				t.Fatalf("%s usa el almacenamiento anterior: %s", src, old)
			}
		}
	}
}

func TestHandlePreludeIsOptional(t *testing.T) {
	for _, src := range []string{
		"main() { stdo.line(\"Ref\") }",
		"main() { b := Box:new(3); stdo.line(b()) }",
	} {
		out, err := compileSource("main.zr", src, Options{Runtime: "std"})
		if err != nil {
			t.Fatal(err)
		}
		if out.NeedsZrrt || strings.Contains(out.Code, "RefLock") {
			t.Fatalf("sin manijas se emitió soporte de referencias para %s", src)
		}
	}
}
