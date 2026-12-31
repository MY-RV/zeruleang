package lsp

import (
	"slices"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/check"
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func (x *index) declType(fi *fileIndex, pos syntax.Pos, name string) *symbol {
	if fi.types == nil {
		return nil
	}
	return x.checkedType(fi.types.Declarations[check.DeclarationSite{Pos: pos, Name: name}])
}

func (x *index) exprType(fi *fileIndex, expr syntax.Expr) *symbol {
	if fi.types == nil {
		return nil
	}
	return x.checkedType(fi.types.Expressions[expr])
}

func (x *index) annotatedType(fi *fileIndex, pos syntax.Pos, name string, t *syntax.TypeExpr, e *environment) *symbol {
	checked := x.declType(fi, pos, name)
	if checked == nil {
		return x.typeSymbol(fi, t, e)
	}
	if (checked.group || len(checked.elems) > 0) && t != nil {
		return withTypeSource(checked, x.typeSymbol(fi, t, e))
	}
	return checked
}

func (x *index) returnType(fi *fileIndex, d *syntax.FuncDecl) *symbol {
	if checked := x.declType(fi, d.Pos, d.Name); checked != nil && checked.ret != nil {
		if checked.ret.group || len(checked.ret.elems) > 0 {
			return withTypeSource(checked.ret, x.typeSymbol(fi, d.Ret, fi.global))
		}
		return checked.ret
	}
	return x.typeSymbol(fi, d.Ret, fi.global)
}

// Los tipos resueltos conservan los símbolos de origen para navegar.
func (x *index) checkedType(t *check.EditorType) *symbol {
	if t == nil || t.Kind == ir.KInvalid {
		return nil
	}
	if s := x.checked[t]; s != nil {
		return s
	}
	s := &symbol{name: t.Text}
	x.checked[t] = s
	switch t.Kind {
	case ir.KArray:
		elem := x.checkedType(t.Elem)
		if t.ArrayLen == "" && elem != nil {
			s = x.arrayType(elem)
		} else {
			s.name, s.elem, s.arrayLen = "array", elem, t.ArrayLen
		}
	case ir.KTuple:
		for _, e := range t.Elems {
			s.elems = append(s.elems, x.checkedType(e))
		}
	case ir.KGroup:
		s.group = true
		s.name = "{ " + strings.TrimSuffix(strings.TrimPrefix(t.Text, "{"), "}") + " }"
	case ir.KOptional, ir.KExclusive:
		s.owner = x.checkedType(t.Elem)
	case ir.KFunction:
		s.ret = x.checkedType(t.Elem)
	case ir.KAsync:
		s.owner = x.primitives["Async"]
		if t.Elem != nil && t.Elem.Kind == ir.KVoid {
			s = s.owner.fields["sleep"].ret
		}
	case ir.KStruct, ir.KInterface, ir.KEnum:
		if t.Path == "" && (t.Name == "HashMap" || t.Name == "HashSet") && len(t.Elems) > 0 {
			var args []string
			for _, arg := range t.Elems {
				if arg == nil {
					return s
				}
				args = append(args, arg.Text)
			}
			s = x.collectionSymbol(x.exports[t.Name], args)
		} else if t.Path == "" && t.Elem != nil && (t.Name == "keys" || t.Name == "values" || t.Name == "filter") {
			s = collectionTraversal(t.Elem.Text)
			s.item = x.checkedType(t.Elem)
			if t.Name == "filter" {
				s.fields["len"] = &symbol{name: "len", signature: "len(): usize", ret: x.primitives["usize"]}
			}
		} else if t.Path == "" && t.Name == "Atomic" && t.Elem != nil {
			s = x.atomicSymbol(t.Elem.Text, x.checkedType(t.Elem))
		} else if owner := x.checkedOwner(t); owner != nil {
			if owner.name == t.Text {
				s = owner
			} else {
				s.owner = owner
			}
		}
	default:
		if primitive := x.primitives[t.Text]; primitive != nil {
			s = primitive
		} else if builtin := x.exports[t.Text]; builtin != nil {
			s = builtin
		}
	}
	x.checked[t] = s
	return s
}

func (x *index) checkedOwner(t *check.EditorType) *symbol {
	if fi := x.files[t.Path]; fi != nil {
		if owner := fi.global.get(t.Name); owner != nil {
			return owner
		}
		// Los substructs anónimos se nombran por la ruta de sus campos.
		parent, rest, nested := strings.Cut(t.Name, ".")
		if !nested {
			return nil
		}
		owner := fi.global.get(parent)
		for name := range strings.SplitSeq(rest, ".") {
			if owner == nil {
				break
			}
			owner = valueType(owner.fields[name])
		}
		return owner
	}
	if t.Path == "" {
		if builtin := x.exports[t.Name]; builtin != nil {
			return builtin
		}
		return x.primitives[t.Name]
	}
	return nil
}

func withExprType(s, typ *symbol) *symbol {
	if typ == nil {
		return s
	}
	if s == nil {
		return typ
	}
	if valueType(s) == typ {
		return s
	}
	typed := *s
	typed.typ = withTypeSource(typ, valueType(s))
	return &typed
}

// Conserva la ortografía y las ubicaciones que aporta la sintaxis.
func withTypeSource(typ, src *symbol) *symbol {
	if typ == nil || src == nil || typ == src {
		return typ
	}
	if src.alias == typ {
		return src
	}
	src = canonical(src)
	if typ.group && src.group && len(typ.fields) == 0 && len(src.fields) > 0 {
		bound := *typ
		bound.fields = src.fields
		return &bound
	}
	if len(typ.elems) == len(src.elems) {
		var elems []*symbol
		for i, elem := range typ.elems {
			if fromSource := withTypeSource(elem, src.elems[i]); fromSource != elem {
				if elems == nil {
					elems = slices.Clone(typ.elems)
				}
				elems[i] = fromSource
			}
		}
		if elems != nil {
			bound := *typ
			bound.elems = elems
			return &bound
		}
	}
	return typ
}
