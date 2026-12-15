package driver

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestRefsUnrelatedGenerics(t *testing.T) {
	source, err := os.ReadFile(filepath.Join(root, "protocols", "generic_iterators.zr"))
	if err != nil {
		t.Fatal(err)
	}
	expected, err := os.ReadFile(filepath.Join(root, "protocols", "generic_iterators.out"))
	if err != nil {
		t.Fatal(err)
	}
	mixed := strings.Replace(string(source), "main() {", "main() { unused := ref(0)", 1)
	code, err := CompileSource("mixed.zr", mixed)
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(code, "I: ::std::clone::Clone + 'static + crate::zr_rt::SharedValue") {
		t.Fatal("ref ajeno agregó restricciones a genéricos sin almacenamiento compartido")
	}
	out, stderr, err := runRefSource(t, mixed, "std", false)
	if err != nil || stderr != "" || out != string(expected) {
		t.Fatalf("out=%q stderr=%q error=%v", out, stderr, err)
	}
}
func TestRefsDisposableSiblingBorrows(t *testing.T) {
	source := `struct Part { n: i32 }
struct Lease { left: Part; right: Part }
Lease.[dispose]() { stdo.line("drop {left.n} {right.n}") }
change(a: &Part, b: &Part) { a.n += 1; b.n += 2 }
main() {
 lease := Lease { left: Part { n: 0 }, right: Part { n: 0 } }
 change(lease.left, lease.right)
 shared := ref(lease)
 lock(shared) { change(shared.left, shared.right) }
 stdo.line(shared.left.n + shared.right.n)
}`
	out, stderr, err := runRefSource(t, source, "std", false)
	if err != nil || stderr != "" || out != "6\ndrop 2 4\n" {
		t.Fatalf("out=%q stderr=%q error=%v", out, stderr, err)
	}
}
func TestRefsDeferTaskCapture(t *testing.T) {
	source := `main(){ n:=ref(0); defer# stdo.line("done"); t:=thread {stdo.line(n)}; t.wait() }`
	out, stderr, err := runRefSource(t, source, "std", false)
	if err != nil || stderr != "" || out != "0\ndone\n" {
		t.Fatalf("out=%q stderr=%q error=%v", out, stderr, err)
	}
}
