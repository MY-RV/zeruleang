package lsp

import (
	"bufio"
	"bytes"
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/compiler/internal/driver"
)

type wireMessage struct {
	ID     int             `json:"id"`
	Method string          `json:"method"`
	Result json.RawMessage `json:"result"`
	Error  json.RawMessage `json:"error"`
	Params json.RawMessage `json:"params"`
}
type conversation struct {
	t     *testing.T
	input bytes.Buffer
	id    int
}

func newConversation(t *testing.T) *conversation {
	c := &conversation{t: t}
	c.request("initialize", map[string]any{})
	c.notify("initialized", map[string]any{})
	return c
}
func (c *conversation) message(v any) {
	c.t.Helper()
	b, e := json.Marshal(v)
	if e != nil {
		c.t.Fatal(e)
	}
	fmt.Fprintf(&c.input, "Content-Length: %d\r\nContent-Type: application/vscode-jsonrpc; charset=utf-8\r\n\r\n", len(b))
	c.input.Write(b)
}
func (c *conversation) request(method string, params any) int {
	c.id++
	c.message(map[string]any{"jsonrpc": "2.0", "id": c.id, "method": method, "params": params})
	return c.id
}
func (c *conversation) notify(method string, params any) {
	c.message(map[string]any{"jsonrpc": "2.0", "method": method, "params": params})
}
func (c *conversation) open(path, src string) {
	c.notify("textDocument/didOpen", map[string]any{"textDocument": document{URI: pathURI(path), Text: src, Version: 1}})
}
func (c *conversation) at(method, path, src, needle string, delta int) int {
	c.t.Helper()
	off := strings.Index(src, needle)
	if off < 0 {
		c.t.Fatalf("missing source %q", needle)
	}
	return c.request("textDocument/"+method, map[string]any{"textDocument": map[string]string{"uri": pathURI(path)}, "position": protocolPos(src, off+delta)})
}
func (c *conversation) finish() []wireMessage {
	c.t.Helper()
	c.request("shutdown", nil)
	c.notify("exit", nil)
	var output bytes.Buffer
	if err := Serve(&c.input, &output); err != nil {
		c.t.Fatal(err)
	}
	r := bufio.NewReader(&output)
	var result []wireMessage
	for r.Buffered() > 0 || output.Len() > 0 {
		b, e := readMessage(r)
		if e != nil {
			c.t.Fatal(e)
		}
		var m wireMessage
		if e = json.Unmarshal(b, &m); e != nil {
			c.t.Fatal(e)
		}
		if len(m.Error) > 0 {
			c.t.Fatalf("protocol error: %s", m.Error)
		}
		result = append(result, m)
	}
	return result
}
func response(t *testing.T, messages []wireMessage, id int) json.RawMessage {
	t.Helper()
	for _, m := range messages {
		if m.ID == id {
			return m.Result
		}
	}
	t.Fatalf("response %d absent", id)
	return nil
}
func diagnostics(t *testing.T, messages []wireMessage, path string) [][]diagnostic {
	t.Helper()
	var result [][]diagnostic
	for _, m := range messages {
		if m.Method != "textDocument/publishDiagnostics" {
			continue
		}
		var p struct {
			URI         string       `json:"uri"`
			Diagnostics []diagnostic `json:"diagnostics"`
		}
		if err := json.Unmarshal(m.Params, &p); err != nil {
			t.Fatal(err)
		}
		if p.URI == pathURI(path) {
			result = append(result, p.Diagnostics)
		}
	}
	return result
}
func writeSource(t *testing.T, path, src string) {
	t.Helper()
	if err := os.WriteFile(path, []byte(src), 0o644); err != nil {
		t.Fatal(err)
	}
}

func TestFiberHover(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `#[sglthrd]
struct Item { n: i32 }
main() {
  item := Item { n: 1 }
  t := fiber#read { return#read item.n }
  t.wait()
}`
	c := newConversation(t)
	c.open(path, src)
	mark := c.at("hover", path, src, "sglthrd", 2)
	launch := c.at("hover", path, src, "fiber#read", 2)
	ms := c.finish()
	if got := string(response(t, ms, mark)); !strings.Contains(got, "cannot leave its thread") {
		t.Errorf("hover for #[sglthrd]: %s", got)
	}
	if got := string(response(t, ms, launch)); !strings.Contains(got, "#[sglthrd]") {
		t.Errorf("hover for fiber: %s", got)
	}
}

