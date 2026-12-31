package rust

import (
	"fmt"
	"github.com/my-rv/zeruleang/compiler/internal/check"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
	"strings"
	"testing"
)

func TestEnumDataUsesOneStaticTableWithBorrowedTextAndArrays(t *testing.T) {
	f, errs := syntax.Parse(`enum Info {
  title: text
  nums: i32[]
  A = { title: "hello", nums: [3, 4] }
  B = { title: "bye", nums: [] }
 }
 enum Code { Ok = 200 }
 main() {
  stdo.line(Info.A().title)
  stdo.line(Info.A().nums[1])
  stdo.line(Info.A().nums.cap())
  stdo.line(Code.Ok())
  x, err := Info:fromValue(Info.A())
  if err == nil { stdo.line(x) }
 }`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	p, errs := check.Check(f)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	code := Emit(p, "table.zr")
	for _, want := range []string{"#[repr(u8)]", "static DATA: [(&'static str, &'static [i32]); 2]", "(\"hello\", &[3, 4])", "_static(&(Info::"} {
		if !strings.Contains(code, want) {
			t.Fatalf("missing %q:\n%s", want, code)
		}
	}
	main := code[strings.Index(code, "fn main() {"):]
	for _, allocation := range []string{"String::from", "vec![", ".to_owned()", ".collect()", ".capacity()"} {
		if strings.Contains(main, allocation) {
			t.Fatalf("direct table read/lookup allocates with %s:\n%s", allocation, main)
		}
	}
}

func TestEnumOwnedDataEvaluatesCaseExpressionOnce(t *testing.T) {
	f, errs := syntax.Parse(`enum Info {
  title: text
  n: i32
  A = { title: "hello", n: 1 }
 }
 choose(): Info { return Info.A }
 main() { data := choose()(); stdo.line(data.title) }`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	p, errs := check.Check(f)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	code := Emit(p, "enum-evaluation.zr")
	main := code[strings.Index(code, "fn main() {"):]
	if strings.Count(main, "choose()") != 1 {
		t.Fatalf("case expression evaluated repeatedly:\n%s", main)
	}
}

func TestEnumStaticLookupComparesWideDataFieldByField(t *testing.T) {
	var fields, values []string
	for i := 0; i < 13; i++ {
		fields = append(fields, fmt.Sprintf("f%d: i32", i))
		values = append(values, fmt.Sprintf("f%d: %d", i, i))
	}
	source := "enum Wide {\n" + strings.Join(fields, "\n") + "\nA = {" + strings.Join(values, ", ") + "}\n}\nmain() { value, err := Wide:fromValue(Wide.A()); if err == nil { stdo.line(value) } }"
	f, errs := syntax.Parse(source)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	p, errs := check.Check(f)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	code := Emit(p, "wide-enum.zr")
	if strings.Contains(code, "if *value ==") || !strings.Contains(code, "((*value)).12 ==") {
		t.Fatalf("wide static table data requires fieldwise comparison:\n%s", code)
	}
}
