package lsp

import (
	"maps"
	"slices"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/syntax"
	"github.com/my-rv/zeruleang/compiler/stdlib"
)

// Las tablas del editor conservan la identidad del tipo, incluso si cada
// archivo lo importa con un nombre distinto.
func (x *index) moduleBuiltins() {
	x.exports = x.timeBuiltins()
	x.exports["Atomic"] = &symbol{name: "Atomic", signature: "Atomic<T>", docs: "Atomic value from `zr:sync`. Supports bool, Integer, and @T. Can be moved and cannot be cloned."}
	x.exports["CancelToken"] = x.cancelBuiltin()
	for _, t := range x.exports {
		for _, fn := range t.fields {
			fn.associated = true
		}
	}
	add := func(name, signature, docs string) *symbol {
		s := &symbol{name: name, signature: signature, docs: docs + " Import it from `" + stdlib.ModuleOf(name) + "`.", fields: map[string]*symbol{}}
		x.exports[name] = s
		return s
	}
	add("HashMap", "HashMap<K: Hashable, V>", "Map with unique keys. Lends (K, V) pairs in insertion order.")
	add("HashSet", "HashSet<T: Hashable>", "Set of unique elements. Lends them in insertion order.")
	extern := add("Extern", "Extern", "C functions declared through an interface.")
	putMethod(x.native, extern, "new", &symbol{name: "new", associated: true, signature: "Extern:new<I>(lib: text): I", docs: "Only allowed in top-level constants. Calling C requires unsafe at the unstructured level."})
	lock := add("Lock", "Lock", "Collects the keys of several targets to take them together.")
	key := add("LockKey", "LockKey", "Key that lock provides through as {key}.")
	token := add("LockToken", "@LockToken", "Identifies the permit while it is held.")
	active := add("ActiveLock", "ActiveLock", "A held permit. Release it with release().")
	add("LockOptions", "LockOptions", "Options passed to the [lock] method.")
	add("Lockeable", "interface Lockeable", "A value that can grant a permit with [lock].")
	add("MustLock", "interface MustLock<T>", "Requires a permit to access the fields. Use MustLock<&T> for writing.")
	lock.fields["keys"] = &symbol{name: "keys", associated: true, signature: "Lock:keys(…): Lock", docs: "Collects gates and addresses without taking the permit.", ret: lock}
	putMethod(x.native, lock, "lock", &symbol{name: "lock", signature: "lock(options?: LockOptions): Result<ActiveLock>", docs: "Takes the permit until release() is called."})
	for _, owner := range []*symbol{lock, key} {
		putMethod(x.native, owner, "anyPoisoned", &symbol{name: "anyPoisoned", signature: "anyPoisoned(): bool", docs: "Tells whether any target is poisoned.", ret: x.primitives["bool"]})
		putMethod(x.native, owner, "clearPoison", &symbol{name: "clearPoison", signature: "clearPoison()", docs: "Clears the poison mark from the targets."})
	}
	active.fields["token"] = &symbol{name: "token", signature: "token: @LockToken", docs: token.docs, typ: token}
	active.fields["key"] = &symbol{name: "key", signature: "key: LockKey", docs: key.docs, typ: key}
	putMethod(x.native, active, "release", &symbol{name: "release", signature: "release()", docs: "Releases the permit; its token is no longer accepted."})
}

