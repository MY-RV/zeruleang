package lsp

import (
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// Los tipos de una instancia se conservan también mientras se escribe la
// llamada y el revisor todavía no puede dar el tipo de su resultado.
func (x *index) collectionType(fi *fileIndex, owner *symbol, args []*syntax.TypeExpr) *symbol {
	if owner == nil || !(owner == x.exports["HashMap"] && len(args) == 2 || owner == x.exports["HashSet"] && len(args) == 1) {
		return nil
	}
	var types []string
	for _, a := range args {
		types = append(types, fi.typeText(a))
	}
	return x.collectionSymbol(owner, types)
}

func (x *index) collectionSymbol(base *symbol, args []string) *symbol {
	name := base.name + "<" + strings.Join(args, ", ") + ">"
	key := args[0]
	elem := key
	if len(args) == 2 {
		elem = "(" + strings.Join(args, ", ") + ")"
	}
	s := collectionTraversal(elem)
	if len(args) == 2 {
		s.item = &symbol{elems: []*symbol{{name: key}, {name: args[1]}}}
	}
	s.name, s.signature, s.docs, s.owner = name, name, base.docs, base
	method := func(n, signature, docs string, ret *symbol) {
		s.fields[n] = &symbol{name: n, signature: signature, docs: docs, ret: ret}
	}
	method("new", name+":new(): "+name, "Crea la colección vacía.", s)
	s.fields["new"].associated = true
	method("len", "len(): usize", "Cantidad de entradas.", x.primitives["usize"])
	method("clear", "&clear()", "Suelta las entradas en orden de inserción.", nil)
	method("dispose", "*dispose()", "Entrega la colección y suelta sus entradas en orden.", nil)
	if len(args) == 1 {
		method("add", "&add(x: *"+key+")", "Agrega el elemento si todavía no está.", nil)
		method("tryAdd", "&tryAdd(x: *"+key+"): Result<void>", "Si ya está, devuelve el error «ya está» y conserva el conjunto.", nil)
		method("remove", "&remove(x: "+key+"): Result<void>", "Quita el elemento o devuelve un error si falta.", nil)
		method("contains", "contains(x: "+key+"): bool", "Comprueba si el conjunto tiene el elemento.", x.primitives["bool"])
		return s
	}
	v := args[1]
	pair := "(k: *" + key + ", v: *" + v + ")"
	method("set", "&set"+pair, "Pone el valor. Reemplazarlo conserva su lugar.", nil)
	method("trySet", "&trySet"+pair+": Result<void>", "Si la clave ya está, devuelve el error «la clave ya está» y conserva el mapa.", nil)
	optional := strings.TrimSuffix(v, "?") + "?"
	method("get", "get(k: "+key+"): "+optional, "Presta el valor o devuelve nil si falta la clave.", &symbol{name: optional})
	method("getOrSet", "&getOrSet"+pair+": &"+v, "Presta el valor en exclusiva. Si la clave no estaba, primero pone v.", nil)
	method("remove", "&remove(k: "+key+"): Result<"+v+">", "Entrega el valor o devuelve el error «la clave no está».", nil)
	method("contains", "contains(k: "+key+"): bool", "Comprueba si la clave está, incluso cuando su valor es nil.", x.primitives["bool"])
	for n, typ := range map[string]string{"keys": key, "values": v} {
		view := collectionTraversal(typ)
		method(n, n+"(): "+view.name, "Recorrido prestado en orden de inserción, sin copiar.", view)
	}
	return s
}

func collectionTraversal(elem string) *symbol {
	result := "Iterable<" + elem + ">"
	if t, ok := ir.Lookup(elem); ok && ir.CollectionCopies(t) {
		result = elem + "[]"
	}
	s := &symbol{name: "Iterable<" + elem + ">", fields: map[string]*symbol{}, item: &symbol{name: elem}}
	for n, sig := range map[string]string{
		"map":      "map<U>(f: (" + elem + ") => U): U[]",
		"filter":   "filter(f: (" + elem + ") => bool): " + result,
		"get":      "get(i: usize): " + strings.TrimSuffix(elem, "?") + "?",
		"contains": "contains(x: " + elem + "): bool",
		"indexOf":  "indexOf(x: " + elem + "): usize?",
		"toSorted": "toSorted(antes?: (a: " + elem + ", b: " + elem + ") => bool): " + elem + "[]",
	} {
		s.fields[n] = &symbol{name: n, signature: sig, docs: builtinDocs[n]}
		if n == "filter" && strings.HasPrefix(result, "Iterable<") {
			s.fields[n].docs = "Presta los elementos que cumplen el predicado, sin clonarlos."
		}
	}
	return s
}
