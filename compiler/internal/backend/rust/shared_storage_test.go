package rust

import (
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/compiler/internal/check"
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
	"github.com/my-rv/zeruleang/compiler/stdlib"
)

func TestLayoutCOnRefDisposableStruct(t *testing.T) {
	prog := checkWithRefs(t, `import { Ref } from "zr:sync"

#[layout("c")]
struct Lease { tag: u8, value: i32 }
Lease.[dispose]() {}
main() {
  shared := Ref:new(Lease { tag: 1, value: 2 })
  _ := lock(shared.read:{v}) { stdo.line(v.value) }
}`)
	code := Emit(prog, "layout_shared.zr")
	const layout = "#[repr(C)]\n#[derive(Clone)]\nstruct Lease {\n    tag: u8,\n    value: i32,\n}"
	if !strings.Contains(code, layout) || strings.Count(code, "#[repr(C)]") != 1 {
		t.Fatal("expected repr(C) on the struct containing the actual Lease fields")
	}
	if !strings.Contains(code, "zrrt::refs::Ref<Lease>") || !strings.Contains(code, "impl ::std::ops::Drop for Lease") {
		t.Fatal("the box must hold the Lease directly with its destructor")
	}
	for _, old := range []string{"SharedGuard", "lock_implicit", ".take()", "struct __zr_fields_"} {
		if strings.Contains(code, old) {
			t.Fatalf("emitted %q for a new box", old)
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

func TestHandleAliases(t *testing.T) {
	p := checkWithRefs(t, `import { Ref as Caja, IRef as Fija, VRef as Vista, RefLock as Puerto,
  Lock as Llaves, LockKey as Llave, LockToken as Permiso, ActiveLock as Activo,
  LockOptions as Opciones, Lockeable as Contrato, MustLock as Protegido } from "zr:sync"
struct Ref { n: i32 }
struct Lock { n: i32 }
struct Lockeable { n: i32 }
struct Par: Protegido<&i32> { n: i32 }
pub Par.[lock](opciones: Opciones): Result<Activo> => Llaves:keys(@this.n).lock(opciones)
leer(p: Puerto<i32>) { _ := lock p { stdo.line(p.v) } }
probar(p: Contrato) { _ := lock p {} }
usar(k: Llave, t: @Permiso) { stdo.line(k.anyPoisoned()) }
main() {
  x := Ref { n: 1 }
  y := Lock { n: x.n }
  z := Lockeable { n: y.n }
  r: Caja<i32> = ref z.n
  i: Fija<i32> = iref 2
  v: Vista<i32> = Vista:new(i)
  leer(v.read)
  probar(r.read)
  _ := lock r.write as {key, token} { usar(key, token) }
}`)
	code := Emit(p, "alias.zr")
	for _, want := range []string{"struct Ref {", "struct Lock {", "struct Lockeable {", "::zrrt::refs::Ref<i32>", "::zrrt::refs::IRef<i32>", "::zrrt::refs::VRef<i32>"} {
		if !strings.Contains(code, want) {
			t.Errorf("%q missing from the Rust", want)
		}
	}
	if strings.Contains(code, "trait Lockeable {") {
		t.Error("the native contract shadows struct Lockeable")
	}
}
