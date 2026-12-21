package c

import (
	"fmt"
	"strconv"
	"strings"

	"github.com/my-rv/zeruleang/internal/syntax"
)

// Sizes come from the same preprocessor as the header, never from the Go host.
func (l *Library) scalar(name string) (string, error) {
	switch name {
	case "bool", "_Bool":
		return "bool", nil
	case "size_t":
		return "usize", nil
	case "ptrdiff_t", "ssize_t":
		return "isize", nil
	case "char", "unsigned char":
		return "u8", nil
	case "signed char":
		return "i8", nil
	case "__int128":
		return "i128", nil
	case "unsigned __int128":
		return "u128", nil
	}
	kind := "i"
	if strings.HasPrefix(name, "unsigned ") {
		kind = "u"
		name = strings.TrimPrefix(name, "unsigned ")
	}
	var size string
	switch name {
	case "short", "short int":
		size = "SHORT"
	case "int":
		size = "INT"
	case "long", "long int":
		size = "LONG"
	case "long long", "long long int":
		size = "LONG_LONG"
	case "float", "double":
		kind, size = "f", strings.ToUpper(name)
	default:
		return "", fmt.Errorf("el tipo de C %s no se puede traducir", name)
	}
	bytes, _ := strconv.Atoi(l.macros["__SIZEOF_"+size+"__"])
	if bytes != 2 && bytes != 4 && bytes != 8 || kind == "f" && bytes == 2 {
		return "", fmt.Errorf("clang no indicó un tamaño compatible para %s", name)
	}
	return kind + strconv.Itoa(bytes*8), nil
}

func unqualified(s string) string {
	var words []string
	for _, word := range strings.Fields(strings.ReplaceAll(s, "*", " * ")) {
		switch word {
		case "const", "volatile", "restrict", "__restrict", "__restrict__", "_Nullable", "_Nonnull", "_Null_unspecified":
		default:
			words = append(words, word)
		}
	}
	return strings.Join(words, " ")
}

func (im *importer) plainChar(raw string) bool {
	name := unqualified(raw)
	for im.aliases[name] != nil {
		next := unqualified(im.aliases[name].Type.QualType)
		if next == name {
			break
		}
		name = next
	}
	return name == "char"
}

func (im *importer) translate(raw string, allowOpaque bool) (*syntax.TypeExpr, error) {
	name := unqualified(raw)
	if strings.Contains(name, "[") {
		return nil, fmt.Errorf("no se admiten arreglos de C por valor")
	}
	if strings.Contains(name, "(") {
		return nil, fmt.Errorf("no se admiten punteros a función de C")
	}
	if base, ok := strings.CutSuffix(name, " *"); ok {
		if base == "void" {
			base = "unsigned char"
		}
		t, err := im.translate(base, true)
		if err != nil {
			return nil, err
		}
		return &syntax.TypeExpr{Pointer: t, Optional: !strings.HasSuffix(strings.TrimSpace(raw), "_Nonnull")}, nil
	}
	if name != "size_t" && name != "ptrdiff_t" && name != "ssize_t" {
		if alias := im.aliases[name]; alias != nil {
			return im.translate(alias.Type.QualType, allowOpaque)
		}
	}
	tagName := name
	if tag, rest, ok := strings.Cut(name, " "); ok && (tag == "struct" || tag == "union" || tag == "enum") {
		tagName = rest
	}
	if d := im.tags[tagName]; d != nil {
		if d.Kind == "EnumDecl" {
			if typ := d.FixedUnderlyingType.QualType; typ != "" {
				return im.translate(typ, false)
			}
			// Ordinary enum constants are int. Larger values get a wider
			// integer type in clang's EnumConstantDecl.
			typ := "int"
			for _, c := range d.Inner {
				if c.Kind == "EnumConstantDecl" && c.Type.QualType != "" && c.Type.QualType != "int" {
					typ = c.Type.QualType
				}
			}
			return im.translate(typ, false)
		}
		if d.TagUsed == "union" {
			return nil, fmt.Errorf("no se admiten uniones de C (%s)", tagName)
		}
		if !d.CompleteDefinition && !allowOpaque {
			return nil, fmt.Errorf("%s es un struct opaco de C; úsalo detrás de @", tagName)
		}
		if err := im.record(tagName, d); err != nil {
			return nil, err
		}
		return &syntax.TypeExpr{Name: tagName}, nil
	}
	typ, err := im.scalar(name)
	if err != nil {
		return nil, err
	}
	return &syntax.TypeExpr{Name: typ}, nil
}

func (im *importer) record(name string, d *node) error {
	if im.records[name] {
		return nil
	}
	im.records[name] = true // pointers may refer to this record recursively
	layout := "c"
	st := &syntax.StructDecl{Name: name, Vis: "pub", COpaque: !d.CompleteDefinition, Attrs: []syntax.Attr{{Name: "layout", Value: &layout}}}
	im.file.Structs = append(im.file.Structs, st)
	for _, f := range d.Inner {
		switch f.Kind {
		case "PackedAttr", "MaxFieldAlignmentAttr", "AlignedAttr":
			return fmt.Errorf("%s tiene una alineación de C que no se puede traducir", name)
		case "FieldDecl":
			if f.IsBitfield {
				return fmt.Errorf("%s.%s es un campo de bits de C (bitfield)", name, f.Name)
			}
			if f.Name == "" {
				return fmt.Errorf("%s tiene un campo anónimo de C", name)
			}
			t, err := im.translate(f.Type.QualType, false)
			if err != nil {
				return fmt.Errorf("%s.%s: %w", name, f.Name, err)
			}
			st.Fields = append(st.Fields, &syntax.FieldDecl{Vis: "pub", Name: f.Name, Type: t})
		}
	}
	return nil
}
