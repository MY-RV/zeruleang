package check

import (
	"testing"

	"github.com/my-rv/zeruleang/internal/ir"
)

func TestStructAttrsOnGenericInstance(t *testing.T) {
	file := moduleFile(t, "layout.zr", `#[local]
#[layout("c")]
struct Box<T> { value: T }
struct Outer { box: Box<i32> }
main() {}`)
	prog, errs := Check(file)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	box, outer := prog.Structs[0], prog.Structs[1]
	want := ir.StructAttrs{LayoutC: true, Local: true}
	if box.Attrs != want {
		t.Fatalf("marcas de Box = %+v, se esperaba %+v", box.Attrs, want)
	}
	if outer.Attrs != (ir.StructAttrs{}) {
		t.Fatalf("Outer recibió marcas sin atributos: %+v", outer.Attrs)
	}
	instance, ok := outer.Fields[0].Type.(*ir.Struct)
	if !ok || instance.Base != box || instance.Attrs != want {
		t.Fatalf("Box<i32> no conservó las marcas de Box: %+v", instance)
	}
}
