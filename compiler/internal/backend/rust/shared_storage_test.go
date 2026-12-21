package rust

import (
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/internal/check"
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
	"github.com/my-rv/zeruleang/stdlib"
)

func TestLayoutCOnRefDisposableStruct(t *testing.T) {
	prog := checkWithRefs(t, `#[layout("c")]
struct Lease { tag: u8, value: i32 }
Lease.[dispose]() {}
main() {
  shared := Ref:new(Lease { tag: 1, value: 2 })
  _ := lock(shared.read:{v}) { stdo.line(v.value) }
}`)
	code := Emit(prog, "layout_shared.zr")
	const layout = "#[repr(C)]\n#[derive(Clone)]\nstruct Lease {\n    tag: u8,\n    value: i32,\n}"
	if !strings.Contains(code, layout) || strings.Count(code, "#[repr(C)]") != 1 {
		t.Fatal("se esperaba repr(C) en el struct que contiene los campos reales de Lease")
	}
	if !strings.Contains(code, "zrrt::refs::Ref<Lease>") || !strings.Contains(code, "impl ::std::ops::Drop for Lease") {
		t.Fatal("la caja debe contener directamente el Lease con su destructor")
	}
	for _, old := range []string{"SharedGuard", "lock_implicit", ".take()", "struct __zr_fields_"} {
		if strings.Contains(code, old) {
			t.Fatalf("se emitió %q para una caja nueva", old)
		}
	}
}

func checkWithRefs(t *testing.T, source string) *ir.Program {
	t.Helper()
	refs, _ := stdlib.Source("zr:refs")
	prelude, errs := syntax.Parse(refs)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	prelude.Package = "zr:prelude"
	file, errs := syntax.Parse(source)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	prog, errs := check.CheckProgramWithPrelude([]*syntax.File{file}, prelude)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	return prog
}
