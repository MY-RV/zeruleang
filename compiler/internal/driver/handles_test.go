package driver

import (
	"strings"
	"testing"
)

func TestHandleRuntime(t *testing.T) {
	for _, src := range []string{
		"import { Ref } from \"zr:sync\"\n\nmain() { r := Ref:new(1) }",
		"main() { r := ref 1; s := ref(r) }",
		"a := 0\nb := 0\nmain() { lock (@a, @b) { a += 1 } }",
		"main() { i := iref 2; v := vref i }",
		`main() {
  r := ref 1
  _ := lock r.write as {key, token, release} {
    r.write.v += 1
    stdo.line(key.anyPoisoned())
    _ := lock(r.read, {token}) { stdo.line(r.read.v) }
    release()
  }
}`,
		"import { RefLock } from \"zr:sync\"\n\nleer(p: RefLock<i32>) {}\nmain() {}",
		"import { RefLock } from \"zr:sync\"\n\nescribir(p: RefLock<&i32>) {}\nmain() {}",
	} {
		out, err := compileSource("main.zr", src, Options{Runtime: "std"})
		if err != nil {
			t.Fatal(err)
		}
		if !out.NeedsZrrt || !strings.Contains(out.Code, "::zrrt::refs::") {
			t.Fatalf("missing runtime for %s", src)
		}
		for _, old := range []string{"SharedGuard", "lock_implicit", "Storage::", "Shared<", ".take()"} {
			if strings.Contains(out.Code, old) {
				t.Fatalf("%s uses the previous storage layout: %s", src, old)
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
			t.Fatalf("reference support was emitted without handles for %s", src)
		}
	}
}
