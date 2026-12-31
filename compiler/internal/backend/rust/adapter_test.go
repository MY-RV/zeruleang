package rust

import (
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/compiler/internal/adapter"
	"github.com/my-rv/zeruleang/compiler/internal/check"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Exercise the compiler contract without depending on how rustdoc describes
// this particular Rust package. One call consumes a fallible opaque value,
// another passes a zerulean callback that suspends back into a Rust executor.
func TestInlineNativeCalls(t *testing.T) {
	const source = `import { Handle, register, callback } from "rust:library"
answer(): text { t := async { return "ready" }; value, err := t.wait(); if err != nil { raise err }; return value }
main() {
  handle, err := Handle:open("test")
  if err != nil { raise err }
  app := register(handle, callback(answer))
  app.change()
  app.inspect()
  app.finish()
}
`
	const owner = "library::private::Handle"
	arg := func(name, typ, mode string) *syntax.Param {
		return &syntax.Param{Name: name, Type: &syntax.TypeExpr{Name: typ, Mark: mode}}
	}
	generic := adapter.Input{Generic: true}
	lib := &syntax.File{Package: "rust:library", Path: "rust:library",
		Structs: []*syntax.StructDecl{{Name: "Handle", RustPath: owner, RustPublic: "library::Handle", Vis: "pub"}},
		Funcs: []*syntax.FuncDecl{
			{Name: "open", Receiver: "Handle", Associated: true, Vis: "pub", Params: []*syntax.Param{arg("a", "void", "*")}, Ret: &syntax.TypeExpr{Name: "Result", Args: []*syntax.TypeExpr{{RustPath: owner}}}, Bridge: &adapter.Call{Path: "library::Handle::open", Async: true, Result: true, Inputs: []adapter.Input{generic}}},
			{Name: "callback", Vis: "pub", Params: []*syntax.Param{arg("f", "void", "*")}, Ret: &syntax.TypeExpr{RustPath: "library::HiddenCallback"}, Bridge: &adapter.Call{Path: "library::callback", Inputs: []adapter.Input{{Generic: true, Future: true}}}},
			{Name: "register", Vis: "pub", Params: []*syntax.Param{arg("a", "void", "*"), arg("b", "void", "*")}, Ret: &syntax.TypeExpr{RustPath: owner}, Bridge: &adapter.Call{Path: "library::register", Inputs: []adapter.Input{generic, generic}}},
		},
	}
	for _, op := range []struct{ name, mode string }{{"change", "&"}, {"inspect", ""}, {"finish", "*"}} {
		lib.Funcs = append(lib.Funcs, &syntax.FuncDecl{Name: op.name, Receiver: "Handle", ReceiverMark: op.mode, Vis: "pub", Bridge: &adapter.Call{Path: "library::Handle::" + op.name}})
	}
	for _, tc := range []struct{ name, binding, use, expected string }{
		{"named", "", "answer", "move || async move { (answer)().await }"},
		{"local named function", "handler := answer;", "handler", "async move { __zr_rust_fn_"},
		{"capturing closure", `msg := "hello"; handler := () => "{msg}";`, "handler", "::std::sync::Arc::clone("},
		{"suspending closure", `handler := () => { t := async { return 1 }; n, fail := t.wait(); if fail != nil {raise fail}; return "{n}" };`, "handler", ".call(()).await"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			main, parseErrors := syntax.Parse(strings.Replace(strings.Replace(source, "app := register", tc.binding+" app := register", 1), "callback(answer)", "callback("+tc.use+")", 1))
			if len(parseErrors) > 0 {
				t.Fatal(parseErrors)
			}
			main.Path = "main.zr"
			main.Imports[0].Target = lib
			p, ds := check.CheckProgram([]*syntax.File{main, lib})
			for _, d := range ds {
				if d.Severity != syntax.Warning {
					t.Fatal(ds)
				}
			}
			out := EmitArtifact(p, "main.zr", Options{})
			if tc.name == "local named function" && !strings.Contains(out.Code, "pub(crate) trait Arrow<") {
				t.Fatal("missing awaitable callback support")
			}
			for _, want := range []string{"::library::Handle::open(", "::library::register((handle).unwrap(),", tc.expected, "::library::Handle::change(&mut app)", "::library::Handle::inspect(&app)", "::library::Handle::finish(app)", "let mut app: _ ="} {
				if !strings.Contains(out.Code, want) {
					t.Errorf("missing %s in main:\n%s", want, out.Code[strings.LastIndex(out.Code, "fn zr_main("):])
				}
			}
			if strings.Contains(out.Code, "struct Handle") || strings.Contains(out.Code, "::private::Handle") {
				t.Error("opaque type reconstructed or private definition path leaked")
			}
			if !out.NeedsTokio || len(out.RustCalls) != 6 {
				t.Fatalf("wrong runtime or call sites: %+v", out.RustCalls)
			}
			for _, r := range out.CallRanges {
				site := out.RustCalls[r.Call]
				if site.File != "main.zr" || site.Line < 4 || site.Col < 3 || !strings.Contains(out.Code[r.Start:r.End], site.Path) {
					t.Errorf("wrong range %+v for %+v", r, site)
				}
			}
			if len(out.CallRanges) != len(out.RustCalls) {
				t.Fatalf("missing call ranges %+v", out.CallRanges)
			}
		})
	}
}
