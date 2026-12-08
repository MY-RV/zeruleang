package rust

import (
	"encoding/json"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/internal/check"
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

type jsonMap = map[string]any

func primitive(name string) jsonMap { return jsonMap{"primitive": name} }
func resolved(key int, name string, args ...any) jsonMap {
	var ga []any
	for _, a := range args {
		ga = append(ga, jsonMap{"type": a})
	}
	return jsonMap{"resolved_path": jsonMap{"id": key, "path": name, "args": jsonMap{"angle_bracketed": jsonMap{"args": ga, "constraints": []any{}}}}}
}
func borrowed(t any, mutable bool) jsonMap {
	return jsonMap{"borrowed_ref": jsonMap{"type": t, "is_mutable": mutable, "lifetime": nil}}
}
func function(inputs []any, out any, async bool) jsonMap {
	return jsonMap{"function": jsonMap{"sig": jsonMap{"inputs": inputs, "output": out}, "header": jsonMap{"is_async": async}, "generics": jsonMap{"params": []any{}, "where_predicates": []any{}}}}
}
func testAPI(t *testing.T) (*Library, []byte) {
	t.Helper()
	index := jsonMap{}
	paths := jsonMap{}
	var exports []int
	add := func(key int, name string, inner jsonMap, export bool) {
		index[fmt.Sprint(key)] = jsonMap{"name": name, "visibility": "public", "inner": inner}
		paths[fmt.Sprint(key)] = jsonMap{"path": []string{"fixture", name}}
		if export {
			exports = append(exports, key)
		}
	}
	paths["900"] = jsonMap{"path": []string{"alloc", "string", "String"}}
	paths["901"] = jsonMap{"path": []string{"core", "option", "Option"}}
	paths["902"] = jsonMap{"path": []string{"core", "result", "Result"}}
	paths["903"] = jsonMap{"path": []string{"alloc", "vec", "Vec"}}
	paths["904"] = jsonMap{"path": []string{"core", "convert", "Into"}}
	stringT := resolved(900, "String")
	option := func(t any) any { return resolved(901, "Option", t) }
	result := func(t any) any { return resolved(902, "Result", t, stringT) }
	for i, name := range []string{"i8", "i16", "i32", "i64", "u8", "u16", "u32", "u64", "f32", "f64", "bool"} {
		add(i+1, "get_"+name, function(nil, primitive(name), false), true)
	}
	add(20, "string", function(nil, stringT, false), true)
	add(21, "optional", function(nil, option(primitive("u32")), false), true)
	add(22, "result", function(nil, result(primitive("u32")), false), true)
	add(23, "vec", function(nil, resolved(903, "Vec", primitive("u32")), false), true)
	add(24, "nested", function(nil, result(option(primitive("u32"))), false), true)
	add(25, "many", function(nil, resolved(903, "Vec", result(primitive("u32"))), false), true)
	add(26, "unit", function(nil, result(jsonMap{"tuple": []any{}}), false), true)
	add(27, "awaited", function(nil, primitive("u32"), true), true)
	add(28, "borrow", function([]any{[]any{"n", borrowed(primitive("u64"), false)}, []any{"m", borrowed(primitive("u64"), true)}, []any{"text", borrowed(stringT, false)}}, nil, false), true)
	add(29, "view", function([]any{[]any{"text", borrowed(primitive("str"), false)}}, borrowed(primitive("str"), false), false), true)
	add(30, "generic", function([]any{[]any{"v", jsonMap{"generic": "T"}}}, jsonMap{"generic": "T"}, false), true)
	add(31, "applied", function(nil, resolved(102, "Box", primitive("u32")), false), true)
	add(32, "not_builtin", function(nil, resolved(101, "String"), false), true)
	add(33, "hidden", function(nil, resolved(103, "Hidden"), false), true)
	add(34, "FLAG", jsonMap{"constant": jsonMap{"type": primitive("bool")}}, true)
	intoBound := jsonMap{"trait_bound": jsonMap{"trait": jsonMap{"path": "Into", "id": 904, "args": jsonMap{"angle_bracketed": jsonMap{"args": []any{jsonMap{"type": stringT}}}}}}}
	serializeBound := jsonMap{"trait_bound": jsonMap{"trait": jsonMap{"path": "Serialize", "id": 905}}}
	add(35, "accept", function([]any{[]any{"v", jsonMap{"impl_trait": []any{intoBound, serializeBound}}}}, nil, false), true)
	add(36, "held", function([]any{[]any{"text", borrowed(primitive("str"), false)}}, result(borrowed(primitive("str"), false)), false), true)
	add(37, "maybe", function([]any{[]any{"text", borrowed(primitive("str"), false)}}, option(borrowed(primitive("str"), false)), false), true)
	add(38, "accept_result", function([]any{[]any{"value", result(borrowed(primitive("str"), false))}}, primitive("bool"), false), true)
	add(39, "accept_owned_result", function([]any{[]any{"value", result(primitive("u32"))}}, primitive("bool"), false), true)
	add(40, "accept_maybe", function([]any{[]any{"value", option(borrowed(primitive("str"), false))}}, primitive("bool"), false), true)
	add(41, "NAME", jsonMap{"constant": jsonMap{"type": borrowed(primitive("str"), false)}}, true)
	add(42, "NUMBER", jsonMap{"constant": jsonMap{"type": result(primitive("u32"))}}, true)
	add(100, "Record", jsonMap{"struct": jsonMap{"kind": jsonMap{"plain": jsonMap{"fields": []int{110, 111}}}, "impls": []int{200}}}, false)
	add(101, "String", jsonMap{"struct": jsonMap{"kind": jsonMap{"plain": jsonMap{}}, "impls": []int{}}}, true)
	add(102, "Box", jsonMap{"struct": jsonMap{"kind": jsonMap{"plain": jsonMap{}}, "impls": []int{}}}, true)
	add(103, "Hidden", jsonMap{"struct": jsonMap{"kind": jsonMap{"plain": jsonMap{}}, "impls": []int{210}}}, false)
	add(110, "value", jsonMap{"struct_field": primitive("u32")}, false)
	add(111, "secret", jsonMap{"struct_field": primitive("u32")}, false)
	index["111"].(jsonMap)["visibility"] = "default"
	add(120, "", jsonMap{"use": jsonMap{"id": 100, "name": "Alias"}}, true)
	add(121, "", jsonMap{"use": jsonMap{"id": 100, "name": "Second"}}, true)
	add(200, "", jsonMap{"impl": jsonMap{"for": resolved(100, "Record"), "items": []int{201, 202}}}, false)
	add(201, "get", function([]any{[]any{"self", borrowed(jsonMap{"generic": "Self"}, false)}}, primitive("u32"), false), false)
	add(202, "EMPTY", jsonMap{"assoc_const": jsonMap{"type": jsonMap{"generic": "Self"}}}, false)
	add(210, "", jsonMap{"impl": jsonMap{"for": resolved(103, "Hidden"), "items": []int{211}}}, false)
	add(211, "get", function([]any{[]any{"self", borrowed(jsonMap{"generic": "Self"}, false)}}, primitive("u32"), false), false)
	add(300, "", jsonMap{"impl": jsonMap{"for": stringT, "trait": jsonMap{"path": "From", "args": jsonMap{"angle_bracketed": jsonMap{"args": []any{jsonMap{"type": primitive("u32")}}}}}}}, false)
	index["0"] = jsonMap{"inner": jsonMap{"module": jsonMap{"items": exports}}}
	data, err := json.Marshal(jsonMap{"format_version": 61, "root": 0, "index": index, "paths": paths})
	if err != nil {
		t.Fatal(err)
	}
	lib, err := ParseRustdoc(data, "fixture")
	if err != nil {
		t.Fatal(err)
	}
	return lib, data
}
func TestRustdocAPI(t *testing.T) {
	lib, data := testAPI(t)
	fn := func(name string) *ir.Func {
		t.Helper()
		f, ok := lib.Module.Declarations[name].(*ir.Func)
		if !ok {
			t.Fatalf("missing function %s", name)
		}
		return f
	}
	for _, name := range []string{"i8", "i16", "i32", "i64", "u8", "u16", "u32", "u64", "f32", "f64", "bool"} {
		typ, _ := ir.Lookup(name)
		if fn("get_"+name).Ret != typ {
			t.Errorf("mapping %s", name)
		}
	}
	for name, typ := range map[string]ir.Type{"string": ir.String, "optional": ir.OptionalOf(ir.U32), "result": ir.TupleOf(ir.OptionalOf(ir.U32), ir.OptionalOf(ir.Error)), "vec": ir.ArrayOf(ir.U32), "nested": ir.TupleOf(ir.OptionalOf(ir.U32), ir.OptionalOf(ir.Error)), "unit": ir.TupleOf(ir.OptionalOf(ir.Void), ir.OptionalOf(ir.Error))} {
		if fn(name).Ret != typ {
			t.Errorf("%s: got %s want %s", name, fn(name).Ret, typ)
		}
	}
	if !fn("result").ValueOrError || fn("nested").ValueOrError {
		t.Fatal("nullable Result must not promise value-or-error narrowing")
	}
	if !fn("awaited").Waits {
		t.Fatal("is_async ignored")
	}
	for i, mode := range []string{"", "&", ""} {
		if fn("borrow").Params[i].Mode != mode {
			t.Errorf("param %d mode", i)
		}
	}
	if fn("view").ReturnBorrow == nil || len(fn("view").ReturnBorrow.Sources) != 1 || fn("view").ReturnBorrow.Sources[0] != 0 {
		t.Fatal("elided lifetime dependency missing")
	}
	if _, ok := fn("generic").Ret.(*ir.Opaque); !ok || lib.Types[fn("generic").Ret] != "externo" {
		t.Fatal("generic output should use inference")
	}
	if got := lib.Types[fn("applied").Ret]; got != "fixture::Box<u32>" {
		t.Fatalf("generic args lost: %s", got)
	}
	if _, ok := fn("not_builtin").Ret.(*ir.Struct); !ok {
		t.Fatal("crate-defined String was mistaken for std String")
	}
	alias := lib.Module.Declarations["Alias"].(*ir.Struct)
	if lib.Module.Declarations["Second"] != alias || lib.Module.Declarations["Record"] != nil {
		t.Fatal("reexport aliases lost")
	}
	if lib.Names[alias] != "fixture::Alias" || alias.FieldByName("value") == nil || alias.FieldByName("secret") != nil || alias.Constants["EMPTY"] == nil {
		t.Fatal("public API fields/constants wrong")
	}
	if lib.Module.Declarations["get"] != nil || lib.Module.Declarations["Hidden"] != nil {
		t.Fatal("non-root items leaked")
	}
	if lib.Module.Methods[fn("hidden").Ret]["get"] == nil {
		t.Fatal("returned nominal type lost its methods")
	}
	bounds := lib.Calls[fn("accept")].Obligations[0]
	if len(bounds) != 2 || bounds[0].Class != "conversion" || bounds[1].Class != "deferred" || len(bounds[0].From) != 1 || bounds[0].From[0] != "u32" {
		t.Fatalf("bounds/From evidence: %#v", bounds)
	}
	if _, err := ParseRustdoc([]byte(strings.Replace(string(data), `"format_version":61`, `"format_version":60`, 1)), "fixture"); err == nil || !strings.Contains(err.Error(), "formato rustdoc 60") {
		t.Fatalf("format pin: %v", err)
	}
}
func TestExternalEmission(t *testing.T) {
	lib, _ := testAPI(t)
	e := &emitter{externalCalls: lib.Calls, externalNames: lib.Names, externalTypes: lib.Types, names: map[string]bool{}, errorType: "ZrError", stringType: "String", vectorType: "Vec", some: "Some", none: "None", optionType: "Option"}
	for _, tt := range []struct{ name, want string }{{"awaited", "fixture::awaited().await"}, {"result", "Ok(value) => (Some(value), None)"}, {"nested", "Ok(value) => (value, None)"}, {"many", ".into_iter().map(|value| match value"}, {"unit", "Ok(value) => (Some(value), None)"}} {
		f := lib.Module.Declarations[tt.name].(*ir.Func)
		got := e.externalCall(&ir.Call{Func: f}, lib.Calls[f], natural)
		if !strings.Contains(got, tt.want) {
			t.Errorf("%s: %s", tt.name, got)
		}
	}
	f := lib.Module.Declarations["borrow"].(*ir.Func)
	n := &ir.Var{Name: "n", Type: ir.U64, Param: true}
	got := e.externalCall(&ir.Call{Func: f, Args: []ir.Expr{&ir.VarRef{Var: n}, &ir.VarRef{Var: &ir.Var{Name: "m", Type: ir.U64}}, &ir.Str{Value: "hi"}}}, lib.Calls[f], natural)
	if !strings.Contains(got, `&(n), &mut (m), &(String::from("hi"))`) {
		t.Fatalf("borrow ABI: %s", got)
	}
}
func TestNullableExternalResultNarrowing(t *testing.T) {
	lib, _ := testAPI(t)
	file, errs := syntax.Parse("import { nested } from \"external:test\"\nmain() { v, err := nested(); if err != nil { return }; stdo.line(v + 1) }")
	if len(errs) > 0 {
		t.Fatal(errs)
	}
	file.Path = "nullable.zr"
	_, errs = check.CheckProgramWithExternals([]*syntax.File{file}, map[string]*ir.ExternalModule{"external:test": lib.Module})
	found := false
	for _, err := range errs {
		found = found || strings.Contains(err.Msg, "puede estar vacío")
	}
	if !found {
		t.Fatalf("nullable success incorrectly narrowed: %v", errs)
	}
}

func TestOpaqueExternalDisplayDefersToBackend(t *testing.T) {
	lib, _ := testAPI(t)
	file, errs := syntax.Parse("import { generic } from \"external:test\"\nmain() { stdo.line(generic(1)) }")
	if len(errs) > 0 {
		t.Fatal(errs)
	}
	file.Path = "opaque.zr"
	_, errs = check.CheckProgramWithExternals([]*syntax.File{file}, map[string]*ir.ExternalModule{"external:test": lib.Module})
	if len(errs) > 0 {
		t.Fatalf("opaque Display must be checked by backend: %v", errs)
	}
}

func TestNativeOpaqueBoundary(t *testing.T) {
	lib, _ := testAPI(t)
	for _, name := range []string{"held", "maybe"} {
		fn := lib.Module.Declarations[name].(*ir.Func)
		if fn.Ret.Kind() != ir.KExternal || lib.Types[fn.Ret] != "_" || fn.ReturnBorrow != nil || lib.Calls[fn].Shape != nil || fn.ValueOrError {
			t.Fatalf("%s falsely represented as owning zerulean type: %#v", name, fn)
		}
	}
	for _, name := range []string{"accept_result", "accept_owned_result", "accept_maybe"} {
		param := lib.Module.Declarations[name].(*ir.Func).Params[0]
		if param.Type.Kind() != ir.KExternal || param.ExternalInputReason == "" {
			t.Fatalf("%s must preserve native input: %#v", name, param)
		}
	}
	compile := func(src string) (*ir.Program, []syntax.Error) {
		t.Helper()
		file, errs := syntax.Parse(src)
		if len(errs) > 0 {
			t.Fatal(errs)
		}
		file.Path = "native.zr"
		return check.CheckProgramWithExternals([]*syntax.File{file}, map[string]*ir.ExternalModule{"external:test": lib.Module})
	}
	p, errs := compile("import { held, maybe, accept_result, accept_maybe, NAME, NUMBER } from \"external:test\"\nmain() { owner := \"hello\"; raw := held(owner); stdo.line(accept_result(raw)); optional := maybe(owner); stdo.line(accept_maybe(optional)); name := NAME; copied := clone name; stdo.line(copied); number, err := NUMBER; if err != nil { return }; stdo.line(number + 1) }")
	if len(errs) > 0 {
		t.Fatal(errs)
	}
	code := EmitWithOptions(p, "native.zr", Options{Libraries: []*Library{lib}})
	for _, want := range []string{"let raw: _ = fixture::held(&owner)", "fixture::accept_result(raw)", "let optional: _ = fixture::maybe(&owner)", "fixture::accept_maybe(optional)", "let name = fixture::NAME;", "(name).to_owned()", "match fixture::NUMBER"} {
		if !strings.Contains(code, want) {
			t.Errorf("missing %q:\n%s", want, code)
		}
	}
	for _, tt := range []struct{ src, want string }{
		{"import { result, accept_owned_result } from \"external:test\"\nmain() { accept_owned_result(result()) }", "error original no se puede reconstruir"},
		{"import { held } from \"external:test\"\nmain() { value, err := held(\"hi\") }", "retorno externo con préstamos anidados"},
	} {
		_, errs := compile(tt.src)
		found := false
		for _, err := range errs {
			found = found || strings.Contains(err.Msg, tt.want)
		}
		if !found {
			t.Fatalf("wanted %q, got %v", tt.want, errs)
		}
	}
}

func TestNativeOpaqueCompilerCheck(t *testing.T) {
	compiler, err := exec.LookPath("rustc")
	if err != nil {
		home, _ := os.UserHomeDir()
		for _, path := range []string{"/opt/homebrew/opt/rustup/bin/rustc", "/usr/local/opt/rustup/bin/rustc", filepath.Join(home, ".cargo", "bin", "rustc")} {
			if _, err := os.Stat(path); err == nil {
				compiler = path
				break
			}
		}
	}
	if compiler == "" {
		t.Skip("sin rustc")
	}
	lib, _ := testAPI(t)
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
			code := EmitWithOptions(p, "native.zr", Options{Libraries: []*Library{lib}}) + native
			dir := t.TempDir()
			path := filepath.Join(dir, "main.rs")
			if err := os.WriteFile(path, []byte(code), 0644); err != nil {
				t.Fatal(err)
			}
			cmd := exec.Command(compiler, "--edition=2021", "--emit=metadata", path, "-o", filepath.Join(dir, "main.rmeta"))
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
