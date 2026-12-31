package lsp

import (
	"encoding/json"
	"path/filepath"
	"strings"
	"testing"
)

func TestCollectionNavigation(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `import { HashMap as Mapa, HashSet } from "zr:collections"
tiene<K: Hashable>(m: Mapa<K, i32>, k: K): bool => m.contains(k)
main() {
  grupos := Mapa<text, i32[]>:new()
  grupos.getOrSet("rojo", []).push(1)
  lista, _ := grupos.get("rojo")
  grupos.keys().map((k) => k.len())
  grupos.filter((p) => p.0 == "rojo").len()
  for (k, v) in grupos { stdo.line("{k} {v}") }
  s := HashSet<i32>:new()
  s.add(2)
  stdo.line(s.contains(2))
}`
	c := newConversation(t)
	c.open(path, src)
	hovers := map[int]string{
		c.at("hover", path, src, "Mapa<text", 0):   "zr:collections",
		c.at("hover", path, src, "Hashable", 0):    "HashMap key",
		c.at("hover", path, src, "new()", 0):       "HashMap<text, i32[]>:new()",
		c.at("hover", path, src, "getOrSet", 0):    "&getOrSet(k: *text, v: *i32[]): &i32[]",
		c.at("hover", path, src, "get(", 0):        "get(k: text): Result<i32[]>",
		c.at("hover", path, src, "lista, _ :=", 0): "lista: i32[]?",
		c.at("hover", path, src, "k, v", 0):        "k: utf8",
		c.at("hover", path, src, "add(2)", 0):      "&add(x: *i32)",
		c.at("hover", path, src, "s.contains", 2):  "contains(x: i32)",
	}
	def := c.at("definition", path, src, "getOrSet", 0)
	tests := map[int][]string{
		c.at("completion", path, src, "HashMap as", 0):    {"HashMap", "HashSet"},
		c.at("completion", path, src, "Hashable", 3):      {"Hashable"},
		c.at("completion", path, src, "new()", 0):         {"new"},
		c.at("completion", path, src, "push(1)", 0):       {"push"},
		c.at("completion", path, src, "map((k)", 0):       {"map", "filter", "get", "contains"},
		c.at("completion", path, src, ".len()\n  for", 1): {"len"},
		c.at("completion", path, src, "getOrSet", 0):      strings.Fields("get getOrSet keys values map filter set trySet contains clear len dispose remove"),
		c.at("completion", path, src, "add(2)", 0):        strings.Fields("add tryAdd remove contains clear len map filter"),
	}
	messages := c.finish()
	for id, want := range hovers {
		var hover struct{ Contents struct{ Value string } }
		if err := json.Unmarshal(response(t, messages, id), &hover); err != nil || !strings.Contains(hover.Contents.Value, want) {
			t.Errorf("expected %q, got %q (%v)", want, hover.Contents.Value, err)
		}
	}
	for id, wants := range tests {
		got := string(response(t, messages, id))
		for _, want := range wants {
			if !strings.Contains(got, `"label":"`+want+`"`) {
				t.Errorf("missing %q in %s", want, got)
			}
		}
	}
	checkDefinition(t, messages, def, path, src, "HashMap as", "HashMap")
}
