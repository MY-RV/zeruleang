package driver

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestRefsUnrelatedGenerics(t *testing.T) {
	mustRunner(t)
	source, err := os.ReadFile(filepath.Join(root, "protocols", "generic_iterators.zr"))
	if err != nil {
		t.Fatal(err)
	}
	expected, err := os.ReadFile(filepath.Join(root, "protocols", "generic_iterators.out"))
	if err != nil {
		t.Fatal(err)
	}
	base, err := CompileSource("mixed.zr", string(source))
	if err != nil {
		t.Fatal(err)
	}
	mixed := "import { Ref } from \"zr:sync\"\n\n" + strings.Replace(string(source), "main() {", "main() { unused := Ref:new(0)", 1)
	code, err := CompileSource("mixed.zr", mixed)
	if err != nil {
		t.Fatal(err)
	}
	for _, line := range strings.Split(base, "\n") {
		if strings.HasPrefix(line, "fn ") && strings.Contains(line, "<T:") && !strings.Contains(code, line) {
			t.Fatalf("an unrelated box changed the generic function signature: %s", line)
		}
	}
	out, stderr, err := runRefSource(t, mixed, "std", false)
	if err != nil || stderr != "" || out != string(expected) {
		t.Fatalf("out=%q stderr=%q error=%v", out, stderr, err)
	}
}
func TestRefsDisposableSiblingBorrows(t *testing.T) {
	mustRunner(t)
	source := `import { Ref } from "zr:sync"

struct Part { n: i32 }
struct Lease { left: Part; right: Part }
Lease.[dispose]() { stdo.line("drop {left.n} {right.n}") }
change(a: &Part, b: &Part) { a.n += 1; b.n += 2 }
main() {
 lease := Lease { left: Part { n: 0 }, right: Part { n: 0 } }
 change(lease.left, lease.right)
 shared := Ref:new(lease)
 lock(shared.write:{v}) { change(v.left, v.right) }
 lock(shared.read:{v}) { stdo.line(v.left.n + v.right.n) }
}`
	out, stderr, err := runRefSource(t, source, "std", false)
	if err != nil || stderr != "" || out != "6\ndrop 2 4\n" {
		t.Fatalf("out=%q stderr=%q error=%v", out, stderr, err)
	}
}
func TestRefsDeferTaskCapture(t *testing.T) {
	mustRunner(t)
	source := `import { Ref } from "zr:sync"

main(){
 n := Ref:new(0)
 defer# stdo.line("done")
 t := thread { lock(n.read:{v}) { stdo.line(v) } }
 t.wait()
}`
	out, stderr, err := runRefSource(t, source, "std", false)
	if err != nil || stderr != "" || out != "0\ndone\n" {
		t.Fatalf("out=%q stderr=%q error=%v", out, stderr, err)
	}
}
