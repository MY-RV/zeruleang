package check

import (
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

func TestNumericBinaryContextPreservesOperandType(t *testing.T) {
	p, errs := checkedSource(t, `main() {
 a := 120i8
 b := 10i8
 widened: i64 = a + b
 mixed := a + 1i64
 literal := a + 1
 }`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	body := p.Funcs[0].Body.Stmts
	widened := body[2].(*ir.Let).Value.(*ir.NumberWiden)
	if widened.T != ir.I64 || widened.X.Type() != ir.I8 {
		t.Fatalf("outer context changed typed operands: %#v", widened)
	}
	mixed := body[3].(*ir.Let).Value.(*ir.Binary)
	if mixed.T != ir.I64 || mixed.X.Type() != ir.I64 || mixed.Y.Type() != ir.I64 {
		t.Fatalf("mixed operands did not widen: %#v", mixed)
	}
	literal := body[4].(*ir.Let).Value.(*ir.Binary)
	if literal.T != ir.I8 {
		t.Fatalf("untyped literal lost operand context: %s", literal.T)
	}
}

func TestNumericMixCannotUseOuterCommonType(t *testing.T) {
	for _, source := range []string{
		`main() { a:=1i32; b:=1u32; result:i64=a+b }`,
		`main() { a:=1i32; b:=1u32; result:f64=a+b }`,
		`main() { a:=1i32; b:=1u32; result:i64=(match 0 { 0=>a; else=>a })+b }`,
	} {
		_, errs := checkedSource(t, source)
		if len(errs) != 1 || !strings.Contains(errs[0].Msg, "value, err := b as i32") {
			t.Fatalf("forbidden operands hidden by context: %v", errs)
		}
	}
}

func TestNumericAsPreservesValueOrErrorProof(t *testing.T) {
	_, errs := checkedSource(t, `take(n:i32) {}
 parse(s:text):i32?,Error? { return s as i32 }
 main() {
  n, err := parse("42")
  if err == nil { take(n) }
  converted, conversionErr := 7i64 as i32
  if converted == nil { stdo.line(conversionErr) }
 }`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	_, errs = checkedSource(t, `take(n:i32) {} main() { n,err:="42" as i32; take(n) }`)
	if len(errs) != 1 || !strings.Contains(errs[0].Msg, "may be empty") {
		t.Fatalf("unchecked conversion escaped narrowing: %v", errs)
	}
}

func TestFloatLiteralRangeAndIntegerContext(t *testing.T) {
	_, errs := checkedSource(t, `take(n:f32) {} main() {
  take(3.4028234e38)
  minimum:=1e-50f32
  huge:=1.8e308
  hugeNegative: f32=-3.5e38
  hugeInteger: f32=9999999999999999999999999999999999999999
 }`)
	if len(errs) != 3 {
		t.Fatalf("float range validation: %v", errs)
	}
	for _, err := range errs {
		if !strings.Contains(err.Msg, "does not fit in") {
			t.Fatal(errs)
		}
	}
}

// Una constante inválida se informa una sola vez, aunque se use varias veces.
func TestInvalidConstantReportedOnce(t *testing.T) {
	_, errs := checkedSource(t, "calc(): i32 => 4\nTAM! := calc()\nmain() {\n  stdo.line(TAM)\n  stdo.line(TAM + 1)\n}\n")
	if len(errs) != 1 || errs[0].Pos.Line != 2 {
		t.Fatalf("expected one error on line 2, got %v", errs)
	}
}

func TestDecimalConstantValues(t *testing.T) {
	for expr, want := range map[string]string{
		"0.1 + 0.2 == 0.3":                                "false",
		"16777216.0f32 == 16777217.0f32":                  "true",
		"(16777216.0f32 + 1.0f32) - 16777216.0f32":        "0",
		"(9007199254740992.0 + 1.0) - 9007199254740992.0": "0",
		"-1.0 * 0.0":   "-0",
		"-0.0 + -0.0":  "-0",
		"-(1.0 - 1.0)": "-0",
		"1.5 % 1.0":    "0.5",
	} {
		p, errs := checkedSource(t, "X! := "+expr+"\nmain() { x := X }")
		if len(errs) != 0 {
			t.Errorf("%s: %v", expr, errs)
			continue
		}
		ref := p.Funcs[0].Body.Stmts[0].(*ir.Let).Value.(*ir.ConstantRef)
		if got := ref.Decl.Value.(*ir.Const).Text; got != want {
			t.Errorf("%s = %s, want %s", expr, got, want)
		}
	}
}
