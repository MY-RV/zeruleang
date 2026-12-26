// Package rust builds small, typed bridges from the public API in rustdoc JSON.
package rust

import (
	"encoding/json"
	"fmt"
	"regexp"
	"strings"

	"github.com/my-rv/zeruleang/internal/syntax"
)

const (
	FormatVersion   = 61
	FormatToolchain = "1.100.1"
)

// rustdoc groups modules, functions and re-exports in its index. Resolve IDs
// there instead of guessing that an item's private definition path is callable.
type document struct {
	Format int `json:"format_version"`
	Root   json.RawMessage
	Index  map[string]*item
	Paths  map[string]struct {
		Path []string
		Kind string
	}
}
type item struct {
	ID         json.RawMessage
	Name       string
	Visibility json.RawMessage
	Inner      itemKind
}
type itemKind struct {
	Module *struct{ Items []json.RawMessage }
	Use    *struct {
		Name string
		ID   json.RawMessage
		Glob bool `json:"is_glob"`
	}
	Function  *function
	Struct    *nominal
	Enum      *nominal
	Union     *nominal
	Impl      *implementation
	Trait     *traitDecl
	AssocType *assocType `json:"assoc_type"`
	TypeAlias *typeAlias `json:"type_alias"`
}

// Unit variants (such as extern_type) have no declarations to import.
func (k *itemKind) UnmarshalJSON(data []byte) error {
	if len(data) != 0 && data[0] == '"' {
		return nil
	}
	type fields itemKind
	return json.Unmarshal(data, (*fields)(k))
}

type function struct {
	Sig struct {
		Inputs   [][]json.RawMessage
		Output   json.RawMessage
		Variadic bool `json:"is_c_variadic"`
	}
	Header struct {
		Async  bool `json:"is_async"`
		Unsafe bool `json:"is_unsafe"`
	}
	Generics generics
}
type nominal struct {
	Impls    []json.RawMessage
	Generics generics
}
type implementation struct {
	Trait    *pathRef
	For      json.RawMessage
	Blanket  *rustType `json:"blanket_impl"`
	Items    []json.RawMessage
	Generics generics
	Negative bool `json:"is_negative"`
}
type traitDecl struct {
	Items           []json.RawMessage
	Implementations []json.RawMessage
	Bounds          []bound
}
type assocType struct {
	Type   json.RawMessage
	Bounds []bound
}
type typeAlias struct {
	Type     json.RawMessage
	Generics generics
}

func (i *item) nominal() *nominal {
	if i == nil {
		return nil
	}
	for _, n := range []*nominal{i.Inner.Struct, i.Inner.Enum, i.Inner.Union} {
		if n != nil {
			return n
		}
	}
	return nil
}

type generics struct {
	Params []struct {
		Name string
		Kind struct {
			Type *struct {
				Bounds  []bound
				Default json.RawMessage
			}
		}
	}
	Where []struct {
		Predicate *struct {
			Type   rustType
			Bounds []bound
		} `json:"bound_predicate"`
	} `json:"where_predicates"`
}
type bound struct {
	Trait *struct {
		Trait    pathRef
		Modifier string
	} `json:"trait_bound"`
}
type pathRef struct {
	ID   json.RawMessage
	Args *struct {
		Angle struct {
			Args []struct {
				Type     json.RawMessage
				Lifetime string
			}
			Constraints []struct {
				Name    string
				Binding struct {
					Equality struct{ Type json.RawMessage }
				}
			}
		} `json:"angle_bracketed"`
		Parens *struct{ Output json.RawMessage } `json:"parenthesized"`
	}
}

func (g generics) bounds(name string) []bound {
	var out []bound
	for _, p := range g.Params {
		if p.Name == name && p.Kind.Type != nil {
			out = append(out, p.Kind.Type.Bounds...)
		}
	}
	for _, p := range g.Where {
		if p.Predicate != nil && p.Predicate.Type.Generic == name {
			out = append(out, p.Predicate.Bounds...)
		}
	}
	return out
}
func (d *document) path(key json.RawMessage) string { return strings.Join(d.Paths[id(key)].Path, "::") }

