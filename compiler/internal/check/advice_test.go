package check

import (
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func TestWarningAdvice(t *testing.T) {
	const header = `f(): i32 => 1
r(): Result<i32> { return 2, nil }
v(): Result<void> { return nil }
log(): i32 { stdo.line("effect"); return 0 }
`
	for _, tc := range []struct{ source, warning, fix string }{
		{"if log() { stdo.line(1) }", "keep the evaluation", "log(); stdo.line(1)"},
		{"defer { r() }", "unused Result; use _ :=", "defer { _ := r() }"},
		{"t := async f(); defer t.wait()", "defer { _ := t.wait() }", "t := async f(); defer { _ := t.wait() }"},
		{"async f()", "_ := (async f()).wait()", "_ := (async f()).wait()"},
		{"x, e := checked f()", "use checked({depth: 1})", "x, e := checked({depth: 1}) f()"},
		{"match 1 { 1 => r() }", "unused Result", "match 1 { 1 => { _ := r() } }"},
		{`match 1 { 1 => "x" as i32 }`, "unused Result", `match 1 { 1 => { _ := "x" as i32 } }`},
		{"t := async f(); match 1 { 1 => t.wait() }", "unused Result", "t := async f(); match 1 { 1 => { _ := t.wait() } }"},
	} {
		t.Run(tc.source, func(t *testing.T) {
			_, got := Check(moduleFile(t, "main.zr", header+"main() { "+tc.source+" }"))
			if len(got) != 1 || got[0].Severity != syntax.Warning || !strings.Contains(got[0].Msg, tc.warning) {
				t.Errorf("want only %q, got %v", tc.warning, got)
			}
			if _, got := Check(moduleFile(t, "main.zr", header+"main() { "+tc.fix+" }")); len(got) != 0 {
				t.Errorf("%s: %v", tc.fix, got)
			}
		})
	}
}

func TestBracesPreserveResult(t *testing.T) {
	for _, body := range []string{
		"result := { return v() }; _, e := result",
		"t: Async<void> = async { f() }; _ := t.wait()",
		"t: Async<void> = thread { f() }; _ := t.wait()",
		"t := fiber { f() }; e: Error? = t.wait()",
	} {
		_, got := Check(moduleFile(t, "main.zr", "f(): i32 => 1\nv(): Result<void> { return nil }\nmain() { "+body+" }"))
		if len(got) != 0 {
			t.Errorf("%s: %v", body, got)
		}
	}
}

func TestMatchDiscardAdvice(t *testing.T) {
	for _, expr := range []string{`"7" as i32`, "r()", "(r())"} {
		source := `r(): Result<i32> { return 1, nil }
main() { match 1 { 1 => match 2 { 2 => ` + expr + ` } } }`
		_, got := Check(moduleFile(t, "main.zr", source))
		fix := "=> { _ := " + expr + " }"
		if len(got) != 1 || got[0].Severity != syntax.Warning || !strings.Contains(got[0].Msg, fix) {
			t.Errorf("want %q, got %v", fix, got)
		}
		if _, got := Check(moduleFile(t, "main.zr", strings.Replace(source, "=> "+expr, fix, 1))); len(got) != 0 {
			t.Errorf("%s: %v", fix, got)
		}
	}
}
