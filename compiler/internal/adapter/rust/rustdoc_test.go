package rust_test

import (
	"flag"
	"strings"
	"testing"

	adapter "github.com/my-rv/zeruleang/compiler/internal/adapter/rust"
	backend "github.com/my-rv/zeruleang/compiler/internal/backend/rust"
	"github.com/my-rv/zeruleang/compiler/internal/check"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

var _ = flag.Bool("update", false, "golden update compatibility")

const api = `{
  "format_version":61, "root":0,
  "index":{
    "0":{"name":"fixture","inner":{"module":{"items":[1,2,3,4]}}},
    "1":{"name":"read_text","visibility":"public","inner":{"function":{
      "header":{"is_async":true},"sig":{
        "inputs":[["s",{"borrowed_ref":{"is_mutable":false,"type":{"primitive":"str"}}}]],
        "output":{"resolved_path":{"id":10,"args":{"angle_bracketed":{"args":[
          {"type":{"resolved_path":{"id":11}}},{"type":{"resolved_path":{"id":12}}}
        ]}}}}
      }}}},
    "2":{"name":"hidden","visibility":"default","inner":{"function":{}}},
    "3":{"name":"danger","visibility":"public","inner":{"function":{"header":{"is_unsafe":true}}}},
    "4":{"name":null,"visibility":"public","inner":{"use":{"name":"read_alias","id":1,"is_glob":false}}}
  },
  "paths":{
    "10":{"path":["core","result","Result"]},
    "11":{"path":["alloc","string","String"]},
    "12":{"path":["std","io","error","Error"]}
  }
}`

func emit(t *testing.T, data, module, src string) (string, []syntax.Error) {
	t.Helper()
	lib, err := adapter.ParseRustdoc([]byte(data), module)
	if err != nil {
		t.Fatal(err)
	}
	program, diagnostics := syntax.Parse(src)
	if len(diagnostics) > 0 {
		t.Fatal(diagnostics)
	}
	program.Path = "main.zr"
	imp := program.Imports[0]
	imp.Target, err = lib.Import(imp.Names)
	if err != nil {
		t.Fatal(err)
	}
	ir, diagnostics := check.CheckProgram([]*syntax.File{program, imp.Target})
	for _, d := range diagnostics {
		if d.Severity != syntax.Warning {
			return "", diagnostics
		}
	}
	return backend.Emit(ir, "main.zr"), nil
}

func TestAsyncResultAndPublicAlias(t *testing.T) {
	code, ds := emit(t, api, "fixture", `import { read_alias } from "rust:fixture"
main() {
  result: Result<text> = read_alias("s")
  value, err := result
  if err { stdo.line(err) }
}
`)
	if len(ds) > 0 {
		t.Fatal(ds)
	}
	for _, want := range []string{"#![forbid(unsafe_code)]", "async fn read_alias(arg0: &str)", "::fixture::read_alias(arg0).await.map_err", "::std::result::Result<String, crate::ZrError>", "rust_runtime().enter()"} {
		if !strings.Contains(code, want) {
			t.Errorf("missing %q", want)
		}
	}
}

func TestRejectUnsupportedItems(t *testing.T) {
	lib, err := adapter.ParseRustdoc([]byte(api), "fixture")
	if err != nil {
		t.Fatal(err)
	}
	for _, name := range []string{"danger", "hidden", "missing"} {
		if _, err := lib.Import([]syntax.ImportName{{Name: name}}); err == nil {
			t.Errorf("accepted %s", name)
		}
	}
	if _, err := adapter.ParseRustdoc([]byte(strings.Replace(api, `"format_version":61`, `"format_version":99`, 1)), "fixture"); err == nil {
		t.Fatal("accepted unknown schema")
	}
	for _, typ := range []string{`{"borrowed_ref":{"is_mutable":true,"type":{"primitive":"str"}}}`, `{"resolved_path":{"id":93,"path":"String"}}`} {
		data := strings.Replace(api, `{"resolved_path":{"id":11}}`, typ, 1)
		lib, err := adapter.ParseRustdoc([]byte(data), "fixture")
		if err != nil {
			t.Fatal(err)
		}
		if _, err := lib.Import([]syntax.ImportName{{Name: "read_text"}}); err == nil {
			t.Errorf("accepted unsupported return %s", typ)
		}
	}
}

func TestBorrowedAndOwnedText(t *testing.T) {
	const src = `import { read_text } from "rust:fixture"
main() {
  s := "owned"
  result := read_text(s)
  stdo.line(s)
}
`
	ownedAPI := strings.Replace(api, `{"borrowed_ref":{"is_mutable":false,"type":{"primitive":"str"}}}`, `{"resolved_path":{"id":11}}`, 1)
	for _, tc := range []struct{ data, source, want string }{
		{api, src, "read_text(&s)"},
		{ownedAPI, strings.Replace(src, "read_text(s)", "read_text(clone s)", 1), "read_text(s.clone())"},
		{ownedAPI, strings.Replace(src, "stdo.line(s)", "", 1), "read_text(s)"},
	} {
		code, ds := emit(t, tc.data, "fixture", tc.source)
		if len(ds) > 0 || !strings.Contains(code, tc.want) {
			t.Errorf("missing %s: %v", tc.want, ds)
		}
	}
}

func TestExternalNominalReexport(t *testing.T) {
	// IDs 1 and 2 mean different things in the two crates.
	const imported = `{"format_version":61,"root":0,"paths":{"2":{"path":["base","private","Clock"],"kind":"struct"}},
		"index":{"0":{"name":"sample","inner":{"module":{"items":[1]}}},
		"1":{"visibility":"public","inner":{"use":{"id":2,"name":"Timer","source":"base::Clock"}}}}}`
	const defining = `{"format_version":61,"root":0,"paths":{"3":{"path":["base","private","Clock"],"kind":"struct"}},
		"index":{"0":{"name":"base","inner":{"module":{}}},
		"8":{"name":"Raw","inner":"extern_type"},
		"1":{"inner":{"impl":{"for":{"resolved_path":{"id":3}},"items":[2]}}},
		"2":{"name":"from_ticks","visibility":"public","inner":{"function":{"sig":{"inputs":[["count",{"primitive":"u64"}]],"output":{"generic":"Self"}}}}},
		"3":{"name":"Clock","inner":{"struct":{"impls":[1]}}}}}`
	lib, err := adapter.ParseRustdoc([]byte(imported), "sample")
	if err != nil {
		t.Fatal(err)
	}
	names := []syntax.ImportName{{Name: "Timer"}}
	if _, err := lib.Import(names); err == nil || !strings.Contains(err.Error(), "missing API for base") {
		t.Fatalf("expected missing defining crate, got %v", err)
	}
	f, err := lib.ImportWithExternal(names, func(crate string) (*adapter.Library, error) {
		if crate != "base" {
			t.Fatalf("unexpected defining crate %q", crate)
		}
		return adapter.ParseRustdoc([]byte(defining), crate)
	})
	if err != nil {
		t.Fatal(err)
	}
	if len(f.Structs) != 1 || f.Structs[0].RustPublic != "sample::Timer" || f.Structs[0].RustPath != "base::private::Clock" || len(f.Funcs) != 1 {
		t.Fatalf("expected re-exported nominal and its associated function, got %#v", f)
	}
	fn := f.Funcs[0]
	if !fn.Associated || fn.Receiver != "Timer" || fn.Name != "from_ticks" || fn.Params[0].Type.Name != "u64" || fn.Ret.RustPath != f.Structs[0].RustPath {
		t.Fatalf("wrong constructor signature: %#v", fn)
	}
}