func TestInitializeAndDiagnosticsLifecycle(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := "work() {}\nmain() { t := async { work() }; t.wait(); missing() }\n"
	c := newConversation(t)
	c.open(path, src)
	c.notify("textDocument/didChange", map[string]any{"textDocument": map[string]any{"uri": pathURI(path), "version": 2}, "contentChanges": []map[string]string{{"text": "main() {}\n"}}})
	c.notify("textDocument/didSave", map[string]any{"textDocument": map[string]string{"uri": pathURI(path)}, "text": "main() { absent() }\n"})
	c.notify("textDocument/didClose", map[string]any{"textDocument": map[string]string{"uri": pathURI(path)}})
	ms := c.finish()
	ds := diagnostics(t, ms, path)
	if len(ds) != 4 {
		t.Fatalf("diagnostic publishes: %+v", ds)
	}
	errorSeen, warningSeen := false, false
	for _, d := range ds[0] {
		if d.Source != "zerulean" {
			t.Fatal(d)
		}
		if strings.Contains(d.Message, "missing") {
			errorSeen = true
			if d.Severity != 1 || d.Range.Start != (position{Line: 1, Character: 42}) || d.Range.End != (position{Line: 1, Character: 49}) {
				t.Fatalf("error location: %+v", d)
			}
		}
		if strings.Contains(d.Message, "unnecessary block") {
			warningSeen = true
			if d.Severity != 2 {
				t.Fatal(d)
			}
		}
	}
	if !errorSeen || !warningSeen {
		t.Fatalf("missing diagnostics: %+v", ds[0])
	}
	if len(ds[1]) != 0 || len(ds[2]) == 0 || len(ds[3]) != 0 {
		t.Fatalf("change/save/close: %+v", ds)
	}
	var init struct {
		Capabilities struct {
			DefinitionProvider bool   `json:"definitionProvider"`
			HoverProvider      bool   `json:"hoverProvider"`
			PositionEncoding   string `json:"positionEncoding"`
			TextDocumentSync   struct {
				Change int `json:"change"`
			} `json:"textDocumentSync"`
		} `json:"capabilities"`
	}
	if err := json.Unmarshal(response(t, ms, 1), &init); err != nil {
		t.Fatal(err)
	}
	if !init.Capabilities.DefinitionProvider || !init.Capabilities.HoverProvider || init.Capabilities.PositionEncoding != "utf-16" || init.Capabilities.TextDocumentSync.Change != 1 {
		t.Fatalf("capabilities: %+v", init)
	}
}