type Library struct {
	doc          *document
	module       string
	root         *item
	nominalTypes map[string]*item
}

var rustName = regexp.MustCompile(`^[a-zA-Z_][a-zA-Z_0-9]*$`)

func id(raw json.RawMessage) string { return strings.Trim(string(raw), `"`) }

func ParseRustdoc(data []byte, module string) (*Library, error) {
	var d document
	if err := json.Unmarshal(data, &d); err != nil {
		return nil, fmt.Errorf("rustdoc JSON inválido: %w", err)
	}
	if d.Format != FormatVersion {
		return nil, fmt.Errorf("formato rustdoc %d no soportado: se necesita %d", d.Format, FormatVersion)
	}
	parts := strings.Split(module, "/")
	for _, part := range parts {
		if !validName(part) {
			return nil, fmt.Errorf("ruta de módulo Rust inválida %q", module)
		}
	}
	for key, it := range d.Index {
		if it != nil && len(it.ID) == 0 {
			it.ID = json.RawMessage(key)
		}
	}
	root := d.Index[id(d.Root)]
	if root == nil || root.Inner.Module == nil || root.Name != parts[0] {
		return nil, fmt.Errorf("la API de rustdoc no corresponde a %s", parts[0])
	}
	for _, part := range parts[1:] {
		root = d.export(root, part, true, map[*item]bool{})
		if root == nil {
			return nil, fmt.Errorf("submódulo Rust no encontrado: %s", module)
		}
	}
	nominalTypes := map[string]*item{}
	for key, it := range d.Index {
		if it.nominal() != nil {
			if path := strings.Join(d.Paths[key].Path, "::"); path != "" {
				nominalTypes[path] = it
			}
		}
	}
	return &Library{doc: &d, module: module, root: root, nominalTypes: nominalTypes}, nil
}

func validName(s string) bool {
	return rustName.MatchString(s) && s != "_" && s != "crate" && s != "Self" && s != "self" && s != "super"
}

func (d *document) export(module *item, name string, wantModule bool, seen map[*item]bool) *item {
	if module == nil || module.Inner.Module == nil || seen[module] {
		return nil
	}
	seen[module] = true
	var globs []*item
	for _, key := range module.Inner.Module.Items {
		v := d.Index[id(key)]
		if v == nil || string(v.Visibility) != `"public"` {
			continue
		}
		n := v.Name
		if u := v.Inner.Use; u != nil {
			target := d.Index[id(u.ID)]
			if u.Glob {
				globs = append(globs, target)
				continue
			}
			// An external re-export contains only the target's path and kind.
			// Keep the use so Import can fetch the defining crate's index.
			if target == nil && !wantModule && u.Name == name && nominalKind(d.Paths[id(u.ID)].Kind) {
				return v
			}
			v = target
			n = u.Name
		}
		if n == name && v != nil && (wantModule && v.Inner.Module != nil || !wantModule && (v.Inner.Function != nil || v.nominal() != nil)) {
			return v
		}
	}
	// An explicit declaration or re-export shadows names brought in by a glob.
	var found *item
	for _, glob := range globs {
		if target := d.export(glob, name, wantModule, seen); target != nil {
			if found != nil && found != target {
				return nil
			}
			found = target
		}
	}
	return found
}

// Import makes an ordinary zerulean module with only the requested declarations.
// Unsupported exports elsewhere in a crate do not prevent its use.
func (l *Library) Import(names []syntax.ImportName) (*syntax.File, error) {
	return l.ImportWithExternal(names, nil)
}

