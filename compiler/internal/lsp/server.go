// Package lsp implements zerulean's source-only language server over stdio.
package lsp

import (
	"bufio"
	"encoding/json"
	"fmt"
	"io"
	"net/url"
	"path/filepath"
	"sort"
	"strconv"
	"strings"
	"unicode/utf16"
	"unicode/utf8"

	"github.com/my-rv/zeruleang/internal/driver"
	"github.com/my-rv/zeruleang/internal/syntax"
)

type position struct {
	Line      int `json:"line"`
	Character int `json:"character"`
}
type span struct {
	Start position `json:"start"`
	End   position `json:"end"`
}
type location struct {
	URI   string `json:"uri"`
	Range span   `json:"range"`
}
type diagnostic struct {
	Range    span      `json:"range"`
	Severity int       `json:"severity"`
	Source   string    `json:"source"`
	Message  string    `json:"message"`
	Related  []related `json:"relatedInformation,omitempty"`
}
type related struct {
	Location location `json:"location"`
	Message  string   `json:"message"`
}
type document struct {
	URI     string `json:"uri"`
	Text    string `json:"text"`
	Version int    `json:"version"`
}
type request struct {
	JSONRPC string          `json:"jsonrpc"`
	ID      json.RawMessage `json:"id"`
	Method  string          `json:"method"`
	Params  json.RawMessage `json:"params"`
}
type server struct {
	out         io.Writer
	docs        map[string]document
	indexes     map[string]*index
	published   map[string]bool
	shutdown    bool
	initialized bool
}

// Serve reads Content-Length framed JSON-RPC until exit or EOF. stdout contains only protocol messages.
func Serve(in io.Reader, out io.Writer) error {
	s := &server{out: out, docs: map[string]document{}, indexes: map[string]*index{}, published: map[string]bool{}}
	r := bufio.NewReader(in)
	for {
		body, err := readMessage(r)
		if err == io.EOF {
			return nil
		}
		if err != nil {
			return err
		}
		var req request
		if err := json.Unmarshal(body, &req); err != nil {
			if err = s.write(map[string]any{"jsonrpc": "2.0", "id": nil, "error": map[string]any{"code": -32700, "message": "JSON inválido"}}); err != nil {
				return err
			}
			continue
		}
		exit, err := s.handle(req)
		if err != nil {
			return err
		}
		if exit {
			if !s.shutdown {
				return fmt.Errorf("exit antes de shutdown")
			}
			return nil
		}
	}
}