func TestDefinitionKindsAndScopes(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "main.zr")
	otherPath := filepath.Join(dir, "other.zr")
	extPath := filepath.Join(dir, "num.ext.zr")
	other := `itn struct Remote { id: i32 }
Remote.read(): i32 { return this.id }
itn remote(): i32 { return 7 }
`
	ext := `i32.twice(): i32 { return this * 2 }
`
	src := `import { Remote as Away, remote as imported } from "./other"
extend { twice as doubled } from "./num.ext"
type Pair = { count: i32 }
interface Named { label(): text }
struct First { value: i32 }
struct Second { value: text }
First.read(): i32 { return this.value }
Second.read(): text { return this.value }
First:new(): First { return First { value: 1 } }
enum Color { Red, Blue }
// Adds two integers.
// Returns the total.
add(a: i32, b: i32): i32 { return a + b }
useNamed(n: Named): text { return n.label() }
main() {
 x := 1
 { x := 2; stdo.line(x) }
 stdo.line(x)
 f := First:new()
 s := Second { value: "hi" }
 stdo.line(f.value)
 stdo.line(s.value)
 stdo.line(f.read())
 stdo.line(s.read())
 c: Color = Color.Red
 p: Pair = { count: 3 }
 stdo.line(p.count)
 stdo.line(add(x, 2))
 r := Away { id: 4 }
 stdo.line(r.read())
 stdo.line(imported())
 stdo.line(x.doubled())
 for#rows { break#rows }
 for v in [1, 2] { stdo.line(v) }
}
after() { stdo.line(x) }
`
	writeSource(t, otherPath, other)
	writeSource(t, extPath, ext)
	type expectation struct {
		name, needle                           string
		delta                                  int
		targetPath, targetSource, targetNeedle string
		targetDelta                            int
	}
	checks := []expectation{
		{"parameter", "return a +", 7, path, src, "add(a:", 4},
		{"local shadow", "stdo.line(x) }", 10, path, src, "{ x := 2", 2},
		{"outer local", "stdo.line(x)\n", 10, path, src, " x := 1", 1},
		{"function", "add(x,", 0, path, src, "add(a:", 0},
		{"struct", "First:new()", 0, path, src, "struct First", 7},
		{"field first", "f.value", 2, path, src, "struct First { value", 15},
		{"field second", "line(s.value)", 7, path, src, "struct Second { value", 16},
		{"method first", "f.read", 2, path, src, "First.read", 6},
		{"method second", "s.read", 2, path, src, "Second.read", 7},
		{"associated method", "f := First:new", 11, path, src, "First:new():", 6},
		{"enum", "c: Color", 3, path, src, "enum Color", 5},
		{"enum case", "Color.Red", 6, path, src, "{ Red,", 2},
		{"interface", "n: Named", 3, path, src, "interface Named", 10},
		{"interface method", "n.label", 2, path, src, "{ label():", 2},
		{"alias", "p: Pair", 3, path, src, "type Pair", 5},
		{"alias field", "p.count", 2, path, src, "{ count:", 2},
		{"import type", "r := Away", 5, otherPath, other, "struct Remote", 7},
		{"import function", "imported()", 0, otherPath, other, "remote():", 0},
		{"import method", "r.read", 2, otherPath, other, "Remote.read", 7},
		{"extension", "x.doubled", 2, extPath, ext, "i32.twice", 4},
		{"tag", "break#rows", 6, path, src, "for#rows", 4},
		{"loop local", "stdo.line(v)", 10, path, src, "for v in", 4},
	}
	c := newConversation(t)
	c.open(path, src)
	ids := make([]int, len(checks))
	for i, q := range checks {
		ids[i] = c.at("definition", path, src, q.needle, q.delta)
	}
	noLeak := c.at("definition", path, src, "after() { stdo.line(x)", 19)
	hover := c.at("hover", path, src, "add(x,", 0)
	builtin := c.at("hover", path, src, "stdo.line(x)", 0)
	primitive := c.at("hover", path, src, "a: i32", 3)
	ms := c.finish()
	for i, q := range checks {
		t.Run(q.name, func(t *testing.T) {
			var got location
			if err := json.Unmarshal(response(t, ms, ids[i]), &got); err != nil {
				t.Fatal(err)
			}
			off := strings.Index(q.targetSource, q.targetNeedle) + q.targetDelta
			start := protocolPos(q.targetSource, off)
			end := off
			for end < len(q.targetSource) && ((q.targetSource[end] >= 'a' && q.targetSource[end] <= 'z') || (q.targetSource[end] >= 'A' && q.targetSource[end] <= 'Z') || q.targetSource[end] == '_') {
				end++
			}
			want := location{URI: pathURI(q.targetPath), Range: span{Start: start, End: protocolPos(q.targetSource, end)}}
			if got != want {
				t.Fatalf("got %+v; want %+v; response %s", got, want, response(t, ms, ids[i]))
			}
		})
	}
	if string(response(t, ms, noLeak)) != "null" {
		t.Fatalf("local leaked outside scope: %s", response(t, ms, noLeak))
	}
	for _, q := range []struct {
		id   int
		want string
	}{{hover, "add(a: i32, b: i32): i32"}, {hover, "Adds two integers.\\nReturns the total."}, {builtin, "Standard output"}, {primitive, "Numeric type"}} {
		if !strings.Contains(string(response(t, ms, q.id)), q.want) {
			t.Fatalf("hover lacks %q: %s", q.want, response(t, ms, q.id))
		}
	}
}

