package rust

import (
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/internal/check"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func TestLayoutCOnSharedDisposableStruct(t *testing.T) {
	file, errs := syntax.Parse(`#[layout("c")]
struct Lease { tag: u8, value: i32 }
Lease.[dispose]() {}
main() {
  shared := ref(Lease { tag: 1, value: 2 })
  stdo.line(shared.value)
}`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	prog, errs := check.Check(file)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	code := Emit(prog, "layout_shared.zr")
	const attrs = "#[repr(C)]\n#[derive(Clone)]\n"
	if !strings.Contains(code, attrs+"struct Lease {") ||
		!strings.Contains(code, attrs+"pub(crate) struct __zr_fields_") ||
		strings.Count(code, "#[repr(C)]") != 2 {
		t.Fatal("se esperaba repr(C) en Lease y en la declaración que contiene sus campos")
	}
}
