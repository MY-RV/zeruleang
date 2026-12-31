package lsp

import (
	"encoding/json"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestShadowedExtensions(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "main.zr")
	if err := os.WriteFile(filepath.Join(dir, "ops.ext.zr"), []byte("Iterable<T>.contar(): i32 { return 1 }\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	src := `extend { contar } from "./ops.ext"
struct Bolsa { xs: i32[] }
struct Lista { xs: i32[] }
Bolsa.[iterator](): Yield<i32> { for x in this.xs { yield x } }
Bolsa.contains(x: i32): bool { return true }
Bolsa.contar(): i32 => 3
Lista.contains(y: i32): bool { return false }
main() {
  b := Bolsa { xs: [1] }
  stdo.line(b.contains(1))
}`
	c := newConversation(t)
	c.open(path, src)
	want := map[int]string{
		c.at("hover", path, src, "contains(x", 0): "Shadows `Iterable<T>.contains`, from zerulean",
		c.at("hover", path, src, "contains(1", 0): "Shadows `Iterable<T>.contains`, from zerulean",
		c.at("hover", path, src, "contar():", 0):  "Shadows `Iterable<T>.contar`, from ./ops.ext",
	}
	free := c.at("hover", path, src, "contains(y", 0)
	messages := c.finish()
	read := func(id int) string {
		var hover struct{ Contents struct{ Value string } }
		if err := json.Unmarshal(response(t, messages, id), &hover); err != nil {
			t.Fatal(err)
		}
		return hover.Contents.Value
	}
	for id, text := range want {
		if got := read(id); !strings.Contains(got, text) {
			t.Errorf("want %q, got %q", text, got)
		}
	}
	if got := read(free); strings.Contains(got, "Shadows") {
		t.Errorf("Lista is not iterable and shadows nothing: %q", got)
	}
}