func TestImportDiagnosticsAndUnsavedDependency(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "main.zr")
	dep := filepath.Join(dir, "dep.zr")
	src := "import { value } from \"./dep\"\nmain() { n: i32 = value() }\n"
	original := "itn value(): i32 { return unknown }\n"
	writeSource(t, dep, original)
	c := newConversation(t)
	c.open(path, src)
	c.open(dep, "itn value(): text { return \"unsaved\" }\n")
	ms := c.finish()
	root := diagnostics(t, ms, path)
	if len(root) != 2 {
		t.Fatalf("publishes %+v", root)
	}
	if len(root[0]) == 0 || !strings.Contains(root[0][0].Message, "import ./dep") || len(root[0][0].Related) != 1 {
		t.Fatalf("missing projected dependency error: %+v", root[0])
	}
	found := false
	for _, d := range root[1] {
		if d.Range.Start.Line == 1 && d.Severity == 1 {
			found = true
		}
	}
	if !found {
		t.Fatalf("unsaved dependency not checked: %+v", root[1])
	}
}

func TestIndexReusesTokensFromAnalysis(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "main.zr")
	dep := filepath.Join(dir, "dep.zr")
	src := "import { value } from \"./dep\"\nmain() { año := value(); stdo.line(\"😀 {año}\") }\n"
	overlays := map[string]string{path: src, dep: "itn value(): i32 { return 1 }\n"}
	a := driver.Analyze(path, overlays)
	if len(a.Diagnostics) != 0 {
		t.Fatal(a.Diagnostics)
	}
	idx := buildIndex(a)
	for file := range overlays {
		tokens := a.Tokens[file]
		fi := idx.files[file]
		if len(tokens) == 0 || fi == nil || len(fi.tokens) != len(tokens) || &tokens[0] != &fi.tokens[0] {
			t.Fatalf("index did not reuse tokens from %s", file)
		}
	}
	sym, _, _ := idx.lookup(path, protocolPos(src, strings.Index(src, "{año}")+1))
	if sym == nil || sym.loc.Range.Start != protocolPos(src, strings.Index(src, "año :=")) {
		t.Fatalf("definition inside interpolation: %+v", sym)
	}
}

func TestSourcePreludeBoxHover(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `mostrar(primero: bool) {
  b: Box<i32> = primero ? Box:new(7) : Box:new(8)
  stdo.line(b())
}
main() { mostrar(true) }`
	c := newConversation(t)
	c.open(path, src)
	box := c.at("hover", path, src, "Box<i32>", 0)
	newBox := c.at("hover", path, src, "Box:new", len("Box:"))
	definition := c.at("definition", path, src, "Box<i32>", 0)
	msgs := c.finish()
	if got := string(response(t, msgs, box)); !strings.Contains(got, "struct Box") || !strings.Contains(got, "Stores a value on its own") {
		t.Errorf("hover for Box: %s", got)
	}
	if got := string(response(t, msgs, newBox)); !strings.Contains(got, "Box:new") || !strings.Contains(got, "Takes ownership of value") {
		t.Errorf("hover for Box:new: %s", got)
	}
	if got := string(response(t, msgs, definition)); got != "null" {
		t.Errorf("embedded definition has no local file: %s", got)
	}
	if ds := diagnostics(t, msgs, path); len(ds) != 1 || len(ds[0]) != 0 {
		t.Errorf("Box diagnostics: %v", ds)
	}
}

func TestTimeImportHover(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `import { Time as Span, Instant, DateTime } from "zr:time"
main() {
  elapsed := Instant:now() - DateTime:now()
  stdo.line(elapsed.totalMillis())
  Async:sleep(Span:asNanos(0)).wait()
}`
	c := newConversation(t)
	c.open(path, src)
	alias := c.at("hover", path, src, "Span:asNanos", 1)
	constructor := c.at("hover", path, src, "Span:asNanos", 6)
	reader := c.at("hover", path, src, "elapsed.totalMillis()", 9)
	sleep := c.at("hover", path, src, "Async:sleep", 7)
	messages := c.finish()
	for _, q := range []struct {
		id   int
		want string
	}{{alias, "zr:time"}, {constructor, "asNanos(n: Integer | i128 | u128): Time"}, {reader, "totalMillis(): i128"}, {sleep, "Async:sleep(t: Time)"}} {
		if got := string(response(t, messages, q.id)); !strings.Contains(got, q.want) {
			t.Fatalf("hover wants %q, got %s", q.want, got)
		}
	}
}

