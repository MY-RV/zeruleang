package check

import (
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
	"github.com/my-rv/zeruleang/compiler/stdlib"
)

func TestPointerPlaces(t *testing.T) {
	prog, errs := checkedSource(t, `struct Caja { textos: text[] }
pasar<T>(p: @T): @T { return p }
cambiar(s: &text) { s.push("!") }
leer(n: i32): i32 {
 p := pasar(@n)
 return unsafe { return p@ }
}
main() {
 caja := Caja { textos: ["a"] }
 p := pasar(@caja)
 unsafe {
  cambiar(p@.textos[0])
  p@.textos[0] = clone p@.textos[0]
  q := @p@.textos[0]
  stdo.line(q@)
 }
 stdo.line(leer(1))
}`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	for _, fn := range prog.Funcs {
		if fn.Name == "leer" {
			if !fn.Params[0].Reassigned || fn.Body.Stmts[0].(*ir.Let).Var.Type != ir.PointerOf(ir.I32) {
				t.Fatal("parameter storage or @T inference")
			}
		}
	}
}

func TestPointerMoveFromProjection(t *testing.T) {
	_, errs := checkedSource(t, `struct Caja { textos: text[] }
main() {
 caja := Caja { textos: ["a"] }
 p := @caja
 unsafe { s := p@.textos[0]; stdo.line(s) }
}`)
	if len(errs) != 1 || !strings.Contains(errs[0].Msg, "cannot move text through an address") {
		t.Fatal(errs)
	}
}

func TestRawMemoryLayout(t *testing.T) {
	pair := func(a, b ir.Type) *ir.Struct {
		return &ir.Struct{Attrs: ir.StructAttrs{LayoutC: true}, Fields: []*ir.Field{{Type: a}, {Type: b}}}
	}
	for _, test := range []struct {
		typ  ir.Type
		want memoryLayout
	}{
		{pair(ir.U32, ir.U8), memoryLayout{8, 4, false, true}},
		{pair(ir.U8, ir.U32), memoryLayout{8, 4, false, true}},
		{pair(ir.Rune, ir.F32), memoryLayout{8, 4, true, false}},
		{ir.FixedArrayOf(pair(ir.U8, ir.U64), ir.ArrayLength(3)), memoryLayout{48, 8, false, true}},
		{pair(ir.PointerOf(ir.String), ir.U64), memoryLayout{16, 8, true, false}},
		{ir.FixedArrayOf(ir.U64, ir.ArrayLength(1<<62)), memoryLayout{}},
		{pair(ir.Usize, ir.String), memoryLayout{}},
		{ir.UninitOf(ir.U32), memoryLayout{}},
	} {
		if got := rawLayout(test.typ); got != test.want {
			t.Errorf("%v: %v, expected %v", test.typ, got, test.want)
		}
	}
}

func TestRawByteViewOrigins(t *testing.T) {
	main := moduleFile(t, "main.zr", `import { mem } from "zr:memory"
main() {
 x := 1
 p := @x
 unsafe({level:"unstructured"}) {
  a := mem.bytes(@x)
  x = 2
  stdo.line(a[0])
  b := mem.bytes(p.add(0))
  p = @x
  stdo.line(b[0])
 }
}`)
	source, _ := stdlib.Source(ir.MemoryModule)
	memory := moduleFile(t, "zr:memory.zr", source)
	memory.Package = ir.MemoryModule
	main.Imports[0].Target = memory
	_, errs := CheckProgram([]*syntax.File{main, memory})
	if len(errs) != 2 || !strings.Contains(errs[0].Msg, "x has an active borrowed view") || !strings.Contains(errs[1].Msg, "p has an active borrowed view") {
		t.Fatal(errs)
	}
}