// ImportWithExternal follows an explicit re-export to its defining crate when
// the local document contains only its canonical path. Item IDs and method
// signatures must be looked up in the same document.
func (l *Library) ImportWithExternal(names []syntax.ImportName, load func(crate string) (*Library, error)) (*syntax.File, error) {
	f := &syntax.File{Path: "rust:" + l.module, Package: "rust:" + strings.Split(l.module, "/")[0]}
	seen := map[string]bool{}
	owners := map[string]*Library{strings.Split(l.module, "/")[0]: l}
	for _, n := range names {
		if seen[n.Name] {
			continue
		}
		seen[n.Name] = true
		it := l.doc.export(l.root, n.Name, false, map[*item]bool{})
		if it == nil || !validName(n.Name) {
			return nil, fmt.Errorf("%s no expone una función o tipo público llamado %s", l.module, n.Name)
		}
		path := strings.ReplaceAll(l.module, "/", "::") + "::" + n.Name
		ownerLib := l
		if u := it.Inner.Use; u != nil {
			canonical := l.doc.path(u.ID)
			crate, _, _ := strings.Cut(canonical, "::")
			ownerLib = owners[crate]
			if ownerLib == nil {
				if load == nil {
					return nil, fmt.Errorf("%s reexporta %s: falta la API de %s", path, canonical, crate)
				}
				var err error
				ownerLib, err = load(crate)
				if err != nil {
					return nil, fmt.Errorf("%s reexporta %s: %w", path, canonical, err)
				}
				owners[crate] = ownerLib
			}
			it = ownerLib.nominalTypes[canonical]
			if it == nil {
				return nil, fmt.Errorf("la API de %s no contiene el tipo reexportado %s", crate, canonical)
			}
		}
		if typ := it.nominal(); typ != nil {
			ownerLib.addNominal(f, it, n.Name, path, true)
			continue
		}
		fn, err := l.bind(n.Name, path, it.Inner.Function, nil, nil)
		if err != nil {
			return nil, fmt.Errorf("%s: %w", path, err)
		}
		f.Funcs = append(f.Funcs, fn)
	}
	// A factory can expose a handle without re-exporting its type by name.
	// Follow return types, not every unrelated nominal in the crate.
	visited := map[string]bool{}
	for _, st := range f.Structs {
		visited[st.RustPath] = true
	}
	for i := 0; i < len(f.Funcs); i++ {
		typ := f.Funcs[i].Ret
		for typ != nil && typ.Name == "Result" && len(typ.Args) == 1 {
			typ = typ.Args[0]
		}
		if typ == nil || typ.RustPath == "" || visited[typ.RustPath] {
			continue
		}
		visited[typ.RustPath] = true
		crate, _, _ := strings.Cut(typ.RustPath, "::")
		if ownerLib := owners[crate]; ownerLib != nil {
			if st := ownerLib.nominalTypes[typ.RustPath]; st != nil {
				ownerLib.addNominal(f, st, "#rust_"+crate+"_"+id(st.ID), typ.RustPath, false)
			}
		}
	}
	return f, nil
}

type owner struct {
	name, canonical, public string
}

func (l *Library) addNominal(f *syntax.File, it *item, name, path string, explicit bool) {
	canonical := l.doc.path(it.ID)
	if canonical == "" {
		canonical = path
	}
	o := &owner{name, canonical, path}
	st := &syntax.StructDecl{Name: name, Vis: "pub", RustPath: canonical}
	if explicit {
		st.RustPublic = path
	}
	f.Structs = append(f.Structs, st)
	// Only inherent, safe, public functions belong to the nominal method table.
	// Overloads on disjoint impl specializations cannot share a single zerulean signature.
	byName := map[string]*syntax.FuncDecl{}
	var order []string
	for _, iid := range it.nominal().Impls {
		item := l.doc.Index[id(iid)]
		if item == nil || item.Inner.Impl == nil {
			continue
		}
		impl := item.Inner.Impl
		if impl.Trait != nil || impl.Negative {
			continue
		}
		for _, key := range impl.Items {
			m := l.doc.Index[id(key)]
			if m == nil || m.Inner.Function == nil || string(m.Visibility) != `"public"` || !validName(m.Name) {
				continue
			}
			if _, exists := byName[m.Name]; exists {
				byName[m.Name] = nil
				continue
			}
			fn, err := l.bind(m.Name, path+"::"+m.Name, m.Inner.Function, o, &impl.Generics)
			if err != nil || !explicit && fn.Associated {
				continue
			}
			order = append(order, m.Name)
			byName[m.Name] = fn
		}
	}
	for _, n := range order {
		if fn := byName[n]; fn != nil {
			f.Funcs = append(f.Funcs, fn)
		}
	}
}
