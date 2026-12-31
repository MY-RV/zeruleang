// Package c translates the declarations selected from a clang JSON AST.
package c

import (
	"encoding/json"
	"fmt"
	"strconv"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/adapter"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

type spelling struct{ QualType string }

type node struct {
	ID, Kind, Name, TagUsed, StorageClass                string
	IsImplicit, IsBitfield, CompleteDefinition, Variadic bool
	Type, FixedUnderlyingType                            spelling
	OwnedTagDecl                                         struct{ ID string }
	Inner                                                []*node
}

type Library struct {
	funcs, aliases, tags map[string]*node
	macros               map[string]string
}

// Parse indexes declarations without translating them. System headers commonly
// contain many declarations that have no equivalent in zerulean.
func Parse(ast, macros []byte) (*Library, error) {
	var root node
	if err := json.Unmarshal(ast, &root); err != nil {
		return nil, fmt.Errorf("invalid clang AST: %w", err)
	}
	if root.Kind != "TranslationUnitDecl" {
		return nil, fmt.Errorf("missing TranslationUnitDecl in the clang AST")
	}
	l := &Library{map[string]*node{}, map[string]*node{}, map[string]*node{}, map[string]string{}}
	for line := range strings.Lines(string(macros)) {
		fields := strings.Fields(line)
		if len(fields) >= 2 && fields[0] == "#define" {
			name, _, _ := strings.Cut(fields[1], "(")
			l.macros[name] = strings.Join(fields[2:], " ")
		}
	}
	anonymous := map[string]*node{}
	for _, d := range root.Inner {
		if d.IsImplicit {
			continue
		}
		switch d.Kind {
		case "FunctionDecl":
			l.funcs[d.Name] = d
		case "TypedefDecl":
			l.aliases[d.Name] = d
			// typedef struct { ... } Point; clang connects the anonymous
			// declaration to its name through ElaboratedType.ownedTagDecl.
			if len(d.Inner) != 0 {
				if tag := anonymous[d.Inner[0].OwnedTagDecl.ID]; tag != nil {
					l.tags[d.Name] = tag
				}
			}
		case "RecordDecl", "EnumDecl":
			if d.Name == "" {
				if d.ID != "" {
					anonymous[d.ID] = d
				}
			} else if l.tags[d.Name] == nil || d.CompleteDefinition || len(d.Inner) != 0 {
				l.tags[d.Name] = d
			}
		}
	}
	return l, nil
}

type importer struct {
	*Library
	file    *syntax.File
	records map[string]bool
}

func (l *Library) Import(path, link string, names []syntax.ImportName) (*syntax.File, error) {
	f := &syntax.File{Path: path, Package: path}
	im := importer{l, f, map[string]bool{}}
	seen := map[string]bool{}
	for _, n := range names {
		name := n.Name
		if seen[name] {
			continue
		}
		seen[name] = true
		if _, ok := l.macros[name]; ok {
			return nil, fmt.Errorf("%s is a C macro; macros cannot be imported", name)
		}
		if d := l.funcs[name]; d != nil {
			fn, err := im.function(d, link)
			if err != nil {
				return nil, err
			}
			f.Funcs = append(f.Funcs, fn)
			continue
		}
		if l.tags[name] == nil && l.aliases[name] == nil {
			return nil, fmt.Errorf("%s does not exist in %s", name, path)
		}
		t, err := im.translate(name, true)
		if err != nil {
			return nil, fmt.Errorf("%s: %w", name, err)
		}
		if t.Name != name {
			f.Types = append(f.Types, &syntax.TypeDecl{Vis: "pub", Name: name, Type: t})
		}
	}
	return f, nil
}

func (im *importer) function(d *node, link string) (*syntax.FuncDecl, error) {
	if d.Variadic {
		return nil, fmt.Errorf("%s is a variadic C function", d.Name)
	}
	if d.StorageClass == "static" {
		return nil, fmt.Errorf("%s is a static C function and cannot be linked", d.Name)
	}
	bridge := &adapter.CFunction{Link: link, Symbol: d.Name, CharParams: map[int]bool{}}
	fn := &syntax.FuncDecl{Name: d.Name, Vis: "pub", Unsafe: true, UnsafeLevel: syntax.UnsafeUnstructured,
		Bridge: bridge}
	ret, tail, ok := strings.Cut(d.Type.QualType, "(")
	if !ok {
		return nil, fmt.Errorf("unknown C signature for %s", d.Name)
	}
	if strings.HasPrefix(tail, "*") {
		return nil, fmt.Errorf("%s returns a C function pointer", d.Name)
	}
	if strings.TrimSpace(ret) != "void" {
		t, err := im.translate(ret, false)
		if err != nil {
			return nil, fmt.Errorf("return type of %s: %w", d.Name, err)
		}
		fn.Ret = t
		bridge.CharRet = im.plainChar(ret)
	}
	for _, p := range d.Inner {
		if p.Kind != "ParmVarDecl" {
			continue
		}
		name := p.Name
		if name == "" {
			name = "arg" + strconv.Itoa(len(fn.Params)+1)
		}
		t, err := im.translate(p.Type.QualType, false)
		if err != nil {
			return nil, fmt.Errorf("parameter %s of %s: %w", name, d.Name, err)
		}
		if im.plainChar(p.Type.QualType) {
			bridge.CharParams[len(fn.Params)] = true
		}
		fn.Params = append(fn.Params, &syntax.Param{Name: name, Type: t})
	}
	return fn, nil
}
