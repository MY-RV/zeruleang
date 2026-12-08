package rust

import (
	"encoding/json"
	"testing"

	"github.com/my-rv/zeruleang/internal/ir"
)

func TestAliasFutureAndSubmodule(t *testing.T) {
	_, data := testAPI(t)
	var doc jsonMap
	if err := json.Unmarshal(data, &doc); err != nil {
		t.Fatal(err)
	}
	index, paths := doc["index"].(map[string]any), doc["paths"].(map[string]any)
	index["500"] = jsonMap{"name": "sub", "visibility": "public", "inner": jsonMap{"module": jsonMap{"items": []int{100, 501}}}}
	index["501"] = jsonMap{"name": "send", "visibility": "public", "inner": function(nil, jsonMap{"impl_trait": []any{jsonMap{"trait_bound": jsonMap{"trait": jsonMap{"id": 505, "args": jsonMap{"angle_bracketed": jsonMap{"constraints": []any{jsonMap{"name": "Output", "binding": jsonMap{"equality": jsonMap{"type": resolved(502, "Outcome", resolved(901, "Option", primitive("u32")))}}}}}}}}}}}, false)}
	index["502"] = jsonMap{"name": "Outcome", "visibility": "public", "inner": jsonMap{"type_alias": jsonMap{"type": resolved(902, "Result", jsonMap{"generic": "T"}, resolved(900, "String")), "generics": jsonMap{"params": []any{jsonMap{"name": "T"}}}}}}
	paths["505"] = jsonMap{"path": []string{"core", "future", "future", "Future"}}
	root := index["0"].(map[string]any)["inner"].(map[string]any)["module"].(map[string]any)
	root["items"] = append(root["items"].([]any), 500)
	data, err := json.Marshal(doc)
	if err != nil {
		t.Fatal(err)
	}
	base, err := ParseRustdoc(data, "fixture")
	if err != nil {
		t.Fatal(err)
	}
	sub, err := ParseRustdoc(data, "fixture/sub", base)
	if err != nil {
		t.Fatal(err)
	}
	if sub.Module.Declarations["Record"] != base.Module.Declarations["Alias"] {
		t.Fatal("submodule lost nominal identity")
	}
	fn := sub.Module.Declarations["send"].(*ir.Func)
	if !fn.Waits || fn.ValueOrError || fn.Ret != ir.TupleOf(ir.OptionalOf(ir.U32), ir.OptionalOf(ir.Error)) {
		t.Fatalf("future alias mapping: %#v", fn)
	}
	if sub.Calls[fn].Path != "fixture::sub::send" {
		t.Fatal(sub.Calls[fn].Path)
	}
	if _, err := ParseRustdoc(data, "fixture/missing"); err == nil {
		t.Fatal("missing submodule accepted")
	}
}
