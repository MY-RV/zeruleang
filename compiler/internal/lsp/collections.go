package lsp

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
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
	method("new", name+":new(): "+name, "Creates an empty collection.", s)
	s.fields["new"].associated = true
	method("len", "len(): usize", "Number of entries.", x.primitives["usize"])
	method("clear", "&clear()", "Drops the entries in insertion order.", nil)
	method("dispose", "*dispose()", "Takes the collection and drops its entries in order.", nil)
	if len(args) == 1 {
		method("add", "&add(x: *"+key+")", "Adds the element if it is not there yet.", nil)
		method("tryAdd", "&tryAdd(x: *"+key+"): Result<void>", "If it is already there, returns the error \"already present\" and leaves the set unchanged.", nil)
		method("remove", "&remove(x: "+key+"): Result<void>", "Removes the element, or returns an error if it is missing.", nil)
		method("contains", "contains(x: "+key+"): bool", "Checks whether the set has the element.", x.primitives["bool"])
		return s
	}
	v := args[1]
	pair := "(k: *" + key + ", v: *" + v + ")"
	method("set", "&set"+pair, "Sets the value. Replacing it keeps its place in the order.", nil)
	method("trySet", "&trySet"+pair+": Result<void>", "If the key is already there, returns the error \"key already present\" and leaves the map unchanged.", nil)
	result := "Result<" + v + ">"
	method("get", "get(k: "+key+"): "+result, "Lends the value, or gives the error “the key is missing”.\n\n```zr\nv, e := map.get(k)\n```", &symbol{name: result})
	method("getOrSet", "&getOrSet"+pair+": &"+v, "Lends the value exclusively. If the key was missing, sets v first.", nil)
	method("remove", "&remove(k: "+key+"): Result<"+v+">", "Gives you the value, or returns the error \"key not found\".", nil)
	method("contains", "contains(k: "+key+"): bool", "Checks whether the key is there, even when its value is nil.", x.primitives["bool"])
	for n, typ := range map[string]string{"keys": key, "values": v} {
		view := collectionTraversal(typ)
		method(n, n+"(): "+view.name, "Borrowed iteration in insertion order, without copying.", view)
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
		"get":      "get(i: usize): Result<" + elem + ">",
		"contains": "contains(x: " + elem + "): bool",
		"indexOf":  "indexOf(x: " + elem + "): usize?",
		"toSorted": "toSorted(before?: (a: " + elem + ", b: " + elem + ") => bool): " + elem + "[]",
	} {
		s.fields[n] = &symbol{name: n, signature: sig, docs: builtinDocs[n]}
		if n == "filter" && strings.HasPrefix(result, "Iterable<") {
			s.fields[n].docs = "Lends the elements that match the predicate, without cloning them."
		}
	}
	return s
}
