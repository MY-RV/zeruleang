package rust

import (
	"encoding/json"
	"fmt"
	"sort"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

const RustdocFormatVersion = 61
const RustdocToolchainVersion = "1.100.1"

type Library struct {
	Values      map[*ir.ExternalConstant]*ExternalCall
	Conversions []Conversion
	Module      *ir.ExternalModule
	Names       map[ir.Declaration]string
	Calls       map[*ir.Func]*ExternalCall
	Types       map[ir.Type]string
}
type ExternalCall struct {
	TraitSelf   string
	Obligations map[int][]BoundaryBound
	Path        string
	Params      []json.RawMessage
	Result      json.RawMessage
	ResultPair  bool
	Shape       *boundaryShape
	Borrowed    bool
	Trait       bool
	TraitPath   string
	Operator    string
}
type docItem struct {
	Name       string                     `json:"name"`
	Visibility json.RawMessage            `json:"visibility"`
	Inner      map[string]json.RawMessage `json:"inner"`
}
type docPath struct {
	Path []string `json:"path"`
	Kind string   `json:"kind"`
}
type rustdoc struct {
	Format int                 `json:"format_version"`
	Root   json.RawMessage     `json:"root"`
	Index  map[string]*docItem `json:"index"`
	Paths  map[string]docPath  `json:"paths"`
}
type importer struct {
	traitItems map[*ir.ExternalTrait][]json.RawMessage
	doc        rustdoc
	lib        *Library
	module     *ir.Module
	types      map[string]ir.Type
	crate      string
}

func id(raw json.RawMessage) string { return strings.Trim(string(raw), `"`) }
func object(raw json.RawMessage) map[string]json.RawMessage {
	var x map[string]json.RawMessage
	_ = json.Unmarshal(raw, &x)
	return x
}
func str(raw json.RawMessage) string { var s string; _ = json.Unmarshal(raw, &s); return s }
func ids(raw json.RawMessage) []json.RawMessage {
	var xs []json.RawMessage
	_ = json.Unmarshal(raw, &xs)
	return xs
}
func public(item *docItem) bool { return item != nil && str(item.Visibility) == "public" }
func ParseRustdoc(data []byte, crate string) (*Library, error) {
	im := &importer{traitItems: map[*ir.ExternalTrait][]json.RawMessage{}, crate: crate, types: map[string]ir.Type{}, module: &ir.Module{Path: "rust:" + crate}}
	if err := json.Unmarshal(data, &im.doc); err != nil {
		return nil, fmt.Errorf("rustdoc JSON inválido: %w", err)
	}
	if im.doc.Format != RustdocFormatVersion {
		return nil, fmt.Errorf("formato rustdoc %d no soportado: usa formato %d", im.doc.Format, RustdocFormatVersion)
	}
	im.lib = &Library{Values: map[*ir.ExternalConstant]*ExternalCall{}, Module: &ir.ExternalModule{Declarations: map[string]ir.Declaration{}, Methods: map[ir.Type]map[string]*ir.Func{}, TraitMethods: map[ir.Declaration]map[ir.Type]map[string]*ir.Func{}}, Names: map[ir.Declaration]string{}, Calls: map[*ir.Func]*ExternalCall{}, Types: map[ir.Type]string{}}
	exports := map[string][]string{}
	root := im.doc.Index[id(im.doc.Root)]
	if root != nil {
		for _, iid := range ids(object(root.Inner["module"])["items"]) {
			item := im.doc.Index[id(iid)]
			if !public(item) {
				continue
			}
			key := id(iid)
			name := item.Name
			if u := object(item.Inner["use"]); u != nil {
				key = id(u["id"])
				name = str(u["name"])
			}
			if key != "" && name != "" {
				exports[key] = append(exports[key], name)
				if len(exports[key]) == 1 {
					im.doc.Paths[key] = docPath{Path: []string{strings.ReplaceAll(crate, "-", "_"), name}}
				}
			}
		}
	}
	keys := make([]string, 0, len(im.doc.Index))
	for k := range im.doc.Index {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	for _, k := range keys {
		item := im.doc.Index[k]
		if !public(item) {
			continue
		}
		if item.Inner["struct"] != nil || item.Inner["enum"] != nil || item.Inner["union"] != nil {
			im.nominal(k, item.Name)
		}
	}
	for _, k := range keys {
		item := im.doc.Index[k]
		if !public(item) {
			continue
		}
		path := im.path(k, item.Name)
		var decl ir.Declaration
		if t := im.types[k]; t != nil {
			st := t.(*ir.Struct)
			decl = st
			raw := item.Inner["struct"]
			if raw == nil {
				raw = item.Inner["enum"]
			}
			if raw == nil {
				raw = item.Inner["union"]
			}
			body := object(raw)
			plain := object(object(body["kind"])["plain"])
			for _, fid := range ids(plain["fields"]) {
				field := im.doc.Index[id(fid)]
				if public(field) {
					raw := field.Inner["struct_field"]
					typ := im.typ(raw, st)
					if im.containsResult(raw) || containsBorrow(raw) {
						typ = im.nativeOpaque(raw, st, "desarmar un campo externo con representación nativa; conserva el valor opaco")
					}
					st.Fields = append(st.Fields, &ir.Field{Name: field.Name, Type: typ, Vis: "pub"})
				}
			}
			for _, iid := range ids(body["impls"]) {
				im.implementation(iid, st, nil)
			}
		}
		if len(exports[k]) == 0 {
			continue
		}
		if raw := item.Inner["function"]; raw != nil {
			fn := im.function(item.Name, raw, nil, path)
			decl = fn
			im.lib.Names[fn] = path
		}
		if raw := item.Inner["constant"]; raw != nil {
			c := im.constant(item.Name, object(raw)["type"], nil, path)
			decl = c
			im.lib.Names[c] = path
		}
		if raw := item.Inner["trait"]; raw != nil {
			trait := &ir.ExternalTrait{Name: item.Name, Module: im.module}
			decl = trait
			im.lib.Names[trait] = path
			im.lib.Module.TraitMethods[trait] = map[ir.Type]map[string]*ir.Func{}
			im.traitItems[trait] = ids(object(raw)["items"])
			for _, iid := range ids(object(raw)["implementations"]) {
				im.implementation(iid, nil, trait)
			}
		}
		if decl != nil {
			for _, name := range exports[k] {
				im.lib.Module.Declarations[name] = decl
			}
		}
	}
	im.conversions()
	return im.lib, nil
}
func (im *importer) path(key, name string) string {
	if p, ok := im.doc.Paths[key]; ok {
		return strings.Join(p.Path, "::")
	}
	if name != "" {
		return strings.ReplaceAll(im.crate, "-", "_") + "::" + name
	}
	return ""
}
func (im *importer) nominal(key, name string) ir.Type {
	if t := im.types[key]; t != nil {
		return t
	}
	st := &ir.Struct{Name: name, Vis: "pub", Module: im.module, External: true, Protocols: map[string]*ir.Func{}}
	im.types[key] = st
	im.lib.Types[st] = im.path(key, name)
	im.lib.Names[st] = im.path(key, name)
	return st
}
func (im *importer) typ(raw json.RawMessage, self ir.Type) ir.Type {
	if len(raw) == 0 || string(raw) == "null" {
		return ir.Void
	}
	x := object(raw)
	if p := str(x["primitive"]); p != "" {
		if p == "str" {
			return ir.String
		}
		if t, ok := ir.Lookup(p); ok {
			return t
		}
		return im.opaque(p)
	}
	if g := str(x["generic"]); g != "" {
		if g == "Self" && self != nil {
			return self
		}
		return im.opaque("externo")
	}
	if b := object(x["borrowed_ref"]); b != nil {
		return im.typ(b["type"], self)
	}
	if r := object(x["resolved_path"]); r != nil {
		name := str(r["path"])
		if name == "" {
			name = str(r["name"])
		}
		parts := strings.Split(name, "::")
		base := parts[len(parts)-1]
		var args []ir.Type
		a := object(object(r["args"])["angle_bracketed"])
		for _, v := range ids(a["args"]) {
			if tr := object(v)["type"]; tr != nil {
				args = append(args, im.typ(tr, self))
			}
		}
		switch im.standardPath(r, base) {
		case "String":
			return ir.String
		case "Option":
			if len(args) > 0 {
				return ir.OptionalOf(args[0])
			}
		case "Vec":
			if len(args) > 0 {
				return ir.ArrayOf(args[0])
			}
		case "Result":
			if len(args) > 0 {
				return ir.TupleOf(ir.OptionalOf(args[0]), ir.OptionalOf(ir.Error))
			}
		}
		key := id(r["id"])
		if len(args) > 0 {
			var names []string
			for _, arg := range ids(a["args"]) {
				if raw := object(arg)["type"]; raw != nil {
					names = append(names, im.rawType(raw, self))
				}
			}
			return im.opaque(im.path(key, name) + "<" + strings.Join(names, ", ") + ">")
		}
		if t := im.types[key]; t != nil {
			return t
		}
		if item := im.doc.Index[key]; item != nil && (item.Inner["struct"] != nil || item.Inner["enum"] != nil) {
			return im.nominal(key, item.Name)
		}
		path := im.path(key, name)
		return im.opaque(path)
	}
	if a := x["slice"]; a != nil {
		return ir.ArrayOf(im.typ(a, self))
	}
	if a := x["tuple"]; a != nil {
		var ts []ir.Type
		for _, r := range ids(a) {
			ts = append(ts, im.typ(r, self))
		}
		if len(ts) == 0 {
			return ir.Void
		}
		return ir.TupleOf(ts...)
	}
	return im.opaque("externo")
}
func (im *importer) opaque(name string) ir.Type {
	key := "opaque:" + name
	if t := im.types[key]; t != nil {
		return t
	}
	t := &ir.Opaque{Name: name}
	im.types[key] = t
	im.lib.Types[t] = name
	return t
}
func (im *importer) function(name string, raw json.RawMessage, owner ir.Type, path string) *ir.Func {
	b := object(raw)
	sig := object(b["sig"])
	fn := &ir.Func{External: true, Name: name, Module: im.module, Vis: "pub", Owner: owner, Associated: owner != nil, Ret: im.typ(sig["output"], owner)}
	fn.Waits = string(object(b["header"])["is_async"]) == "true"
	meta := &ExternalCall{Path: path, Result: sig["output"], Shape: im.shape(sig["output"])}
	if out := object(meta.Result); out["borrowed_ref"] != nil {
		meta.Borrowed = true
	}
	if r := object(object(meta.Result)["resolved_path"]); r != nil {
		meta.ResultPair = im.standardPath(r, "Result") == "Result"
	}
	compoundBorrow := nestedBorrow(meta.Result)
	if ref := object(object(meta.Result)["borrowed_ref"]); ref != nil && im.containsResult(ref["type"]) {
		compoundBorrow = true
	}
	compoundResult := object(meta.Result)["tuple"] != nil && im.containsResult(meta.Result)
	if compoundBorrow || compoundResult {
		reason := "desarmar un retorno externo con préstamos anidados; conserva el valor opaco y pásalo a otra función externa"
		if compoundResult && !compoundBorrow {
			reason = "desarmar un retorno externo compuesto con Result; conserva el valor opaco"
		}
		fn.Ret = im.nativeOpaque(meta.Result, owner, reason)
		meta.ResultPair = false
		meta.Borrowed = false
		meta.Shape = nil
	}
	fn.ValueOrError = meta.ResultPair && (meta.Shape == nil || !meta.Shape.Optional)
	for _, input := range ids(sig["inputs"]) {
		pair := ids(input)
		if len(pair) != 2 {
			continue
		}
		n := str(pair[0])
		t := im.typ(pair[1], owner)
		reason := ""
		if im.containsResult(pair[1]) {
			t = im.nativeOpaque(pair[1], owner, "")
			reason = "enviar una pareja valor/error a una firma externa; conserva el Result opaco porque su error original no se puede reconstruir"
		} else if nestedBorrow(pair[1]) {
			t = im.nativeOpaque(pair[1], owner, "")
			reason = "enviar un contenedor de vistas a una firma externa; conserva el valor opaco"
		}
		mode := "*"
		if ref := object(object(pair[1])["borrowed_ref"]); ref != nil {
			mode = ""
			if string(ref["is_mutable"]) == "true" {
				mode = "&"
			}
		}
		v := &ir.Var{Name: n, Type: t, Mode: mode, Param: true, ExternalInputReason: reason}
		if n == "self" && owner != nil {
			v.Type = owner
			fn.Receiver = v
			fn.Associated = false
			continue
		}
		fn.Params = append(fn.Params, v)
		meta.Params = append(meta.Params, pair[1])
	}
	if meta.Borrowed {
		ref := object(object(meta.Result)["borrowed_ref"])
		life := str(ref["lifetime"])
		borrow := &ir.BorrowResult{Static: life == "'static", Mutable: string(ref["is_mutable"]) == "true"}
		if !borrow.Static {
			if fn.Receiver != nil && fn.Receiver.Mode != "*" && life == "" {
				borrow.Sources = []int{-1}
			} else {
				for _, input := range ids(sig["inputs"]) {
					pair := ids(input)
					if len(pair) != 2 {
						continue
					}
					r := object(object(pair[1])["borrowed_ref"])
					if r == nil {
						continue
					}
					if life != "" && str(r["lifetime"]) != life {
						continue
					}
					n := str(pair[0])
					if n == "self" {
						borrow.Sources = append(borrow.Sources, -1)
					} else {
						for i, p := range fn.Params {
							if p.Name == n {
								borrow.Sources = append(borrow.Sources, i)
							}
						}
					}
				}
			}
		}
		fn.ReturnBorrow = borrow
	}
	im.obligations(raw, meta)
	im.lib.Calls[fn] = meta
	return fn
}
func (im *importer) implementation(raw json.RawMessage, owner ir.Type, trait *ir.ExternalTrait) {
	item := im.doc.Index[id(raw)]
	if item == nil {
		return
	}
	b := object(item.Inner["impl"])
	if b == nil {
		return
	}
	if trait != nil {
		owner = im.typ(b["for"], nil)
		if _, opaque := owner.(*ir.Opaque); opaque {
			return
		}
	}
	if owner == nil {
		return
	}
	tr := object(b["trait"])
	traitName := str(tr["path"])
	if traitName == "" {
		traitName = str(tr["name"])
	}
	// Map the native comparison/display contracts without introducing implementations.
	if trait == nil && tr != nil {
		st, ok := owner.(*ir.Struct)
		if !ok {
			return
		}
		protocol := ""
		switch traitName {
		case "Display", "core::fmt::Display":
			protocol = "[string]"
		case "PartialEq", "Eq":
			protocol = "[==]"
		case "PartialOrd", "Ord":
			protocol = "[<]"
		case "Copy":
			st.Small = true
		}
		if protocol != "" {
			fn := &ir.Func{Name: protocol, Owner: owner, Receiver: &ir.Var{Type: owner}, Ret: ir.Bool, Vis: "pub", Module: im.module, Protocol: true}
			if protocol == "[string]" {
				fn.Ret = ir.String
			} else {
				fn.Params = []*ir.Var{{Type: owner}}
			}
			st.Protocols[protocol] = fn
			if im.lib.Module.Methods[owner] == nil {
				im.lib.Module.Methods[owner] = map[string]*ir.Func{}
			}
			im.lib.Module.Methods[owner][protocol] = fn
			im.lib.Calls[fn] = &ExternalCall{Operator: protocol}
		}
		return
	}
	table := im.lib.Module.Methods
	if trait != nil {
		table = im.lib.Module.TraitMethods[trait]
	}
	if table[owner] == nil {
		table[owner] = map[string]*ir.Func{}
	}
	items := ids(b["items"])
	if trait != nil {
		items = append(append([]json.RawMessage(nil), im.traitItems[trait]...), items...)
	}
	for _, iid := range items {
		it := im.doc.Index[id(iid)]
		if it != nil && public(it) && it.Inner["assoc_const"] != nil {
			if st, ok := owner.(*ir.Struct); ok {
				if st.Constants == nil {
					st.Constants = map[string]*ir.ExternalConstant{}
				}
				c := im.constant(it.Name, object(it.Inner["assoc_const"])["type"], owner, im.lib.Types[owner]+"::"+it.Name)
				st.Constants[it.Name] = c
				im.lib.Names[c] = im.lib.Types[owner] + "::" + it.Name
			}
		}
		if it == nil || it.Inner["function"] == nil || (trait == nil && !public(it)) {
			continue
		}
		fn := im.function(it.Name, it.Inner["function"], owner, im.lib.Types[owner]+"::"+it.Name)
		im.lib.Calls[fn].Trait = trait != nil
		if trait != nil {
			im.lib.Calls[fn].TraitPath = im.lib.Names[trait]
			im.lib.Calls[fn].TraitSelf = im.rawType(b["for"], nil)
		}
		table[owner][it.Name] = fn
	}
}

func (im *importer) standardPath(r map[string]json.RawMessage, _ string) string {
	path := strings.Join(im.doc.Paths[id(r["id"])].Path, "::")
	switch path {
	case "alloc::string::String", "std::string::String":
		return "String"
	case "alloc::vec::Vec", "std::vec::Vec":
		return "Vec"
	case "core::option::Option", "std::option::Option":
		return "Option"
	case "core::result::Result", "std::result::Result":
		return "Result"
	}
	return ""
}
func (im *importer) nativeType(t ir.Type) string {
	if n := im.lib.Types[t]; n != "" {
		if n == "externo" {
			return "_"
		}
		return n
	}
	switch t := t.(type) {
	case *ir.Optional:
		return "Option<" + im.nativeType(t.Elem) + ">"
	case *ir.Array:
		return "Vec<" + im.nativeType(t.Elem) + ">"
	case *ir.Tuple:
		var xs []string
		for _, v := range t.Elems {
			xs = append(xs, im.nativeType(v))
		}
		return "(" + strings.Join(xs, ", ") + ")"
	}
	if t == ir.String {
		return "String"
	}
	if t == ir.Void {
		return "()"
	}
	return t.String()
}

type boundaryShape struct {
	Kind     string
	Elem     *boundaryShape
	Optional bool
}

func (im *importer) shape(raw json.RawMessage) *boundaryShape {
	r := object(object(raw)["resolved_path"])
	if r == nil {
		return nil
	}
	kind := im.standardPath(r, "")
	if kind != "Option" && kind != "Result" && kind != "Vec" {
		return nil
	}
	args := ids(object(object(r["args"])["angle_bracketed"])["args"])
	if len(args) == 0 {
		return nil
	}
	elem := object(args[0])["type"]
	shape := &boundaryShape{Kind: kind, Elem: im.shape(elem)}
	shape.Optional = shape.Elem != nil && shape.Elem.Kind == "Option"
	return shape
}

func (im *importer) rawType(raw json.RawMessage, self ir.Type) string {
	x := object(raw)
	if p := str(x["primitive"]); p != "" {
		return p
	}
	if g := str(x["generic"]); g != "" {
		if g == "Self" && self != nil {
			return im.nativeType(self)
		}
		return "_"
	}
	if r := object(x["borrowed_ref"]); r != nil {
		prefix := "&"
		if string(r["is_mutable"]) == "true" {
			prefix = "&mut "
		}
		return prefix + im.rawType(r["type"], self)
	}
	if r := object(x["resolved_path"]); r != nil {
		path := im.path(id(r["id"]), str(r["path"]))
		switch im.standardPath(r, "") {
		case "String":
			path = "::std::string::String"
		case "Vec":
			path = "::std::vec::Vec"
		case "Option":
			path = "::std::option::Option"
		case "Result":
			path = "::std::result::Result"
		}
		var args []string
		for _, arg := range ids(object(object(r["args"])["angle_bracketed"])["args"]) {
			if t := object(arg)["type"]; t != nil {
				args = append(args, im.rawType(t, self))
			}
		}
		if len(args) > 0 {
			path += "<" + strings.Join(args, ", ") + ">"
		}
		return path
	}
	if r := x["slice"]; r != nil {
		return "[" + im.rawType(r, self) + "]"
	}
	return "_"
}

// These signatures cannot share the owned zerulean representation. Keep their native
// value intact so final checking can still prove lifetimes and concrete errors.
func (im *importer) containsResult(raw json.RawMessage) bool {
	x := object(raw)
	if r := object(x["resolved_path"]); r != nil {
		if im.standardPath(r, "") == "Result" {
			return true
		}
		for _, arg := range ids(object(object(r["args"])["angle_bracketed"])["args"]) {
			if im.containsResult(object(arg)["type"]) {
				return true
			}
		}
	}
	if r := object(x["borrowed_ref"]); r != nil {
		return im.containsResult(r["type"])
	}
	if r := x["slice"]; r != nil {
		return im.containsResult(r)
	}
	for _, item := range ids(x["tuple"]) {
		if im.containsResult(item) {
			return true
		}
	}
	return false
}
func containsBorrow(raw json.RawMessage) bool {
	x := object(raw)
	if x["borrowed_ref"] != nil {
		return true
	}
	if r := object(x["resolved_path"]); r != nil {
		for _, arg := range ids(object(object(r["args"])["angle_bracketed"])["args"]) {
			if containsBorrow(object(arg)["type"]) {
				return true
			}
		}
	}
	if r := x["slice"]; r != nil {
		return containsBorrow(r)
	}
	for _, item := range ids(x["tuple"]) {
		if containsBorrow(item) {
			return true
		}
	}
	return false
}
func (im *importer) nativeOpaque(raw json.RawMessage, self ir.Type, reason string) ir.Type {
	t := im.opaque(im.rawType(raw, self)).(*ir.Opaque)
	if reason != "" {
		t.Reason = reason
	}
	// Native inference also handles unnameable lifetimes and private module paths.
	im.lib.Types[t] = "_"
	return t
}

func (im *importer) constant(name string, raw json.RawMessage, owner ir.Type, path string) *ir.ExternalConstant {
	c := &ir.ExternalConstant{Name: name, Module: im.module, T: im.typ(raw, owner)}
	value := &ExternalCall{Shape: im.shape(raw)}
	if ref := object(object(raw)["borrowed_ref"]); ref != nil {
		value.Borrowed = true
		c.ReturnBorrow = &ir.BorrowResult{Static: true, Mutable: string(ref["is_mutable"]) == "true"}
	}
	if nestedBorrow(raw) || object(raw)["tuple"] != nil && im.containsResult(raw) {
		c.T = im.nativeOpaque(raw, owner, "desarmar una constante externa con representación nativa; conserva el valor opaco")
		value.Shape = nil
		value.Borrowed = false
		c.ReturnBorrow = nil
	}
	c.ValueOrError = value.Shape != nil && value.Shape.Kind == "Result" && !value.Shape.Optional
	im.lib.Names[c] = path
	im.lib.Values[c] = value
	return c
}

func nestedBorrow(raw json.RawMessage) bool {
	if r := object(object(raw)["borrowed_ref"]); r != nil {
		return containsBorrow(r["type"])
	}
	return containsBorrow(raw)
}
