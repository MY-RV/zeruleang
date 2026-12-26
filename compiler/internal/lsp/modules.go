package lsp

import (
	"maps"
	"slices"
	"strings"

	"github.com/my-rv/zeruleang/internal/syntax"
	"github.com/my-rv/zeruleang/stdlib"
)

// Las tablas del editor conservan la identidad del tipo, incluso si cada
// archivo lo importa con un nombre distinto.
func (x *index) moduleBuiltins() {
	x.exports = x.timeBuiltins()
	x.exports["Atomic"] = &symbol{name: "Atomic", signature: "Atomic<T>", docs: "Valor atómico de `zr:sync`. Admite bool, Integer y @T. Se mueve y no se clona."}
	x.exports["CancelToken"] = x.cancelBuiltin()
	for _, t := range x.exports {
		for _, fn := range t.fields {
			fn.associated = true
		}
	}
	add := func(name, signature, docs string) *symbol {
		s := &symbol{name: name, signature: signature, docs: docs + " Se importa de `" + stdlib.ModuleOf(name) + "`.", fields: map[string]*symbol{}}
		x.exports[name] = s
		return s
	}
	add("HashMap", "HashMap<K: Hashable, V>", "Mapa de claves únicas. Presta pares (K, V) en orden de inserción.")
	add("HashSet", "HashSet<T: Hashable>", "Conjunto de elementos únicos. Los presta en orden de inserción.")
	extern := add("Extern", "Extern", "Funciones de C declaradas mediante una interfaz.")
	putMethod(x.native, extern, "new", &symbol{name: "new", associated: true, signature: "Extern:new<I>(lib: text): I", docs: "Solo en constantes de nivel superior. Llamar a C requiere unsafe de nivel unstructured."})
	lock := add("Lock", "Lock", "Reúne las llaves de varios destinos para tomarlos juntos.")
	key := add("LockKey", "LockKey", "Llave que entrega lock con as {key}.")
	token := add("LockToken", "@LockToken", "Identifica el permiso mientras sigue tomado.")
	active := add("ActiveLock", "ActiveLock", "Permiso tomado. Se suelta con release().")
	add("LockOptions", "LockOptions", "Opciones que recibe el método [lock].")
	add("Lockeable", "interface Lockeable", "Un valor que puede entregar un permiso con [lock].")
	add("MustLock", "interface MustLock<T>", "Exige un permiso para acceder a los campos. Usa MustLock<&T> para escritura.")
	lock.fields["keys"] = &symbol{name: "keys", associated: true, signature: "Lock:keys(…): Lock", docs: "Reúne portillas y direcciones sin tomar el permiso.", ret: lock}
	putMethod(x.native, lock, "lock", &symbol{name: "lock", signature: "lock(opciones?: LockOptions): Result<ActiveLock>", docs: "Toma el permiso hasta que se llame a release()."})
	for _, owner := range []*symbol{lock, key} {
		putMethod(x.native, owner, "anyPoisoned", &symbol{name: "anyPoisoned", signature: "anyPoisoned(): bool", docs: "Indica si algún destino quedó envenenado.", ret: x.primitives["bool"]})
		putMethod(x.native, owner, "clearPoison", &symbol{name: "clearPoison", signature: "clearPoison()", docs: "Quita la marca de envenenamiento de los destinos."})
	}
	active.fields["token"] = &symbol{name: "token", signature: "token: @LockToken", docs: token.docs, typ: token}
	active.fields["key"] = &symbol{name: "key", signature: "key: LockKey", docs: key.docs, typ: key}
	putMethod(x.native, active, "release", &symbol{name: "release", signature: "release()", docs: "Suelta el permiso y deja de admitir su token."})
}

func (x *index) handleSymbol(fi *fileIndex, d *syntax.StructDecl, s *symbol) {
	x.exports[s.name] = s
	s.signature += "<T>"
	s.docs = builtinDocs[strings.ToLower(s.name)]
	if s.name == "RefLock" {
		s.docs = "Portilla de lectura o escritura de una manija de `zr:sync`. El campo v requiere lock."
	} else {
		arg := "valor: *T"
		if s.name == "VRef" {
			arg = "manija: Ref<T> | IRef<T>"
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
