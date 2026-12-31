package lsp

import (
	"encoding/json"
	"path/filepath"
	"strings"
	"testing"
)

func TestLockBindings(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `import { ActiveLock, LockToken } from "zr:sync"
usarToken(t: @LockToken) {}
usarActivo(a: &ActiveLock) {}
main() {
  r := ref 1
  _ := lock r.read as {token, key, release} {
    usarToken(token)
    stdo.line(key.anyPoisoned())
    usarActivo(release)
  }
  _ := lock r.read as guardia {
    usarActivo(guardia)
  }
  guardia := 3
  stdo.line(guardia)
}`
	c := newConversation(t)
	c.open(path, src)
	cases := []struct {
		name, typ, declaration, use string
		def, hover, declHover       int
	}{
		{name: "token", typ: "@LockToken", declaration: "token,", use: "token)"},
		{name: "key", typ: "LockKey", declaration: "key,", use: "key.anyPoisoned"},
		{name: "release", typ: "ActiveLock", declaration: "release}", use: "release)"},
		{name: "guardia", typ: "ActiveLock", declaration: "guardia {", use: "guardia)"},
	}
	for i := range cases {
		q := &cases[i]
		q.def = c.at("definition", path, src, q.use, 0)
		q.hover = c.at("hover", path, src, q.use, 0)
		q.declHover = c.at("hover", path, src, q.declaration, 0)
	}
	outside := c.at("definition", path, src, "line(guardia)", len("line("))
	msgs := c.finish()
	if ds := diagnostics(t, msgs, path); len(ds) != 1 || len(ds[0]) != 0 {
		t.Fatalf("permit diagnostics: %+v", ds)
	}
	for _, q := range cases {
		checkDefinition(t, msgs, q.def, path, src, q.declaration, q.name)
		checkTypeHover(t, msgs, q.hover, q.name+": "+q.typ)
		checkTypeHover(t, msgs, q.declHover, q.name+": "+q.typ)
	}
	checkDefinition(t, msgs, outside, path, src, "guardia :=", "guardia")
}

func TestForBindings(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `pares(): Yield<(u16, bool)> { yield (7, true) }
main() {
  filas := [(("uno", 10), true)]
  for#datos ((nombre, n), _), pos in filas {
    stdo.line(nombre)
    stdo.line(n)
    stdo.line(pos)
  }
  for (fila, i in filas) {
    stdo.line(fila.1)
    stdo.line(i)
  }
  for (codigo, _) in pares() { stdo.line(codigo) }
}`
	c := newConversation(t)
	c.open(path, src)
	cases := []struct {
		name, typ, declaration, use string
		def, hover, declHover       int
	}{
		{name: "nombre", typ: "utf8", declaration: "nombre,", use: "nombre)"},
		{name: "n", typ: "i32", declaration: "n), _", use: "n)\n"},
		{name: "pos", typ: "usize", declaration: "pos in", use: "pos)"},
		{name: "fila", typ: "((utf8, i32), bool)", declaration: "fila,", use: "fila.1"},
		{name: "i", typ: "usize", declaration: "i in", use: "i)"},
		{name: "codigo", typ: "u16", declaration: "codigo,", use: "codigo)"},
	}
	for i := range cases {
		q := &cases[i]
		q.def = c.at("definition", path, src, q.use, 0)
		q.hover = c.at("hover", path, src, q.use, 0)
		q.declHover = c.at("hover", path, src, q.declaration, 0)
	}
	msgs := c.finish()
	if ds := diagnostics(t, msgs, path); len(ds) != 1 || len(ds[0]) != 0 {
		t.Fatalf("for diagnostics: %+v", ds)
	}
	for _, q := range cases {
		checkDefinition(t, msgs, q.def, path, src, q.declaration, q.name)
		checkTypeHover(t, msgs, q.hover, q.name+": "+q.typ)
		checkTypeHover(t, msgs, q.declHover, q.name+": "+q.typ)
	}
}