func TestBrokenFilesAndUTF16(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := "// Reads a number.\ngood(x: i32): i32 { return x }\nmain() {\n message := \"😀\"; value := good(1); stdo.line(value)\n bad := @\n"
	c := newConversation(t)
	c.open(path, src)
	def := c.at("definition", path, src, "good(1)", 1)
	local := c.at("definition", path, src, "stdo.line(value)", 11)
	hover := c.at("hover", path, src, "good(1)", 1)
	ms := c.finish()
	var got location
	if err := json.Unmarshal(response(t, ms, def), &got); err != nil {
		t.Fatal(err)
	}
	if got.Range.Start != (position{Line: 1, Character: 0}) {
		t.Fatal(got)
	}
	if err := json.Unmarshal(response(t, ms, local), &got); err != nil {
		t.Fatal(err)
	}
	off := strings.Index(src, "value :=")
	if got.Range.Start != protocolPos(src, off) {
		t.Fatalf("UTF16: %+v, want %+v", got, protocolPos(src, off))
	}
	if !strings.Contains(string(response(t, ms, hover)), "Reads a number") {
		t.Fatal(string(response(t, ms, hover)))
	}
	ds := diagnostics(t, ms, path)
	if len(ds) == 0 || len(ds[0]) < 2 {
		t.Fatalf("missing lexer/parser diagnostics: %+v", ds)
	}
}

func TestIntegerBitHover(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `main() {
  n: byte = 3
  stdo.line(n.rotateRight(1).countOnes())
  stdo.line(1i128.rotateLeft(2).trailingZeros())
}`
	c := newConversation(t)
	c.open(path, src)
	checks := map[int]string{
		c.at("hover", path, src, ".rotateRight", 1):   "rotateRight(n: u32): u8",
		c.at("hover", path, src, ".countOnes", 1):     "countOnes(): u32",
		c.at("hover", path, src, ".rotateLeft", 1):    "rotateLeft(n: u32): i128",
		c.at("hover", path, src, ".trailingZeros", 1): "least significant bit",
	}
	messages := c.finish()
	for id, want := range checks {
		if got := string(response(t, messages, id)); !strings.Contains(got, want) {
			t.Errorf("expected %q in the help, got %s", want, got)
		}
	}
}

func TestRawTextHover(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `main() {
  units: u16[] = [0xD83D, 44]
  bytes: u8[2] = [0xC3, 44]
  parts := units[0..2].split(",")
  vista := bytes.trim()
  repaired, warning := Text:repair(units[0..1])
  fromBytes, _ := Text:repair(vista)
  decoded, failure := vista as text
  stdo.line(parts.len())
  stdo.line(repaired)
  stdo.line(fromBytes)
  if warning != nil { stdo.line(warning.errmsg()) }
  if failure == nil { stdo.line(decoded) }
}
`
	c := newConversation(t)
	c.open(path, src)
	checks := map[int]string{
		c.at("hover", path, src, ".split", 1):         "split(separator: u16[] | utf16): u16[][]",
		c.at("hover", path, src, ".trim", 1):          "trim(): u8[]",
		c.at("hover", path, src, "Text:repair", 5):    "Text:repair(data: u16[]): (utf16, Error?)",
		c.at("hover", path, src, "line(parts", 5):     "parts: u16[][]",
		c.at("hover", path, src, "line(repaired", 5):  "repaired: utf16",
		c.at("hover", path, src, "line(fromBytes", 5): "fromBytes: text",
		c.at("hover", path, src, "warning.errmsg", 1): "warning: Error?",
		c.at("hover", path, src, "line(decoded", 5):   "decoded: text?",
	}
	messages := c.finish()
	for id, want := range checks {
		if got := string(response(t, messages, id)); !strings.Contains(got, want) {
			t.Errorf("expected hover to contain %q, got %s", want, got)
		}
	}
	for _, batch := range diagnostics(t, messages, path) {
		if len(batch) != 0 {
			t.Errorf("unexpected diagnostics: %+v", batch)
		}
	}
}

