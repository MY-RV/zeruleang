package lsp

import (
	"encoding/json"
	"path/filepath"
	"strings"
	"testing"

	cadapter "github.com/my-rv/zeruleang/compiler/internal/adapter/c"
	"github.com/my-rv/zeruleang/compiler/internal/driver"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func TestCImportIndex(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `import { cos as coseno } from "c:math"
main() { unsafe({ level: "unstructured" }) { stdo.line(coseno(0.0)) } }`
	file, tokens, errs := syntax.ParseWithTokens(src)
	if len(errs) > 0 {
		t.Fatal(errs)
	}
	file.Path = path
	lib, err := cadapter.Parse([]byte(`{"kind":"TranslationUnitDecl","inner":[{"kind":"FunctionDecl","name":"cos","type":{"qualType":"double (double)"},"inner":[{"kind":"ParmVarDecl","name":"x","type":{"qualType":"double"}}]}]}`), []byte("#define __SIZEOF_DOUBLE__ 8"))
	if err != nil {
		t.Fatal(err)
	}
	imp := file.Imports[0]
	imp.Target, err = lib.Import(imp.Path, "m", imp.Names)
	if err != nil {
		t.Fatal(err)
	}
	x := buildIndex(driver.Analysis{Files: []*syntax.File{file, imp.Target}, Sources: map[string]string{path: src}, Tokens: map[string][]syntax.Token{path: tokens}})
	s, _, _ := x.lookup(path, protocolPos(src, strings.Index(src, "coseno(")))
	if s == nil || !strings.Contains(s.signature, "cos(x: f64): f64") || !strings.Contains(s.signature, "unstructured") || s.loc.URI != pathURI(path) || s.loc.Range.Start.Character != 9 {
		t.Fatalf("symbol: %+v", s)
	}
}

func TestExternNavigation(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `import { Extern as C } from "zr:c"
interface Sqlite3 { sqlite3_libversion_number(): i32 }
sqlite3! := C:new<Sqlite3>("sqlite3")
main() { unsafe({ level: "unstructured" }) { stdo.line(sqlite3.sqlite3_libversion_number()) } }`
	c := newConversation(t)
	c.open(path, src)
	external := c.at("hover", path, src, "C:new", 0)
	decl := c.at("definition", path, src, "C:new", 0)
	hover := c.at("hover", path, src, "sqlite3.sqlite3", 9)
	def := c.at("definition", path, src, "sqlite3.sqlite3", 9)
	ms := c.finish()
	checkDefinition(t, ms, decl, path, src, "Extern as C", "Extern")
	if got := string(response(t, ms, external)); !strings.Contains(got, "zr:c") {
		t.Fatal(got)
	}
	if got := string(response(t, ms, hover)); !strings.Contains(got, "sqlite3_libversion_number(): i32") {
		t.Fatal(got)
	}
	var loc location
	if err := json.Unmarshal(response(t, ms, def), &loc); err != nil || loc.URI != pathURI(path) || loc.Range.Start.Character != 20 {
		t.Fatalf("definition: %+v %v", loc, err)
	}
}
