package lsp

import (
	"regexp"
	"strings"
)

// El método aún puede estar incompleto en el AST. Solo se propone en la
// cabecera de un tipo propio, también cuando el editor ya cerró el corchete.
var cloneHeader = regexp.MustCompile(`^\s*(?:(?:pub|prv|itn|loc)\s+)?([[:alpha:]_][[:alnum:]_]*)(<[^.]+>)?\.(\[?[[:alpha:]]*)$`)

func (x *index) cloneCompletion(path string, p position) []map[string]any {
	items := []map[string]any{}
	fi := x.files[path]
	if fi == nil {
		return items
	}
	end := byteOffset(fi.src, p)
	line := fi.src[strings.LastIndexByte(fi.src[:end], '\n')+1 : end]
	m := cloneHeader.FindStringSubmatch(line)
	if m == nil || !strings.HasPrefix("[clone]", m[3]) {
		return items
	}
	owner := fi.global.get(m[1])
	if owner == nil || owner.loc.URI != pathURI(path) || !(strings.HasPrefix(owner.signature, "struct ") || strings.HasPrefix(owner.signature, "enum ")) {
		return items
	}
	start := end - len(m[3])
	if suffix := strings.TrimPrefix("[clone]", m[3]); strings.HasPrefix(fi.src[end:], suffix) {
		end += len(suffix)
	} else if strings.HasPrefix(fi.src[end:], "]") {
		end++
	}
	typ := m[1] + m[2]
	return append(items, map[string]any{
		"label": "[clone]", "kind": 2, "detail": typ + ".[clone](): " + typ,
		"documentation": "Defines the value clone returns for this type, including when nested inside another type.",
		"textEdit":      map[string]any{"range": span{Start: protocolPos(fi.src, start), End: protocolPos(fi.src, end)}, "newText": "[clone]"},
	})
}
