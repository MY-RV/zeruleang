package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"testing"
)

func TestV0TypesAndLiteralContext(t *testing.T) {
	p, errs := checkedSource(t, `struct Shapes {
  nested: i32[][]
  optionalArray: i32[]?
  optionalElements: i32?[]
  pairs: (i32, text)[]
  futures: Async<i32>[]
  functions: Array<() => text>
 }
 struct Label { name: text }
 Label.[text](): text { return clone this.name }
 takeSize(n: usize) { stdo.line(n) }
 echoByte(b: byte): u8 { return b }
 echoText(s: utf8): text { return s }
 main() {
  xs: Array<Array<i32>> = [[1]]
  for v, i in xs { takeSize(i); takeSize(v.len()) }
  for i in 0..xs.len() { takeSize(i); stdo.line(i < xs.len()); stdo.line(0 < i) }
  takeSize(5)
  b: byte = 255
  v: u8 = echoByte(b)
  stdo.line(v == b)
  stdo.line(echoText("hola"))
  stdo.line(Label { name: "label" })
  r: rune = 'ñ'
  stdo.line(r)
  stdo.line('\u01F600' == '😀')
  stdo.line('\n')
  stdo.line(-170141183460469231731687303715884105728i128)
  stdo.line(170141183460469231731687303715884105727i128)
  stdo.line(340282366920938463463374607431768211455u128)
  stdo.line(5isize)
  stdo.line("\u0000E9\x7F".len())
 }`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	st := p.Structs[0]
	want := []ir.Type{ir.ArrayOf(ir.ArrayOf(ir.I32)), ir.OptionalOf(ir.ArrayOf(ir.I32)), ir.ArrayOf(ir.OptionalOf(ir.I32)), ir.ArrayOf(ir.TupleOf(ir.I32, ir.String)), ir.ArrayOf(ir.AsyncOf(ir.I32))}
	for i, tpe := range want {
		if st.Fields[i].Type != tpe {
			t.Errorf("field %d: %s != %s", i, st.Fields[i].Type, tpe)
		}
	}
}

func TestV0NestedMultilineDiagnosticPosition(t *testing.T) {
	source := "main() {\n s := `\n    {`\n      {missing}\n      `}\n    `\n stdo.line(s)\n}\n"
	_, errs := checkedSource(t, source)
	if len(errs) != 1 || errs[0].Pos.Line != 4 || errs[0].Pos.Col != 8 {
		t.Fatalf("nested interpolation lost its source position: %v", errs)
	}
}