func TestTypesFromChecker(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `elegir(socio: bool): i32 {
  precio := if socio => 20 else => 100
  return precio
}
main() {
  r := ref 1
  resultado := lock r.read { return 42 }
  n, err := lock r.read { return elegir(true) }
  if err == nil { stdo.line(n) }
}`
	c := newConversation(t)
	c.open(path, src)
	price := c.at("hover", path, src, "return precio", len("return "))
	result := c.at("hover", path, src, "resultado :=", 0)
	value := c.at("hover", path, src, "n, err", 0)
	failure := c.at("hover", path, src, "err :=", 0)
	msgs := c.finish()
	if ds := diagnostics(t, msgs, path); len(ds) != 1 || len(ds[0]) != 0 {
		t.Fatalf("block diagnostics: %+v", ds)
	}
	checkTypeHover(t, msgs, price, "precio: i32")
	checkTypeHover(t, msgs, result, "resultado: Result<i32>")
	checkTypeHover(t, msgs, value, "n: i32?")
	checkTypeHover(t, msgs, failure, "err: Error?")
}

func TestDefinitionAfterSyntaxError(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `doble(n: i32): i32 { return n + n }
main() {
  antes := 6
  roto := )
  despues := doble(antes)
  stdo.line(despues)
}`
	c := newConversation(t)
	c.open(path, src)
	fn := c.at("definition", path, src, "doble(antes)", 0)
	before := c.at("definition", path, src, "(antes)", 1)
	after := c.at("definition", path, src, "(despues)", 1)
	hover := c.at("hover", path, src, "(despues)", 1)
	msgs := c.finish()
	ds := diagnostics(t, msgs, path)
	if len(ds) != 1 || len(ds[0]) == 0 || ds[0][0].Range.Start.Line != 3 {
		t.Fatalf("syntax diagnostic missing: %+v", ds)
	}
	checkDefinition(t, msgs, fn, path, src, "doble(n:", "doble")
	checkDefinition(t, msgs, before, path, src, "antes :=", "antes")
	checkDefinition(t, msgs, after, path, src, "despues :=", "despues")
	checkTypeHover(t, msgs, hover, "despues: i32")
}

func checkDefinition(t *testing.T, msgs []wireMessage, id int, path, src, declaration, name string) {
	t.Helper()
	var got location
	if err := json.Unmarshal(response(t, msgs, id), &got); err != nil {
		t.Fatal(err)
	}
	off := strings.Index(src, declaration)
	want := span{Start: protocolPos(src, off), End: protocolPos(src, off+len(name))}
	if got.URI != pathURI(path) || got.Range != want {
		t.Errorf("definition of %s: %+v, expected %+v", name, got, want)
	}
}

func checkTypeHover(t *testing.T, msgs []wireMessage, id int, signature string) {
	t.Helper()
	var got struct{ Contents struct{ Value string } }
	if err := json.Unmarshal(response(t, msgs, id), &got); err != nil {
		t.Fatal(err)
	}
	if want := "```zr\n" + signature + "\n```"; got.Contents.Value != want {
		t.Errorf("hover: %q, expected %q", got.Contents.Value, want)
	}
}

func TestElseLabelAndLockFields(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `main() {
  x := if false => 1 else#last { return#last 3 }
  r := ref 1
  _ := lock(r.write:{v: count}, { entry: Async:until(() => count > 0) }) {
    count += 1
    stdo.line(count)
  }
}`
	c := newConversation(t)
	c.open(path, src)
	label := c.at("definition", path, src, "last 3", 0)
	condition := c.at("definition", path, src, "count >", 0)
	body := c.at("definition", path, src, "count +", 0)
	use := c.at("hover", path, src, "count)", 0)
	decl := c.at("hover", path, src, "count}", 0)
	msgs := c.finish()
	checkDefinition(t, msgs, label, path, src, "last {", "last")
	checkDefinition(t, msgs, condition, path, src, "count}", "count")
	checkDefinition(t, msgs, body, path, src, "count}", "count")
	checkTypeHover(t, msgs, use, "count: i32")
	checkTypeHover(t, msgs, decl, "count: i32")
}
