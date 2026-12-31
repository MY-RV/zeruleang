package lsp

import (
	"encoding/json"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"
)

func TestSyncNavigation(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `import { Ref as Compartido, Lock as Candado, LockToken as Permiso } from "zr:sync"
struct Ref { n: i32 }
consultar(p: @Permiso?, xs: Compartido<i32>[]) {}
mostrar<T: Textable>(x: T) { stdo.line(x) }
main() {
  zr := Ref { n: 1 }
  r: Compartido<i32> = Compartido:new(zr.n)
  k := Candado:keys(r.read)
  _ := lock k as {key} { stdo.line(key.anyPoisoned()) }
  otra := ref 2
  _ := lock otra.read { mostrar<i32>(otra.read.v) }
}`
	c := newConversation(t)
	c.open(path, src)
	hovers := map[int]string{
		c.at("hover", path, src, "consultar(", 0):                      "consultar(p: @LockToken?, xs: Ref<i32>[])",
		c.at("hover", path, src, "Compartido<i32>", 0):                 "struct Ref<T>",
		c.at("hover", path, src, "Compartido:new", len("Compartido:")): "Ref:new",
		c.at("hover", path, src, "Candado:keys", len("Candado:")):      "Lock:keys",
		c.at("hover", path, src, "Textable", 0):                        "written as text",
		c.at("hover", path, src, "ref 2", 0):                           "Moves a value",
		c.at("hover", path, src, "r: Compartido", 0):                   "r: Ref<i32>",
		c.at("hover", path, src, "otra :=", 0):                         "otra: Ref<i32>",
	}
	def := c.at("definition", path, src, "Compartido:new", 0)
	field := c.at("definition", path, src, "otra.read", len("otra."))
	local := c.at("definition", path, src, "Ref { n: 1", 0)
	variable := c.at("definition", path, src, "zr.n", 0)
	lock := c.at("definition", path, src, "Candado:keys", 0)
	messages := c.finish()
	if ds := diagnostics(t, messages, path); len(ds) != 1 || len(ds[0]) != 0 {
		t.Fatalf("diagnostics: %v", ds)
	}
	for id, want := range hovers {
		var hover struct{ Contents struct{ Value string } }
		if err := json.Unmarshal(response(t, messages, id), &hover); err != nil || !strings.Contains(hover.Contents.Value, want) {
			t.Errorf("help: expected %q, got %+v (%v)", want, hover, err)
		}
	}
	checkDefinition(t, messages, local, path, src, "Ref { n: i32", "Ref")
	checkDefinition(t, messages, variable, path, src, "zr :=", "zr")
	checkDefinition(t, messages, lock, path, src, "Lock as", "Lock")
	for id, name := range map[int]string{def: "Ref<T>", field: "read!"} {
		var loc location
		if err := json.Unmarshal(response(t, messages, id), &loc); err != nil {
			t.Fatal(err)
		}
		file, err := uriPath(loc.URI)
		if err != nil || filepath.Base(file) != "refs.zr" {
			t.Fatalf("definition of %s: %+v (%v)", name, loc, err)
		}
		data, err := os.ReadFile(file)
		if err != nil || !strings.HasPrefix(string(data)[byteOffset(string(data), loc.Range.Start):], name) {
			t.Errorf("definition of %s: %+v (%v)", name, loc, err)
		}
	}
}

func TestModuleCompletion(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `import { Ref as Compartido, Lock } from "zr:sync"
import { Extern as C } from "zr:c"
main() {
  r := Compartido:new(1)
  _ := Lock:keys(r.read)
}`
	c := newConversation(t)
	c.open(path, src)
	tests := []struct {
		id   int
		want []string
	}{
		{c.at("completion", path, src, "Ref as", 0), strings.Fields("ActiveLock Atomic CancelToken IRef Lock LockKey LockOptions LockToken Lockeable MustLock Ref RefLock VRef")},
		{c.at("completion", path, src, "Extern as", 0), []string{"Extern"}},
		{c.at("completion", path, src, "Compartido:new", 0), strings.Fields("C Compartido Hashable Lock Textable")},
		{c.at("completion", path, src, "Compartido:new", len("Compartido:")), []string{"new"}},
		{c.at("completion", path, src, "Lock:keys", len("Lock:")), []string{"keys"}},
		{c.at("completion", path, src, "r.read", 2), []string{"read", "write"}},
	}
	messages := c.finish()
	for _, test := range tests {
		var items []struct{ Label string }
		if err := json.Unmarshal(response(t, messages, test.id), &items); err != nil {
			t.Fatal(err)
		}
		var got []string
		for _, item := range items {
			got = append(got, item.Label)
		}
		if !slices.Equal(got, test.want) {
			t.Errorf("suggestions: got %v, expected %v", got, test.want)
		}
	}
}

func TestIncompleteHandleCompletion(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	for _, test := range []struct{ src, needle, want string }{
		{"main() {\n  r := ref 2\n  r.\n}", "r.", "write"},
		{"import { Ref as Caja } from \"zr:sync\"\nmain() { Caja: }", "Caja:", "new"},
		{"import { Re } from \"zr:sync\"\nmain() {}", "Re", "RefLock"},
	} {
		c := newConversation(t)
		c.open(path, test.src)
		id := c.at("completion", path, test.src, test.needle, len(test.needle))
		got := response(t, c.finish(), id)
		if !strings.Contains(string(got), `"label":"`+test.want+`"`) {
			t.Errorf("%s: %s missing from %s", test.needle, test.want, got)
		}
	}
}
