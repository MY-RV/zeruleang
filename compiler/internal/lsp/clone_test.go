package lsp

import (
	"encoding/json"
	"path/filepath"
	"strings"
	"testing"
)

func TestCloneProtocol(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `struct Marca { n: i32 }
Marca.[clone](): Marca => Marca { n: this.n + 1 }
main() { x := Marca { n: 1 }; y := clone x; stdo.line(y.n) }`
	c := newConversation(t)
	c.open(path, src)
	hov := c.at("hover", path, src, "clone x", 1)
	def := c.at("definition", path, src, "clone x", 1)
	ms := c.finish()
	if ds := diagnostics(t, ms, path); len(ds) != 1 || len(ds[0]) != 0 {
		t.Fatal(ds)
	}
	if got := string(response(t, ms, hov)); !strings.Contains(got, "Marca.[clone](): Marca") {
		t.Fatal(got)
	}
	var got location
	if err := json.Unmarshal(response(t, ms, def), &got); err != nil || got.Range.Start != protocolPos(src, strings.Index(src, "[clone]")) {
		t.Fatalf("definición de clone: %+v, %v", got, err)
	}
}

func TestCloneCompletion(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := "struct Caja<T> { valor: T }\nCaja<T>.[cl]"
	c := newConversation(t)
	c.open(path, src)
	id := c.at("completion", path, src, "[cl]", 3)
	ms := c.finish()
	if !strings.Contains(string(response(t, ms, 1)), "completionProvider") {
		t.Fatal("falta completionProvider")
	}
	var items []struct {
		Label, Detail string
		TextEdit      struct {
			Range   span
			NewText string
		}
	}
	if err := json.Unmarshal(response(t, ms, id), &items); err != nil || len(items) != 1 {
		t.Fatalf("sugerencias: %+v, %v", items, err)
	}
	if item := items[0]; item.Label != "[clone]" || item.Detail != "Caja<T>.[clone](): Caja<T>" || item.TextEdit.NewText != "[clone]" || item.TextEdit.Range.End != protocolPos(src, len(src)) {
		t.Fatalf("sugerencia: %+v", item)
	}
}