func readMessage(r *bufio.Reader) ([]byte, error) {
	n := -1
	for {
		line, err := r.ReadString('\n')
		if err != nil {
			return nil, err
		}
		if len(line) > 8192 {
			return nil, fmt.Errorf("cabecera LSP demasiado larga")
		}
		line = strings.TrimRight(line, "\r\n")
		if line == "" {
			break
		}
		key, value, ok := strings.Cut(line, ":")
		if !ok {
			return nil, fmt.Errorf("cabecera LSP inválida")
		}
		if strings.EqualFold(key, "Content-Length") {
			var err error
			n, err = strconv.Atoi(strings.TrimSpace(value))
			if err != nil || n < 0 || n > 32<<20 {
				return nil, fmt.Errorf("Content-Length inválido")
			}
		}
	}
	if n < 0 {
		return nil, fmt.Errorf("falta Content-Length")
	}
	body := make([]byte, n)
	_, err := io.ReadFull(r, body)
	return body, err
}
func (s *server) write(v any) error {
	b, err := json.Marshal(v)
	if err != nil {
		return err
	}
	if _, err = fmt.Fprintf(s.out, "Content-Length: %d\r\n\r\n", len(b)); err != nil {
		return err
	}
	_, err = s.out.Write(b)
	return err
}
func (s *server) respond(req request, result any, code int, msg string) error {
	if len(req.ID) == 0 {
		return nil
	}
	v := map[string]any{"jsonrpc": "2.0", "id": req.ID}
	if code != 0 {
		v["error"] = map[string]any{"code": code, "message": msg}
	} else {
		v["result"] = result
	}
	return s.write(v)
}
func decode(params json.RawMessage, v any) bool { return json.Unmarshal(params, v) == nil }
func (s *server) handle(req request) (exit bool, err error) {
	defer func() {
		if r := recover(); r != nil {
			err = s.respond(req, nil, -32603, "no se pudo analizar el fragmento")
		}
	}()
	if req.Method == "exit" {
		return true, nil
	}
	if req.Method == "initialize" {
		s.initialized = true
		return false, s.respond(req, map[string]any{"capabilities": map[string]any{"positionEncoding": "utf-16", "textDocumentSync": map[string]any{"openClose": true, "change": 1, "save": map[string]any{"includeText": true}}, "definitionProvider": true, "hoverProvider": true, "completionProvider": map[string]any{"triggerCharacters": []string{".", "[", ":"}}}, "serverInfo": map[string]any{"name": "zerulean", "version": "0.4.0"}}, 0, "")
	}
	if req.Method == "shutdown" {
		s.shutdown = true
		return false, s.respond(req, nil, 0, "")
	}
	if s.shutdown {
		return false, s.respond(req, nil, -32600, "el servidor está cerrado")
	}
	if !s.initialized {
		return false, s.respond(req, nil, -32002, "el servidor no está inicializado")
	}
	var p struct {
		TextDocument   document `json:"textDocument"`
		Position       position `json:"position"`
		ContentChanges []struct {
			Text  string `json:"text"`
			Range *span  `json:"range"`
		} `json:"contentChanges"`
		Text *string `json:"text"`
	}
	switch req.Method {
	case "initialized", "$/cancelRequest", "$/setTrace":
		return false, nil
	case "textDocument/didOpen", "textDocument/didChange", "textDocument/didSave", "textDocument/didClose":
		if !decode(req.Params, &p) {
			return false, s.respond(req, nil, -32602, "parámetros inválidos")
		}
		path, e := uriPath(p.TextDocument.URI)
		if e != nil {
			return false, s.respond(req, nil, -32602, e.Error())
		}
		switch req.Method {
		case "textDocument/didOpen":
			s.docs[path] = p.TextDocument
		case "textDocument/didChange":
			d, ok := s.docs[path]
			if !ok {
				return false, nil
			}
			if p.TextDocument.Version <= d.Version {
				return false, nil
			}
			for _, c := range p.ContentChanges {
				if c.Range != nil {
					return false, nil
				}
				d.Text = c.Text
			}
			d.Version = p.TextDocument.Version
			s.docs[path] = d
		case "textDocument/didSave":
			d, ok := s.docs[path]
			if ok && p.Text != nil {
				d.Text = *p.Text
				s.docs[path] = d
			}
		case "textDocument/didClose":
			delete(s.docs, path)
			delete(s.indexes, path)
		}
		return false, s.refresh()
	case "workspace/didChangeWatchedFiles":
		return false, s.refresh()
	case "textDocument/definition", "textDocument/hover", "textDocument/completion":
		if !decode(req.Params, &p) {
			return false, s.respond(req, nil, -32602, "parámetros inválidos")
		}
		path, e := uriPath(p.TextDocument.URI)
		if e != nil {
			return false, s.respond(req, nil, -32602, e.Error())
		}
		idx := s.indexes[path]
		if idx == nil {
			a := driver.AnalyzeWithTypes(path, s.overlays())
			idx = buildIndex(a)
		}
		if req.Method == "textDocument/completion" {
			items := idx.completion(path, p.Position)
			// Con el punto recién escrito el parser puede haber descartado
			// el receptor. Completa el selector solo en la copia de consulta.
			if fi := idx.files[path]; fi != nil && len(items) == 0 {
				end := byteOffset(fi.src, p.Position)
				if end > 0 && (fi.src[end-1] == '.' || fi.src[end-1] == ':') && (end == len(fi.src) || !identByte(fi.src[end])) {
					overlays := s.overlays()
					overlays[path] = fi.src[:end] + "__zr_member" + fi.src[end:]
					probe := buildIndex(driver.AnalyzeWithTypes(path, overlays))
					items = probe.completion(path, p.Position)
				}
			}
			return false, s.respond(req, items, 0, "")
		}
		sym, rng, word := idx.lookup(path, p.Position)
		if req.Method == "textDocument/definition" {
			var v any
			if sym != nil && sym.loc.URI != "" {
				v = definitionLocation(sym.loc)
			}
			return false, s.respond(req, v, 0, "")
		}
		var v any
		if sym != nil {
			doc := "```zr\n" + sym.signature + "\n```"
			if sym.docs != "" {
				doc += "\n\n" + sym.docs
			}
			v = map[string]any{"contents": map[string]string{"kind": "markdown", "value": doc}, "range": rng}
		} else if doc := builtinDocs[word]; doc != "" {
			v = map[string]any{"contents": map[string]string{"kind": "markdown", "value": doc}, "range": rng}
		}
		return false, s.respond(req, v, 0, "")
	default:
		return false, s.respond(req, nil, -32601, "método no disponible")
	}
}
func (s *server) overlays() map[string]string {
	m := map[string]string{}
	for p, d := range s.docs {
		m[p] = d.Text
	}
	return m
}
func (s *server) refresh() error {
	all := map[string][]diagnostic{}
	overlays := s.overlays()
	paths := make([]string, 0, len(s.docs))
	for p := range s.docs {
		paths = append(paths, p)
	}
	sort.Strings(paths)
	analyses := map[string]driver.Analysis{}
	for _, path := range paths {
		analyses[path] = driver.AnalyzeWithTypes(path, overlays)
	}
	for _, path := range paths {
		// An open dependency belongs to its containing open project. Checking it
		// as another executable would invent a missing-main diagnostic.
		covered := false
		for _, other := range paths {
			if other == path {
				continue
			}
			if _, contains := analyses[other].Sources[path]; contains {
				_, cycle := analyses[path].Sources[other]
				if !cycle || other < path {
					covered = true
					break
				}
			}
		}
		if covered {
			continue
		}
		a := analyses[path]
		idx := buildIndex(a)
		for source := range a.Sources {
			if _, open := s.docs[source]; open {
				s.indexes[source] = idx
			}
		}
		for p := range a.Sources {
			if a.Prelude != nil && p == a.Prelude.Path {
				continue
			}
			if all[p] == nil {
				all[p] = []diagnostic{}
			}
		}
		for _, e := range a.Diagnostics {
			if e.File == "" {
				e.File = path
			}
			src := a.Sources[e.File]
			rng := sourceSpan(src, e.Pos, "")
			sev := 1
			if e.Severity == syntax.Warning {
				sev = 2
			}
			d := diagnostic{Range: rng, Severity: sev, Source: "zerulean", Message: e.Msg}
			all[e.File] = appendUnique(all[e.File], d)
			if e.File != path {
				for _, f := range a.Files {
					if f.Path != path {
						continue
					}
					for _, imp := range f.Imports {
						if reaches(imp.Target, e.File, map[*syntax.File]bool{}) {
							projected := d
							projected.Range = sourceSpan(a.Sources[path], imp.Pos, "")
							projected.Message = "import " + imp.Path + ": " + e.Msg
							projected.Related = []related{{Location: location{URI: pathURI(e.File), Range: rng}, Message: e.Msg}}
							all[path] = appendUnique(all[path], projected)
						}
					}
				}
			}
		}
	}
	for p := range s.published {
		if _, ok := all[p]; !ok {
			all[p] = []diagnostic{}
		}
	}
	keys := make([]string, 0, len(all))
	for p := range all {
		keys = append(keys, p)
	}
	sort.Strings(keys)
	s.published = map[string]bool{}
	for _, p := range keys {
		params := map[string]any{"uri": pathURI(p), "diagnostics": all[p]}
		if d, ok := s.docs[p]; ok {
			params["version"] = d.Version
		}
		if err := s.write(map[string]any{"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics", "params": params}); err != nil {
			return err
		}
		if len(all[p]) > 0 || s.docs[p].URI != "" {
			s.published[p] = true
		}
	}
	return nil
}
func appendUnique(ds []diagnostic, d diagnostic) []diagnostic {
	for _, old := range ds {
		if old.Message == d.Message && old.Range == d.Range && old.Severity == d.Severity {
			return ds
		}
	}
	return append(ds, d)
}
func reaches(f *syntax.File, path string, seen map[*syntax.File]bool) bool {
	if f == nil || seen[f] {
		return false
	}
	seen[f] = true
	if f.Path == path {
		return true
	}
	for _, i := range f.Imports {
		if reaches(i.Target, path, seen) {
			return true
		}
	}
	return false
}
func uriPath(raw string) (string, error) {
	u, e := url.Parse(raw)
	if e != nil {
		return "", e
	}
	if u.Scheme != "file" || u.Host != "" && u.Host != "localhost" {
		return "", fmt.Errorf("se necesita un URI file local")
	}
	p := filepath.FromSlash(u.Path)
	if !filepath.IsAbs(p) {
		return "", fmt.Errorf("se necesita una ruta absoluta")
	}
	return filepath.Clean(p), nil
}
func pathURI(path string) string {
	return (&url.URL{Scheme: "file", Path: filepath.ToSlash(path)}).String()
}
func offset(src string, p syntax.Pos) int {
	line := 1
	off := 0
	for off < len(src) && line < p.Line {
		if src[off] == '\n' {
			line++
		}
		off++
	}
	end := off
	for end < len(src) && src[end] != '\n' {
		end++
	}
	col := p.Col - 1
	if col < 0 {
		col = 0
	}
	if off+col > end {
		return end
	}
	return off + col
}
func protocolPos(src string, off int) position {
	if off < 0 {
		off = 0
	}
	if off > len(src) {
		off = len(src)
	}
	line := strings.Count(src[:off], "\n")
	start := strings.LastIndex(src[:off], "\n") + 1
	return position{Line: line, Character: len(utf16.Encode([]rune(src[start:off])))}
}
func byteOffset(src string, p position) int {
	start := 0
	for i := 0; i < p.Line; i++ {
		n := strings.IndexByte(src[start:], '\n')
		if n < 0 {
			return len(src)
		}
		start += n + 1
	}
	units := 0
	for start < len(src) && src[start] != '\n' {
		r, n := utf8.DecodeRuneInString(src[start:])
		size := 1
		if r > 0xffff {
			size = 2
		}
		if units+size > p.Character {
			break
		}
		units += size
		start += n
		if units >= p.Character {
			break
		}
	}
	if p.Character <= 0 {
		start = offset(src, syntax.Pos{Line: p.Line + 1, Col: 1})
	}
	return start
}
func sourceSpan(src string, p syntax.Pos, name string) span {
	off := offset(src, p)
	end := off
	if name != "" && strings.HasPrefix(src[off:], name) {
		end += len(name)
	} else {
		for end < len(src) {
			r, n := utf8.DecodeRuneInString(src[end:])
			if !(r == '_' || r > 127 || r >= 'a' && r <= 'z' || r >= 'A' && r <= 'Z' || r >= '0' && r <= '9') {
				break
			}
			end += n
		}
		if end == off && end < len(src) && src[end] != '\n' {
			_, n := utf8.DecodeRuneInString(src[end:])
			end += n
		}
	}
	return span{Start: protocolPos(src, off), End: protocolPos(src, end)}
}
