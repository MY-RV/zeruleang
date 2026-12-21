package check

import (
	"testing"

	"github.com/my-rv/zeruleang/internal/ir"
)

func TestStructAttrsOnGenericInstance(t *testing.T) {
	file := moduleFile(t, "layout.zr", `#[sglthrd]
#[layout("c")]
struct Caja<T> { value: T }
struct Outer { box: Caja<i32> }
main() {}`)
	prog, errs := Check(file)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	box, outer := prog.Structs[0], prog.Structs[1]
	want := ir.StructAttrs{LayoutC: true, SingleThread: true}
	if box.Attrs != want {
		t.Fatalf("marcas de Caja = %+v, se esperaba %+v", box.Attrs, want)
	}
	if outer.Attrs != (ir.StructAttrs{}) {
		t.Fatalf("Outer recibió marcas sin atributos: %+v", outer.Attrs)
	}
	instance, ok := outer.Fields[0].Type.(*ir.Struct)
	if !ok || instance.Base != box || instance.Attrs != want {
		t.Fatalf("Caja<i32> no conservó las marcas de Caja: %+v", instance)
	}
}
