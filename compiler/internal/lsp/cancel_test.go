package lsp

import (
	"path/filepath"
	"strings"
	"testing"
)

func TestCancelTokenHover(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `import { CancelToken as Aviso } from "zr:sync"
main() {
  padre := Aviso:new()
  hijo := padre.child()
  c := clone hijo
  c.cancel()
  stdo.line(c.cancelled())
  t := async { return "ok" }
  _ := t.wait({ cancel: c })
  otro := async { return 1 }
  grupo := Async:all([otro])
  s := iref grupo
  _ := s.v.wait({ cancel: hijo })
  r := ref 1
  _ := lock(r.read, { entry: Async:until(() => true, { cancel: padre }) }) {}
}`
	c := newConversation(t)
	c.open(path, src)
	checks := map[int]string{
		c.at("hover", path, src, "Aviso:new", 1):     "zr:sync",
		c.at("hover", path, src, "new()", 1):         "new(): CancelToken",
		c.at("hover", path, src, "child()", 1):       "child(): CancelToken",
		c.at("hover", path, src, "cancel()", 1):      "cancel()",
		c.at("hover", path, src, "cancelled()", 1):   "cancelled(): bool",
		c.at("hover", path, src, "wait(", 1):         "cancel: CancelToken",
		c.at("hover", path, src, "cancel: hijo", 1):  "Borrows the token",
		c.at("hover", path, src, "cancel: c", 1):     "Borrows the token",
		c.at("hover", path, src, "until(", 1):        "cancel: CancelToken",
		c.at("hover", path, src, "cancel: padre", 1): "Borrows the token",
	}
	messages := c.finish()
	for id, want := range checks {
		if got := string(response(t, messages, id)); !strings.Contains(got, want) {
			t.Fatalf("hover wants %q, got %s", want, got)
		}
	}
}
