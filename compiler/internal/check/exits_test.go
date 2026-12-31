package check

import (
	"flag"
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
	"strings"
	"testing"
)

// Accept the repository-wide golden update command; this package has no goldens.
var _ = flag.Bool("update", false, "golden update compatibility")

func checkedSource(t *testing.T, src string) (*ir.Program, []syntax.Error) {
	t.Helper()
	f, errs := syntax.Parse(src)
	if len(errs) > 0 {
		t.Fatalf("parse: %v", errs)
	}
	f.Path = "test.zr"
	p, diagnostics := Check(f)
	var errors []syntax.Error
	for _, d := range diagnostics {
		if d.Severity != syntax.Warning {
			errors = append(errors, d)
		}
	}
	return p, errors
}

func TestScopeExitsAndFailureIR(t *testing.T) {
	p, errs := checkedSource(t, `struct Address { city?: text }
struct User { addr: Address? }
choose(n: i32): text {
 value := if#choice n > 0 { if n == 2 { return#choice "two" }; return "positive" } elif n < 0 => raise "negative" else => "zero"
 return value
} rescue(e) { return "recovered" }
main() {
 u: User? = nil
 name := u?.addr?.city
 n, err := checked { return 7 }
 if err == nil { stdo.line(n + 1) }
 if#stop true { return#stop }
 #outer { defer#outer { stdo.line("done") }; return#outer }
 match#pick 1 { 1 => { break#pick }; else => stdo.line("x") }
 for#rows i in 0..2 { for j in 0..2 { defer#rows { stdo.line(j) } } }
 stdo.line(choose(2))
}`)
	if len(errs) > 0 {
		t.Fatal(errs)
	}
	fn := p.Funcs[0]
	if fn.Body.Rescue == nil || fn.Body.Rescue.Error.Type != p.Error {
		t.Fatal("function rescue lost")
	}
	value := fn.Body.Stmts[0].(*ir.Let).Value.(*ir.BlockExpr)
	if value.Type() != ir.String {
		t.Fatalf("if value type: %s", value.Type())
	}
	main := p.Funcs[1]
	chain := main.Body.Stmts[1].(*ir.Let).Value
	if chain.Type() != ir.OptionalOf(ir.String) {
		t.Fatalf("chain type: %s", chain.Type())
	}
	pair := main.Body.Stmts[2].(*ir.Destructure).Value.(*ir.ResultOpen).X.(*ir.Checked)
	if pair.T != ir.I32 {
		t.Fatalf("checked type: %s", pair.T)
	}
}

func TestFailureDiagnostics(t *testing.T) {
	cases := []struct{ src, want string }{
		{`main() { x: i32 = if true { return 1 } }`, "missing return"},
		{`main() { if true { return#missing } }`, "no enclosing scope"},
		{`main() { x := if true => 1 else => "x" }`, "expected text"},
		{`main() { raise 1 }`, "raise needs"},
		{`main() { x := checked: i32 { stdo.line("x") } }`, "missing return"},
		{`main() { x := 1; stdo.line(x?.a) }`, "?. needs an optional"},
		{`main() { defer { return 1 } }`, "return cannot cross the defer boundary; defer runs on scope exit"},
	}
	for _, tt := range cases {
		t.Run(tt.want, func(t *testing.T) {
			_, errs := checkedSource(t, tt.src)
			found := false
			for _, e := range errs {
				found = found || strings.Contains(e.Msg, tt.want)
			}
			if !found {
				t.Fatalf("want %q, got %v", tt.want, errs)
			}
		})
	}
}

func TestValuedBlockPartialReturnsAndDivergence(t *testing.T) {
	cases := []struct {
		name, expr string
		want       ir.Type
	}{
		{"scope_partial", `{ if true { return 1 } }`, ir.OptionalOf(ir.I32)},
		{"if_partial", `if true { return 1 }`, ir.OptionalOf(ir.I32)},
		{"for_partial", `for n in [1] { return n }`, ir.OptionalOf(ir.I32)},
		{"match_partial", `match 1 { 1 => 4; else => {} }`, ir.OptionalOf(ir.I32)},
		{"scope_loop", `{ for {} }`, ir.Never},
		{"scope_raise", `{ raise "failure" }`, ir.Never},
		{"if_raises", `if true => raise "first" else => raise "second"`, ir.Never},
		{"for_raise", `for { raise "failure" }`, ir.Never},
		{"match_raises", `match true { true => raise "first"; false => raise "second" }`, ir.Never},
		{"nested_return_then_loop", `{ { return# }; for {} }`, ir.Never},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			p, errs := checkedSource(t, "main() { x := "+tc.expr+" }")
			if len(errs) != 0 {
				t.Fatal(errs)
			}
			value := p.Funcs[0].Body.Stmts[0].(*ir.Let).Value
			if value.Type() != tc.want {
				t.Fatalf("expected %s, got %s", tc.want, value.Type())
			}
		})
	}
}

