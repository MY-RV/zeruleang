package rust

import (
	"encoding/json"
	"fmt"
	"github.com/my-rv/zeruleang/internal/syntax"
	"strings"
)

type rustType struct {
	Generic   string
	Primitive string
	Tuple     *[]json.RawMessage
	Borrow    *struct {
		Mutable  bool `json:"is_mutable"`
		Lifetime *string
		Type     json.RawMessage
	} `json:"borrowed_ref"`
	Resolved  *pathRef `json:"resolved_path"`
	ImplTrait []bound  `json:"impl_trait"`
}

func asType(raw json.RawMessage) rustType { var t rustType; _ = json.Unmarshal(raw, &t); return t }

type shapeKind uint8

const (
	sameType shapeKind = iota
	borrowedText
	optionalType
	resultType
)

type valueShape struct {
	typ         *syntax.TypeExpr
	bounds      []bound
	deferToRust bool
	generic     string
	kind        shapeKind
	elem        *valueShape
}

func (s *valueShape) needsInference() bool {
	return s.deferToRust || s.typ.RustPath != "" || s.elem != nil && s.elem.needsInference()
}
func (s *valueShape) containsBorrowedText() bool {
	return s.kind == borrowedText || s.elem != nil && s.elem.containsBorrowedText()
}

func (s *valueShape) toZr(value, errType string) string {
	switch s.kind {
	case borrowedText:
		return value + ".to_owned()"
	case optionalType, resultType:
		if elem := s.elem.toZr("v", errType); elem != "v" {
			value += ".map(|v| " + elem + ")"
		}
		if s.kind == resultType {
			value += ".map_err(|e| " + errType + " { msg: e.to_string() })"
		}
	}
	return value
}
func (s *valueShape) toRust(value string) string {
	switch s.kind {
	case optionalType:
		if s.elem.kind == borrowedText {
			return value + ".as_deref()"
		}
		if inner := s.elem.toRust("v"); inner != "v" {
			return value + ".map(|v| " + inner + ")"
		}
	case resultType:
		if inner := s.elem.toRust("v"); inner != "v" {
			value += ".map(|v| " + inner + ")"
		}
		return value + ".map_err(|e| ::std::convert::From::from(e.to_string()))"
	}
	return value
}

