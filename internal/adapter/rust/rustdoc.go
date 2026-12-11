// Package rust builds small, typed bridges from the public API in rustdoc JSON.
package rust

import (
	"encoding/json"
	"fmt"
	"regexp"
	"strings"

	"github.com/my-rv/zeruleang/internal/syntax"
)

const FormatVersion = 61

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
	Inner      struct {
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
			v = d.Index[id(u.ID)]
			if u.Glob {
				globs = append(globs, v)
				continue
			}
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
	f := &syntax.File{Path: "rust:" + l.module, Package: "rust:" + strings.Split(l.module, "/")[0]}
	seen := map[string]bool{}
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
		if typ := it.nominal(); typ != nil {
			l.addNominal(f, it, n.Name, path, true)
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
		if st := l.nominalTypes[typ.RustPath]; st != nil {
			l.addNominal(f, st, "#rust_"+id(st.ID), typ.RustPath, false)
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
