package driver

import (
	"encoding/json"
	"fmt"
	"path/filepath"
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/internal/backend/rust"
	"github.com/my-rv/zeruleang/internal/check"
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// Keep the native-boundary integration check beside Runner: no host Rust tool runs.
func nativeBoundaryAPI(t *testing.T) *rust.Library {
	t.Helper()
	type node = map[string]any
	primitive := func(name string) node { return node{"primitive": name} }
	resolved := func(key int, name string, args ...any) node {
		var types []any
		for _, arg := range args {
			types = append(types, node{"type": arg})
		}
		return node{"resolved_path": node{"id": key, "path": name, "args": node{"angle_bracketed": node{"args": types}}}}
	}
	view := node{"borrowed_ref": node{"type": primitive("str"), "is_mutable": false, "lifetime": nil}}
	stringType := resolved(900, "String")
	result := func(value any) node { return resolved(902, "Result", value, stringType) }
	maybe := resolved(901, "Option", view)
	index := node{}
	paths := node{
		"900": node{"path": []string{"alloc", "string", "String"}},
		"901": node{"path": []string{"core", "option", "Option"}},
		"902": node{"path": []string{"core", "result", "Result"}},
	}
	var exports []int
	add := func(name string, inner node) {
		key := len(exports) + 1
		exports = append(exports, key)
		index[fmt.Sprint(key)] = node{"name": name, "visibility": "public", "inner": inner}
		paths[fmt.Sprint(key)] = node{"path": []string{"fixture", name}}
	}
	function := func(input, output any) node {
		return node{"function": node{"sig": node{"inputs": []any{[]any{"value", input}}, "output": output}, "header": node{"is_async": false}}}
	}
	add("held", function(view, result(view)))
	add("maybe", function(view, maybe))
	add("accept_result", function(result(view), primitive("bool")))
	add("accept_maybe", function(maybe, primitive("bool")))
	add("NAME", node{"constant": node{"type": view}})
	add("NUMBER", node{"constant": node{"type": result(primitive("u32"))}})
	index["0"] = node{"inner": node{"module": node{"items": exports}}}
	data, err := json.Marshal(node{"format_version": rust.RustdocFormatVersion, "root": 0, "index": index, "paths": paths})
	if err != nil {
		t.Fatal(err)
	}
	lib, err := rust.ParseRustdoc(data, "fixture")
	if err != nil {
		t.Fatal(err)
	}
	return lib
}

func TestNativeOpaqueCompilerCheck(t *testing.T) {
	runner := mustRunner(t)
	lib := nativeBoundaryAPI(t)
	native := `
mod fixture {
    pub fn held(text: &str) -> Result<&str, String> { Ok(text) }
    pub fn maybe(text: &str) -> Option<&str> { Some(text) }
    pub fn accept_result(value: Result<&str, String>) -> bool { value.is_ok() }
    pub fn accept_maybe(value: Option<&str>) -> bool { value.is_some() }
    pub const NAME: &str = "native";
    pub const NUMBER: Result<u32, String> = Ok(42);
}
`
	for _, tt := range []struct{ name, src, want string }{
		{"passthrough", "import { held, maybe, accept_result, accept_maybe, NAME, NUMBER } from \"external:test\"\nmain() { owner := \"hello\"; raw := held(owner); stdo.line(accept_result(raw)); optional := maybe(owner); stdo.line(accept_maybe(optional)); name := NAME; copied := clone name; stdo.line(copied); number, err := NUMBER; if err != nil { return }; stdo.line(number + 1) }", ""},
		{"borrow", "import { held, accept_result } from \"external:test\"\nmain() { owner := \"hello\"; raw := held(owner); moved := owner; stdo.line(accept_result(raw)) }", "cannot move out of"},
	} {
		t.Run(tt.name, func(t *testing.T) {
			file, errs := syntax.Parse(tt.src)
			if len(errs) > 0 {
				t.Fatal(errs)
			}
			file.Path = "native.zr"
			p, errs := check.CheckProgramWithExternals([]*syntax.File{file}, map[string]*ir.ExternalModule{"external:test": lib.Module})
			if len(errs) > 0 {
				t.Fatal(errs)
			}
			code := rust.EmitWithOptions(p, "native.zr", rust.Options{Libraries: []*rust.Library{lib}}) + native
			dir := sharedTempDir(t)
			path := filepath.Join(dir, "main.rs")
			if err := runner.Apply(map[string]string{path: code}, nil); err != nil {
				t.Fatal(err)
			}
			cmd := runner.ToolCmd(dir, nil, "rustc", "--edition=2021", "--emit=metadata", path, "-o", filepath.Join(dir, "main.rmeta"))
			out, err := cmd.CombinedOutput()
			if tt.want == "" {
				if err != nil {
					t.Fatalf("native opaque passthrough: %v\n%s\n%s", err, out, code)
				}
			} else if err == nil || !strings.Contains(string(out), tt.want) {
				t.Fatalf("borrow was not preserved: %v\n%s", err, out)
			}
		})
	}
}