func TestInferredTypesAndBlockTargets(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `struct Job { value: i32; owner!?: text }
Job.same(): Job { return this }
Job.Job(): i32 { return this.value }
values(): i32, text { return 1, "hi" }
main() {
 j := Job { value: 1 }
 k := j.same()
 stdo.line(k.value)
 stdo.line(j.Job())
 a, b := values()
 ok := a < 2
 stdo.line(ok)
 stdo.line(b)
 stdo.line(j.owner)
 #outer { defer#outer { stdo.line(1) }; return#outer }
}
`
	c := newConversation(t)
	c.open(path, src)
	field := c.at("definition", path, src, "k.value", 2)
	method := c.at("definition", path, src, "j.Job", 2)
	deferTarget := c.at("definition", path, src, "defer#outer", 6)
	returnTarget := c.at("definition", path, src, "return#outer", 7)
	owner := c.at("hover", path, src, "j.owner", 2)
	boolHover := c.at("hover", path, src, "line(ok)", 5)
	tupleHover := c.at("hover", path, src, "line(b)", 5)
	thisHover := c.at("hover", path, src, "return this }", 7)
	ms := c.finish()
	for _, q := range []struct {
		id     int
		needle string
		delta  int
	}{{field, "{ value:", 2}, {method, "Job.Job()", 4}, {deferTarget, "#outer {", 1}, {returnTarget, "#outer {", 1}} {
		var got location
		if err := json.Unmarshal(response(t, ms, q.id), &got); err != nil {
			t.Fatal(err)
		}
		if got.URI != pathURI(path) || got.Range.Start != protocolPos(src, strings.Index(src, q.needle)+q.delta) {
			t.Fatalf("definition %d: %+v", q.id, got)
		}
	}
	for _, q := range []struct {
		id   int
		want string
	}{{owner, "owner!?: text"}, {boolHover, "ok: bool"}, {tupleHover, "b: utf8"}, {thisHover, "this: Job"}} {
		if !strings.Contains(string(response(t, ms, q.id)), q.want) {
			t.Fatalf("hover %d wants %q: %s", q.id, q.want, response(t, ms, q.id))
		}
	}
}

func TestFramingAndUnknownRequests(t *testing.T) {
	c := newConversation(t)
	id := c.request("unknown/request", nil)
	c.request("shutdown", nil)
	c.notify("exit", nil)
	var output bytes.Buffer
	if err := Serve(&c.input, &output); err != nil {
		t.Fatal(err)
	}
	r := bufio.NewReader(&output)
	found := false
	for r.Buffered() > 0 || output.Len() > 0 {
		b, e := readMessage(r)
		if e != nil {
			t.Fatal(e)
		}
		var m wireMessage
		if e = json.Unmarshal(b, &m); e != nil {
			t.Fatal(e)
		}
		if m.ID == id {
			found = strings.Contains(string(m.Error), "-32601")
		}
	}
	if !found {
		t.Fatal("unknown method did not return -32601")
	}
	for _, bad := range []string{"Content-Length: -1\r\n\r\n", "Content-Length: 999999999\r\n\r\n", "Other: 1\r\n\r\n", "bad\r\n\r\n"} {
		if _, e := readMessage(bufio.NewReader(strings.NewReader(bad))); e == nil {
			t.Fatalf("accepted %q", bad)
		}
	}
}

