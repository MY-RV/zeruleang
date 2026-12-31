package rust

import (
	"encoding/json"
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/compiler/internal/adapter"
	backend "github.com/my-rv/zeruleang/compiler/internal/backend/rust"
	"github.com/my-rv/zeruleang/compiler/internal/check"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

type object = map[string]any

func TestLibrarySignatures(t *testing.T) {
	// This library deliberately uses arbitrary names. Only the standard types
	// and traits have well-known identities in the importer.
	primitive := func(p string) object { return object{"primitive": p} }
	generic := func(p string) object { return object{"generic": p} }
	borrowed := func(ty object, mut bool) object { return object{"borrowed_ref": object{"is_mutable": mut, "type": ty}} }
	path := func(id int, args ...object) object {
		var types []object
		for _, ty := range args {
			types = append(types, object{"type": ty})
		}
		return object{"resolved_path": object{"id": id, "args": object{"angle_bracketed": object{"args": types}}}}
	}
	fn := func(inputs []any, out object, async bool) object {
		return object{"function": object{"sig": object{"inputs": inputs, "output": out}, "header": object{"is_async": async}}}
	}
	index := map[int]object{}
	public := func(id int, name string, inner object) {
		index[id] = object{"name": name, "visibility": "public", "inner": inner}
	}
	public(0, "sample", object{"module": object{"items": []int{1, 7, 9, 10, 11, 12, 14, 15, 16, 17}}})
	public(1, "Token", object{"struct": object{"impls": []int{2}}})
	public(2, "", object{"impl": object{"for": path(1), "items": []int{3, 4, 5, 6}}})
	public(3, "start", fn(nil, generic("Self"), false))
	public(4, "take", fn([]any{[]any{"self", generic("Self")}}, primitive("i32"), false))
	public(5, "read", fn([]any{[]any{"self", borrowed(generic("Self"), false)}}, borrowed(primitive("str"), false), false))
	public(6, "change", fn([]any{[]any{"self", borrowed(generic("Self"), true)}}, primitive("i32"), false))
	public(7, "finish", fn(nil, path(8), false))
	public(16, "factory", fn(nil, path(1), false))
	public(8, "Ticket", object{"struct": object{"impls": []int{19}}})
	public(19, "", object{"impl": object{"trait": object{"id": 25}, "for": path(8), "items": []int{20}}})
	public(20, "Output", object{"assoc_type": object{"type": path(23, path(24, borrowed(primitive("str"), false)), path(1))}})
	futureBound := object{"trait_bound": object{"trait": object{"id": 26, "args": object{"angle_bracketed": object{"constraints": []object{{"name": "Output", "binding": object{"equality": object{"type": primitive("i64")}}}}}}}}}
	public(9, "later", fn(nil, object{"impl_trait": []object{futureBound}}, false))
	public(10, "optional", fn([]any{[]any{"text", path(24, borrowed(primitive("str"), false))}}, path(24, path(27)), false))
	public(11, "open", fn(nil, path(28, path(1)), true))
	idFn := fn([]any{[]any{"x", generic("V")}}, generic("V"), false)
	idFn["function"].(object)["generics"] = object{"params": []object{{"name": "V", "kind": object{"type": object{}}}}}
	public(12, "identity", idFn)
	public(14, "register", fn([]any{[]any{"callback", generic("C")}}, primitive("bool"), false))
	index[14]["inner"].(object)["function"].(object)["generics"] = object{"where_predicates": []object{{"bound_predicate": object{"type": generic("C"), "bounds": []object{{"trait_bound": object{"trait": object{"id": 30}}}}}}}}
	public(30, "Worker", object{"trait": object{"items": []int{31, 32}}})
	public(31, "Answer", object{"assoc_type": object{"bounds": []object{futureBound}}})
	public(32, "run", fn([]any{[]any{"self", generic("Self")}}, object{"qualified_path": object{"self_type": generic("Self"), "name": "Answer", "trait": object{"id": 30}}}, false))
	public(17, "push", fn([]any{[]any{"cb", object{"impl_trait": []object{{"trait_bound": object{"trait": object{"id": 30}}}}}}}, primitive("bool"), false))
	public(15, "alias", fn(nil, path(33, primitive("i16")), false))
	public(33, "Maybe", object{"type_alias": object{"type": path(24, generic("A")), "generics": object{"params": []object{{"name": "A", "kind": object{"type": object{}}}}}}})
	paths := map[int]object{}
	addPath := func(id int, kind, p string) { paths[id] = object{"kind": kind, "path": strings.Split(p, "::")} }
	addPath(1, "struct", "sample::private::Token")
	addPath(8, "struct", "sample::Ticket")
	addPath(23, "enum", "core::result::Result")
	addPath(24, "enum", "core::option::Option")
	addPath(25, "trait", "core::future::into_future::IntoFuture")
	addPath(26, "trait", "core::future::future::Future")
	addPath(27, "struct", "alloc::string::String")
	addPath(28, "type_alias", "core::io::error::Result")
	addPath(30, "trait", "sample::Worker")
	addPath(33, "type_alias", "sample::Maybe")
	data, err := json.Marshal(object{"format_version": FormatVersion, "root": 0, "index": index, "paths": paths})
	if err != nil {
		t.Fatal(err)
	}
	l, err := ParseRustdoc(data, "sample")
	if err != nil {
		t.Fatal(err)
	}
	var names []syntax.ImportName
	for _, n := range []string{"Token", "finish", "later", "optional", "open", "identity", "register", "alias", "push"} {
		names = append(names, syntax.ImportName{Name: n})
	}
	f, err := l.Import(names)
	if err != nil {
		t.Fatal(err)
	}
	if len(f.Structs) != 1 || f.Structs[0].RustPath != "sample::private::Token" || f.Structs[0].RustPublic != "sample::Token" {
		t.Fatalf("nominal: %#v", f.Structs)
	}
	funcs := map[string]*syntax.FuncDecl{}
	for _, fn := range f.Funcs {
		funcs[fn.Name] = fn
	}
	for _, name := range []string{"start", "take", "read", "change", "finish", "later", "optional", "open", "identity", "register", "alias", "push"} {
		if funcs[name] == nil {
			t.Fatalf("missing %s", name)
		}
	}
	if !funcs["start"].Associated || funcs["start"].Ret.RustPath != "sample::private::Token" || funcs["take"].ReceiverMark != "*" || funcs["read"].ReceiverMark != "" || funcs["change"].ReceiverMark != "&" {
		t.Fatal("associated function or receiver mode lost")
	}
	fcall := funcs["finish"].Bridge.(*adapter.Call)
	if !fcall.Async || !fcall.Result || fcall.Convert == nil || fcall.Convert("v", "Err") != "v.map(|v| v.map(|v| v.to_owned())).map_err(|e| Err::from(e.to_string()))" {
		t.Fatal("lost IntoFuture output conversion")
	}
	if !funcs["later"].Bridge.Waits() || funcs["later"].Ret.Name != "i64" {
		t.Fatal("impl Future result")
	}
	if funcs["open"].Ret.Name != "Result" || funcs["open"].Ret.Args[0].RustPath != "sample::private::Token" {
		t.Fatal("I/O alias")
	}
	if !funcs["alias"].Ret.Optional || funcs["alias"].Ret.Name != "i16" {
		t.Fatal("generic alias")
	}
	if !funcs["register"].Bridge.(*adapter.Call).Inputs[0].Future {
		t.Fatal("missing future callback from trait associated method return")
	}
	if !funcs["push"].Bridge.(*adapter.Call).Inputs[0].Future {
		t.Fatal("impl Trait parameter lost callback shape")
	}
	if funcs["identity"].Bridge.(*adapter.Call).ReturnInput != "arg0" {
		t.Fatal("generic return lost")
	}
	if got := funcs["optional"].Bridge.(*adapter.Call).Inputs[0].Convert("s"); got != "s.as_deref()" {
		t.Fatal(got)
	}

	fromFactory, err := l.Import([]syntax.ImportName{{Name: "factory"}})
	if err != nil {
		t.Fatal(err)
	}
	if len(fromFactory.Structs) != 1 || fromFactory.Structs[0].Name == "Token" {
		t.Fatalf("implicit owner: %v", fromFactory.Structs)
	}
	hidden := fromFactory.Structs[0].Name
	var available []string
	for _, fn := range fromFactory.Funcs {
		if fn.Receiver == hidden {
			available = append(available, fn.Name)
			if fn.Associated {
				t.Fatal("exposed associated function through a value")
			}
		}
	}
	if strings.Join(available, ",") != "take,read,change" {
		t.Fatalf("factory-returned methods: %v", available)
	}
	program, errs := syntax.Parse(`import { factory } from "rust:sample"
main() { handle := factory(); stdo.line(handle.take()) }`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	program.Path = "main.zr"
	program.Imports[0].Target = fromFactory
	typed, ds := check.CheckProgram([]*syntax.File{program, fromFactory})
	for _, d := range ds {
		if d.Severity != syntax.Warning {
			t.Fatal(d)
		}
	}
	code := backend.Emit(typed, "main.zr")
	if !strings.Contains(code, "::sample::factory()") || !strings.Contains(code, ".take()") || strings.Contains(code, "sample::private::Token") {
		t.Fatalf("expected a method call on the inferred return: %s", code)
	}

}

func TestSpecializedFutureOutput(t *testing.T) {
	const api = `{
        "format_version":61,"root":0,
        "paths":{"1":{"path":["other","Pending"],"kind":"struct"},"5":{"path":["core","future","into_future","IntoFuture"],"kind":"trait"}},
        "index":{
            "0":{"name":"other","inner":{"module":{"items":[6]}}},
            "1":{"name":"Pending","inner":{"struct":{"impls":[2]}}},
            "2":{"inner":{"impl":{"trait":{"id":5},"for":{"resolved_path":{"id":1,"args":{"angle_bracketed":{"args":[{"type":{"primitive":"u32"}}]}}}},"items":[3]}}},
            "3":{"name":"Output","inner":{"assoc_type":{"type":{"primitive":"i64"}}}},
            "6":{"name":"make","visibility":"public","inner":{"function":{"sig":{"inputs":[],"output":{"resolved_path":{"id":1,"args":{"angle_bracketed":{"args":[{"type":REPLACE}]}}}}}}}}
        }
    }`
	for _, tc := range []struct {
		ty           string
		async, fails bool
	}{{`{"primitive":"u32"}`, true, false}, {`{"primitive":"bool"}`, false, false}, {`{"generic":"T"}`, false, true}} {
		l, err := ParseRustdoc([]byte(strings.Replace(api, "REPLACE", tc.ty, 1)), "other")
		if err != nil {
			t.Fatal(err)
		}
		f, err := l.Import([]syntax.ImportName{{Name: "make"}})
		if tc.fails {
			if err == nil || !strings.Contains(err.Error(), "do not determine") {
				t.Fatalf("impl on an unresolved T: %v", err)
			}
		} else if err != nil || f.Funcs[0].Bridge.Waits() != tc.async {
			t.Fatalf("await for %s: %v (%v)", tc.ty, f, err)
		}
	}
}

func TestConcreteFutureOutputWithBlanketImpl(t *testing.T) {
	// rustdoc lists its synthesized blanket as "for Waiting", with a projected
	// Output, next to the Future impl which actually defines Output for Waiting.
	const data = `{"format_version":61,"root":0,
		"paths":{"1":{"path":["sample","Waiting"],"kind":"struct"},"3":{"path":["core","future","future","Future"],"kind":"trait"},"4":{"path":["core","future","into_future","IntoFuture"],"kind":"trait"}},
		"index":{
			"0":{"name":"sample","inner":{"module":{"items":[2]}}},
			"1":{"name":"Waiting","inner":{"struct":{"impls":[5,7,9]}}},
			"2":{"name":"later","visibility":"public","inner":{"function":{"sig":{"inputs":[],"output":{"resolved_path":{"id":1}}}}}},
			"5":{"inner":{"impl":{"trait":{"id":4},"for":{"resolved_path":{"id":1}},"blanket_impl":{"generic":"F"},"items":[6]}}},
			"6":{"name":"Output","inner":{"assoc_type":{"type":{"qualified_path":{"name":"Output","self_type":{"generic":"F"},"trait":{"id":3}}}}}},
			"7":{"inner":{"impl":{"trait":{"id":3},"for":{"borrowed_ref":{"is_mutable":true,"type":{"resolved_path":{"id":1}}}},"items":[8]}}},
			"8":{"name":"Output","inner":{"assoc_type":{"type":{"primitive":"u8"}}}},
			"9":{"inner":{"impl":{"trait":{"id":3},"for":{"resolved_path":{"id":1}},"blanket_impl":null,"items":[10]}}},
			"10":{"name":"Output","inner":{"assoc_type":{"type":{"tuple":[]}}}}
		}}`
	lib, err := ParseRustdoc([]byte(data), "sample")
	if err != nil {
		t.Fatal(err)
	}
	f, err := lib.Import([]syntax.ImportName{{Name: "later"}})
	if err != nil {
		t.Fatal(err)
	}
	fn := f.Funcs[0]
	if !fn.Bridge.Waits() || fn.Ret.Name != "void" {
		t.Fatalf("expected an awaited unit result, got %#v", fn)
	}
}