func TestDeferCapturesAndMoves(t *testing.T) {
	p, errs := checkedSource(t, `main() {
 n := 1
 defer { stdo.line(n) }
 n = 2
 for#files i in 0..2 { for j in 0..2 { t := "{j}"; defer#files { stdo.line(t) } } }
}`)
	if len(errs) > 0 {
		t.Fatal(errs)
	}
	body := p.Funcs[0].Body
	d := body.Stmts[1].(*ir.Defer)
	if len(d.Captures) != 1 || len(d.Moves) != 0 || d.Target != body.Label {
		t.Fatalf("live defer: %+v", d)
	}
	loop := body.Stmts[3].(*ir.Loop)
	inner := loop.Body.Stmts[0].(*ir.Loop)
	d = inner.Body.Stmts[1].(*ir.Defer)
	if len(d.Moves) != 1 || d.Target != loop.Label {
		t.Fatalf("moved defer: %+v", d)
	}
	_, errs = checkedSource(t, `main() { s := "x"; defer { stdo.line(s) }; x := s }`)
	if len(errs) == 0 || !strings.Contains(errs[0].Msg, "pending defer") {
		t.Fatalf("deferred move allowed: %v", errs)
	}
}

func TestFailureScopeAndFlowSafety(t *testing.T) {
	cases := []struct{ src, want string }{
		{`main() { x := { inner := 1; raise "x" } rescue(e) { return inner } }`, "inner does not exist"},
		{`main() { x:i32?=1; if x!=nil { { x=nil; raise "x" } rescue(e) { stdo.line(x+1) } } }`, "may be empty"},
		{`main() { s:="x"; match true { true=>{ t:=s; raise "x" }; else=>{} } rescue(e) { stdo.line(s) } }`, "no longer has a value"},
		{`main() { x:i32?=1; if x!=nil { defer { stdo.line(x+1) } } }`, "may be empty"},
		{`main() { x:i32?=1; if x!=nil { { defer { x=nil } }; stdo.line(x+1) } }`, "may be empty"},
		{`main() { partial: i32 = { if true { return 1 } }; infinite:i32={ for {} } }`, "missing return"},
	}
	for _, tt := range cases {
		_, errs := checkedSource(t, tt.src)
		found := false
		for _, e := range errs {
			found = found || strings.Contains(e.Msg, tt.want)
		}
		if !found {
			t.Fatalf("want %q for %s, got %v", tt.want, tt.src, errs)
		}
	}
}

func TestCheckedContextAndValueOrErrorHandlers(t *testing.T) {
	p, errs := checkedSource(t, `f():i64?,Error? { return checked { return 1 } }
g():i32?,Error? { return 1,nil } rescue(e) { return nil,nil }
h(c:bool):i32?,Error? { if#x c { return# nil,nil }; return 1,nil }
main() {}`)
	if len(errs) > 0 {
		t.Fatal(errs)
	}
	if p.Funcs[0].Body.Stmts[0].(*ir.Return).Value.(*ir.ResultOpen).X.(*ir.Checked).T != ir.I64 {
		t.Fatal("checked lost contextual type")
	}
	if p.Funcs[1].ValueOrError || p.Funcs[2].ValueOrError {
		t.Fatal("invalid rescue/function exit verified as value-or-error")
	}
}

func TestDeferredViewsAndIterationLifetimes(t *testing.T) {
	p, errs := checkedSource(t, `struct S { word:text }
main() {
 s:="hello"
 { defer { taken:=clone s; stdo.line(taken) } }
 stdo.line(s)
 for#items i in 0..2 { t:="x"; defer#items { stdo.line(t); stdo.line(i) } }
 defer { defer { stdo.line("nested") } }
 u:S?=S {word:"v"}
 if u!=nil { t:=(u)?.word; stdo.line(t);stdo.line(u.word) }
}`)
	if len(errs) > 0 {
		t.Fatal(errs)
	}
	body := p.Funcs[0].Body
	block := body.Stmts[1].(*ir.ExprStmt).X.(*ir.BlockExpr)
	d := block.Body.Stmts[0].(*ir.Defer)
	if _, ok := d.Body.Stmts[0].(*ir.Let).Value.(*ir.Clone); !ok {
		t.Fatal("defer consumed live owner")
	}
	loop := body.Stmts[3].(*ir.Loop)
	d = loop.Body.Stmts[1].(*ir.Defer)
	if len(d.Moves) != 2 {
		t.Fatalf("iteration captures not moved: %+v", d)
	}
	cond := body.Stmts[6].(*ir.If)
	field := cond.Then.Stmts[0].(*ir.Let).Value.(*ir.OptionalField)
	if _, ok := field.X.(*ir.VarRef); !ok {
		t.Fatalf("optional view was rebuilt and could move owner: %T", field.X)
	}
}

func TestDeferredBoundaryAndLocalControl(t *testing.T) {
	_, errs := checkedSource(t, `main() { defer { for i in 0..2 { break }; match true { true=>{break};else=>{} }; x:={ return 1 };stdo.line(x);defer {stdo.line("ok")} } }`)
	if len(errs) > 0 {
		t.Fatal(errs)
	}
	_, errs = checkedSource(t, `main() { #outer {defer {defer#outer {stdo.line("x")}}} }`)
	found := false
	for _, e := range errs {
		found = found || strings.Contains(e.Msg, "cannot cross another defer")
	}
	if !found {
		t.Fatalf("crossing deferred boundary accepted: %v", errs)
	}
}

func TestSwitchRescuePreservesBranchDivergence(t *testing.T) {
	p, errs := checkedSource(t, `main() {
  value := match true { true => 1; false => 0 } rescue => 2
  stdo.line(value)
 }`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	sw := p.Funcs[0].Body.Stmts[0].(*ir.Let).Value.(*ir.Switch)
	for i, branch := range sw.Branches {
		if !branch.Body.Diverges {
			t.Errorf("branch %d can incorrectly fall through after its value or rescue return", i)
		}
	}
}