func TestTupleAndVariadicHoverAndNestedDefinitions(t *testing.T) {
	path := filepath.Join(t.TempDir(), "batch5.zr")
	src := `count(...items: i32[]): usize { return items.len() }
 main() {
 p := (("ana", 30), true)
 (name, age), active := p
 stdo.line(name)
 stdo.line(age)
 stdo.line(p.0.1)
 stdo.line(count(1, 2))
 }`
	c := newConversation(t)
	c.open(path, src)
	nameHover := c.at("hover", path, src, "stdo.line(name)", 10)
	ageHover := c.at("hover", path, src, "stdo.line(age)", 10)
	definition := c.at("definition", path, src, "stdo.line(name)", 10)
	innerHover := c.at("hover", path, src, "p.0.1", 2)
	positionHover := c.at("hover", path, src, "p.0.1", 4)
	positionDefinition := c.at("definition", path, src, "p.0.1", 4)
	signature := c.at("hover", path, src, "count(1, 2)", 1)
	messages := c.finish()
	for _, q := range []struct {
		id   int
		want string
	}{{nameHover, "name: utf8"}, {ageHover, "age: i32"}, {innerHover, "0: (utf8, i32)"}, {positionHover, "1: i32"}, {signature, "...items: i32[]"}} {
		if got := string(response(t, messages, q.id)); !strings.Contains(got, q.want) {
			t.Fatalf("hover wants %q, got %s", q.want, got)
		}
	}
	var loc location
	if err := json.Unmarshal(response(t, messages, definition), &loc); err != nil {
		t.Fatal(err)
	}
	want := protocolPos(src, strings.Index(src, "(name, age)")+1)
	if loc.URI != pathURI(path) || loc.Range.Start != want {
		t.Fatalf("nested binding definition = %+v; want %+v", loc, want)
	}
	if err := json.Unmarshal(response(t, messages, positionDefinition), &loc); err != nil {
		t.Fatal(err)
	}
	want = protocolPos(src, strings.Index(src, "p :="))
	if loc.URI != pathURI(path) || loc.Range.Start != want {
		t.Fatalf("tuple position definition = %+v; want %+v", loc, want)
	}
}

func TestExtensionReceiverDefinitionsAndHover(t *testing.T) {
	dir := t.TempDir()
	path, extPath := filepath.Join(dir, "main.zr"), filepath.Join(dir, "ops.ext.zr")
	ext := `&i32.inc() { this += 1 }
&i32[].clearNumbers() { this.clear() }
<T>&T[].reset() { this.clear() }
`
	src := `extend { inc, clearNumbers, reset } from "./ops.ext"
main() { n := 1; n.inc(); xs := [1, 2]; xs.clearNumbers(); ys := [3]; ys.reset() }
`
	writeSource(t, extPath, ext)
	c := newConversation(t)
	c.open(path, src)
	needles := []string{"n.inc", "xs.clearNumbers", "ys.reset"}
	signatures := []string{"&i32.inc()", "&i32[].clearNumbers()", "<T>&T[].reset()"}
	names := []string{"inc", "clearNumbers", "reset"}
	var definitions, hovers []int
	for _, needle := range needles {
		delta := strings.Index(needle, ".") + 1
		definitions = append(definitions, c.at("definition", path, src, needle, delta))
		hovers = append(hovers, c.at("hover", path, src, needle, delta))
	}
	ms := c.finish()
	for i := range needles {
		var got location
		if err := json.Unmarshal(response(t, ms, definitions[i]), &got); err != nil {
			t.Fatal(err)
		}
		off := strings.Index(ext, names[i]+"()")
		want := location{URI: pathURI(extPath), Range: span{Start: protocolPos(ext, off), End: protocolPos(ext, off+len(names[i]))}}
		if got != want {
			t.Fatalf("%s definition got %+v, want %+v", names[i], got, want)
		}
		var hover struct{ Contents struct{ Value string } }
		if err := json.Unmarshal(response(t, ms, hovers[i]), &hover); err != nil {
			t.Fatal(err)
		}
		if !strings.Contains(hover.Contents.Value, signatures[i]) {
			t.Fatalf("%s hover: %s", names[i], response(t, ms, hovers[i]))
		}
	}
}