func (x *index) handleSymbol(fi *fileIndex, d *syntax.StructDecl, s *symbol) {
	x.exports[s.name] = s
	s.signature += "<T>"
	s.docs = builtinDocs[strings.ToLower(s.name)]
	if s.name == "RefLock" {
		s.docs = "Read or write gate of a handle from `zr:sync`. The v field requires lock."
	} else {
		arg := "value: *T"
		if s.name == "VRef" {
			arg = "handle: Ref<T> | IRef<T>"
		}
		putMethod(x.native, s, "new", &symbol{name: "new", associated: true, signature: s.name + ":new(" + arg + "): " + s.name + "<T>", docs: s.docs})
	}
	// El driver analiza las manijas después de Box en una fuente común.
	// Las posiciones del editor apuntan al archivo de las manijas por separado.
	refs, _ := stdlib.Source("zr:refs")
	lines := strings.Count(strings.TrimSuffix(fi.src, refs), "\n")
	locate := func(p syntax.Pos, sym *symbol) {
		p = fi.namePos(p, sym.name)
		p.Line -= lines
		sym.loc = location{URI: pathURI("zr:refs.zr"), Range: sourceSpan(refs, p, sym.name)}
	}
	locate(d.Pos, s)
	for _, field := range d.Fields {
		locate(field.Pos, s.fields[field.Name])
	}
}

// Las firmas se preparan antes de enlazar los imports. Para escribirlas
// con el nombre del lenguaje basta conocer los alias de este archivo.
func (fi *fileIndex) languageName(name string) string {
	if original := fi.nativeAliases[name]; original != "" {
		return original
	}
	return name
}

func (x *index) completion(path string, p position) []map[string]any {
	items := x.cloneCompletion(path, p)
	fi := x.files[path]
	if fi == nil || len(items) != 0 {
		return items
	}
	end := byteOffset(fi.src, p)
	start := end
	for start > 0 && identByte(fi.src[start-1]) {
		start--
	}
	prefix := fi.src[start:end]
	names := map[string]*symbol{}
	// Dentro de las llaves se escribe el nombre exportado. En el resto
	// del archivo solo se ofrece el nombre local, que puede ser un alias.
	for _, imp := range fi.ast.Imports {
		begin := offset(fi.src, imp.Pos)
		if imp.Extend || begin >= start || strings.Contains(fi.src[begin:start], "}") {
			continue
		}
		for name, sym := range x.exports {
			if stdlib.ModuleOf(name) == imp.Path {
				names[name] = sym
			}
		}
		return completionItems(names, prefix)
	}
	if start > 0 && (fi.src[start-1] == '.' || fi.src[start-1] == ':') {
		off := start - 1
		for off > 0 && identByte(fi.src[off-1]) {
			off--
		}
		owner, _, _ := x.lookup(path, protocolPos(fi.src, off))
		if owner == nil && fi.src[start-1] == ':' {
			owner = fi.global.get(fi.src[off : start-1])
		}
		if recv := fi.receivers[start-1]; recv != nil {
			owner = recv
		}
		for s := valueType(owner); s != nil; s = s.owner {
			if s.name == "array" && s.elem != nil && s.arrayLen == "" {
				names["push"] = &symbol{name: "push", signature: "&push(x: *" + symbolType(s.elem) + ")", docs: builtinDocs["push"]}
			}
			maps.Copy(names, s.fields)
			maps.Copy(names, x.native[s])
		}
		maps.DeleteFunc(names, func(_ string, s *symbol) bool { return s.associated != (fi.src[start-1] == ':') })
	} else {
		names["Hashable"] = &symbol{signature: "Hashable", docs: builtinDocs["Hashable"]}
		names["Textable"] = &symbol{signature: "Textable", docs: builtinDocs["Textable"]}
		for name, sym := range fi.global.names {
			if s := canonical(sym); s != nil && x.exports[s.name] == s {
				names[name] = sym
			}
		}
	}
	return completionItems(names, prefix)
}

func identByte(b byte) bool {
	return b == '_' || b >= 'a' && b <= 'z' || b >= 'A' && b <= 'Z' || b >= '0' && b <= '9'
}

func completionItems(names map[string]*symbol, prefix string) []map[string]any {
	items := []map[string]any{}
	for _, name := range slices.Sorted(maps.Keys(names)) {
		if strings.HasPrefix(name, prefix) {
			s := names[name]
			items = append(items, map[string]any{"label": name, "detail": s.signature, "documentation": s.docs})
		}
	}
	return items
}