func sigShape(name string) *valueShape { return &valueShape{typ: simple(name)} }
func (s *signature) shape(raw json.RawMessage, input bool, depth int) (*valueShape, error) {
	if depth > 24 {
		return nil, fmt.Errorf("tipo Rust recursivo no soportado")
	}
	if !input && string(raw) == "null" {
		return sigShape("void"), nil
	}
	t := asType(raw)
	switch t.Primitive {
	case "bool", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize", "f32", "f64":
		return sigShape(t.Primitive), nil
	}
	if t.Tuple != nil && len(*t.Tuple) == 0 {
		return sigShape("void"), nil
	}
	if t.Borrow != nil {
		target := asType(t.Borrow.Type)
		if !t.Borrow.Mutable && target.Primitive == "str" {
			if input && t.Borrow.Lifetime != nil && *t.Borrow.Lifetime == "'static" {
				return nil, fmt.Errorf("el parámetro necesita un préstamo estático")
			}
			return &valueShape{typ: simple("text"), kind: borrowedText}, nil
		}
		if input && (target.Generic != "" || target.Resolved != nil) {
			elem, err := s.shape(t.Borrow.Type, true, depth+1)
			if err != nil {
				return nil, err
			}
			if elem.generic != "" || elem.typ.RustPath != "" {
				elem.typ.Mark = ""
				if t.Borrow.Mutable {
					elem.typ.Mark = "&"
				}
				return elem, nil
			}
		}
		return nil, fmt.Errorf("este préstamo Rust no puede cruzar el puente")
	}
	if t.Generic != "" {
		if t.Generic == "Self" && s.owner != nil {
			return opaque(s.owner.canonical, input), nil
		}
		if input {
			return &valueShape{typ: &syntax.TypeExpr{Name: "void", Mark: "*"}, generic: t.Generic}, nil
		}
		ret := opaque(s.path+"::"+t.Generic, false)
		ret.generic = t.Generic
		return ret, nil
	}
	if input && t.ImplTrait != nil {
		return &valueShape{typ: &syntax.TypeExpr{Name: "void", Mark: "*"}, generic: "#impl", bounds: t.ImplTrait}, nil
	}
	if !input && t.ImplTrait != nil {
		return opaque(s.path+"::<impl>", false), nil
	}
	if t.Resolved != nil {
		p := t.Resolved
		path := s.lib.doc.path(p.ID)
		args := typeArgs(p)
		switch path {
		case "alloc::string::String":
			v := sigShape("text")
			if input {
				v.typ.Mark = "*"
			}
			return v, nil
		case "core::option::Option", "core::result::Result", "std::io::error::Result", "core::io::error::Result":
			arity := 1
			if path == "core::result::Result" {
				arity = 2
			}
			if len(args) != arity {
				return nil, fmt.Errorf("argumentos no soportados en %s", path)
			}
			elem, err := s.shape(args[0], input, depth+1)
			if err != nil {
				return nil, err
			}
			if input && elem.generic != "" {
				return nil, fmt.Errorf("parámetro genérico anidado no soportado")
			}
			v := &valueShape{elem: elem}
			if path == "core::option::Option" {
				if elem.typ.Optional {
					return nil, fmt.Errorf("Option<Option<T>> no tiene representación en zerulean")
				}
				typ := *elem.typ
				typ.Optional = true
				v.typ = &typ
				v.kind = optionalType
			} else {
				v.typ = &syntax.TypeExpr{Name: "Result", Args: []*syntax.TypeExpr{elem.typ}}
				v.kind = resultType
				if !input && arity == 2 {
					t := asType(args[1])
					if t.Primitive == "" {
						errorPath := ""
						if t.Resolved != nil {
							errorPath = s.lib.doc.path(t.Resolved.ID)
						}
						switch errorPath {
						case "alloc::string::String", "std::io::error::Error", "core::io::error::Error":
						default:
							v.deferToRust = true
						}
					}
				}
				if input && elem.containsBorrowedText() {
					return nil, fmt.Errorf("préstamo de texto dentro de un Result de entrada no soportado")
				}
			}
			if input {
				v.typ.Mark = "*"
			}
			return v, nil
		}
		it := s.lib.doc.Index[id(p.ID)]
		if it != nil && it.Inner.TypeAlias != nil {
			a := it.Inner.TypeAlias
			return s.shape(substitute(a.Type, bindParams(a.Generics, args)), input, depth+1)
		}
		if path != "" && nominalKind(s.lib.doc.Paths[id(p.ID)].Kind) {
			if containsBorrow(raw) {
				return nil, fmt.Errorf("el tipo opaco contiene un préstamo")
			}
			return opaque(path, input), nil
		}
	}
	return nil, fmt.Errorf("tipo Rust no soportado por el adaptador")
}
func nominalKind(kind string) bool { return kind == "struct" || kind == "enum" || kind == "union" }
func opaque(path string, input bool) *valueShape {
	typ := &syntax.TypeExpr{RustPath: path}
	if input {
		typ.Mark = "*"
	}
	return &valueShape{typ: typ}
}
func typeArgs(p *pathRef) []json.RawMessage {
	var args []json.RawMessage
	if p != nil && p.Args != nil {
		for _, arg := range p.Args.Angle.Args {
			if arg.Type != nil {
				args = append(args, arg.Type)
			}
		}
	}
	return args
}
func containsBorrow(raw json.RawMessage) bool {
	t := asType(raw)
	if t.Borrow != nil {
		return true
	}
	if t.Resolved != nil && t.Resolved.Args != nil {
		for _, a := range t.Resolved.Args.Angle.Args {
			if a.Lifetime != "" && a.Lifetime != "'static" || a.Type != nil && containsBorrow(a.Type) {
				return true
			}
		}
	}
	return false
}
func bindParams(g generics, args []json.RawMessage) map[string]json.RawMessage {
	out := map[string]json.RawMessage{}
	i := 0
	for _, p := range g.Params {
		if p.Kind.Type != nil {
			if i < len(args) {
				out[p.Name] = args[i]
			} else if len(p.Kind.Type.Default) > 0 && string(p.Kind.Type.Default) != "null" {
				out[p.Name] = p.Kind.Type.Default
			}
			i++
		}
	}
	return out
}

// Rustdoc represents generic substitutions as type trees. Replace only generic
// type nodes, preserving associated bindings and argument ordering.
func substitute(raw json.RawMessage, env map[string]json.RawMessage) json.RawMessage {
	if len(env) == 0 || !strings.Contains(string(raw), `"generic"`) {
		return raw
	}
	var tree any
	if json.Unmarshal(raw, &tree) != nil {
		return raw
	}
	var replace func(any) any
	replace = func(n any) any {
		switch v := n.(type) {
		case map[string]any:
			if key, ok := v["generic"].(string); ok && len(v) == 1 && env[key] != nil {
				var arg any
				if json.Unmarshal(env[key], &arg) == nil {
					return arg
				}
			}
			for k, ch := range v {
				v[k] = replace(ch)
			}
		case []any:
			for i, ch := range v {
				v[i] = replace(ch)
			}
		}
		return n
	}
	data, _ := json.Marshal(replace(tree))
	return data
}