func TestPreludeAndImports(t *testing.T) {
	dir := t.TempDir()
	path, depPath := filepath.Join(dir, "main.zr"), filepath.Join(dir, "dep.zr")
	dep := "itn struct Value { n: i32 }\nValue.read(): i32 => this.n\nitn readNumber(): i32 => 7\n"
	writeSource(t, depPath, dep)
	src := `import { Value as Item, readNumber as read } from "./dep"
main() {
 value := Item { n: 2 }
 number: i32 = value.read()
 read()
 stdo.line(number)
}`
	c := newConversation(t)
	c.open(path, src)
	imported := c.at("definition", path, src, "\n read()", 2)
	method := c.at("definition", path, src, "value.read", 6)
	hover := c.at("hover", path, src, "number)", 0)
	primitive := c.at("hover", path, src, "i32", 1)
	output := c.at("hover", path, src, "stdo", 1)
	ms := c.finish()
	for _, q := range []struct {
		id     int
		needle string
	}{{imported, "readNumber():"}, {method, "read():"}} {
		var got location
		if err := json.Unmarshal(response(t, ms, q.id), &got); err != nil {
			t.Fatal(err)
		}
		off := strings.Index(dep, q.needle)
		if got.URI != pathURI(depPath) || got.Range.Start != protocolPos(dep, off) {
			t.Fatalf("wrong imported definition: %+v", got)
		}
	}
	for _, q := range []struct {
		id   int
		want string
	}{{hover, "number: i32"}, {primitive, "Numeric type"}, {output, "Standard output"}} {
		if !strings.Contains(string(response(t, ms, q.id)), q.want) {
			t.Fatalf("hover lacks %q: %s", q.want, response(t, ms, q.id))
		}
	}
}

func TestAtomicImportHover(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `import { Atomic as Celda } from "zr:sync"
leer(b: Celda<bool>) { b.or(true) }
main() {
  n := Celda<u8>:new(1)
  n.add(1)
  n.waitWhileEq(0)
}`
	c := newConversation(t)
	c.open(path, src)
	checks := map[int]string{
		c.at("hover", path, src, "Celda<u8>", 1):   "zr:sync",
		c.at("hover", path, src, "new(1)", 1):      "new(v: u8)",
		c.at("hover", path, src, "b.or", 3):        "or(v: bool",
		c.at("hover", path, src, "n.add", 3):       "add(n: u8",
		c.at("hover", path, src, "waitWhileEq", 1): "waitWhileEq(v: u8",
	}
	messages := c.finish()
	for id, want := range checks {
		if got := string(response(t, messages, id)); !strings.Contains(got, want) {
			t.Fatalf("hover wants %q, got %s", want, got)
		}
	}
}

func TestHoverExamples(t *testing.T) {
	for _, word := range []string{"checked", "lock"} {
		_, code, found := strings.Cut(builtinDocs[word], "```zr\n")
		code, _, end := strings.Cut(code, "\n```")
		if !found || !end {
			t.Fatalf("missing example for %s", word)
		}
		entry := filepath.Join(t.TempDir(), "main.zr")
		src := "main() {\n" + code + "\n}"
		if ds := driver.Analyze(entry, map[string]string{entry: src}).Diagnostics; len(ds) > 0 {
			t.Errorf("%s: %v", word, ds)
		}
	}
}

func TestCalendarAndVoidHover(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `import { DateTime, DateWalker, Weekday } from "zr:time"
f(): void {}
main() {
  _ := DateTime:fromMillis(1i128)
  d := DateTime:now()
  w := d.weekday()
  x := DateWalker:new(d)
  stdo.line(x.date())
}`
	c := newConversation(t)
	c.open(path, src)
	want := map[int]string{
		c.at("hover", path, src, "void", 0):       "no value",
		c.at("hover", path, src, "fromMillis", 0): "fromMillis(n: Integer | i128 | u128)",
		c.at("hover", path, src, "new(", 0):       "DateWalker:new(date: DateTime)",
		c.at("hover", path, src, "weekday()", 2):  "day of the week",
	}
	msgs := c.finish()
	if ds := diagnostics(t, msgs, path); len(ds) != 1 || len(ds[0]) != 0 {
		t.Fatal(ds)
	}
	for id, fragment := range want {
		if got := string(response(t, msgs, id)); !strings.Contains(got, fragment) {
			t.Errorf("want %q, got %s", fragment, got)
		}
	}
}

func TestApproximateTimeHover(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `import { Time } from "zr:time"
extend { years } from "zr:time/inaccurate"
main() { y := Time:asDays(1).years() }`
	c := newConversation(t)
	c.open(path, src)
	id := c.at("hover", path, src, "years()", 0)
	if got := string(response(t, c.finish(), id)); !strings.Contains(got, "whole years") {
		t.Error(got)
	}
}
