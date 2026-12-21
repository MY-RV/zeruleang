package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) checkFileAttrs(file *syntax.File) map[*syntax.StructDecl]ir.StructAttrs {
	for _, a := range file.MisplacedAttrs {
		c.errf(a.Pos, "un atributo debe ir delante de una declaración")
	}
	structAttrs := map[*syntax.StructDecl]ir.StructAttrs{}
	for _, d := range file.Structs {
		if len(d.Attrs) > 0 {
			structAttrs[d] = c.checkAttrs(d.Attrs, true)
		}
	}
	for _, d := range file.Funcs {
		c.checkAttrs(d.Attrs, false)
	}
	for _, d := range file.Types {
		c.checkAttrs(d.Attrs, false)
	}
	for _, d := range file.Enums {
		c.checkAttrs(d.Attrs, false)
	}
	for _, d := range file.Interfaces {
		c.checkAttrs(d.Attrs, false)
	}
	for _, d := range file.Constants {
		c.checkAttrs(d.Attrs, false)
	}
	for _, d := range file.Globals {
		c.checkAttrs(d.Attrs, false)
	}
	for _, d := range file.Imports {
		c.checkAttrs(d.Attrs, false)
	}
	return structAttrs
}

func (c *checker) checkAttrs(attrs []syntax.Attr, onStruct bool) ir.StructAttrs {
	var checked ir.StructAttrs
	seen := map[string]bool{}
	for _, a := range attrs {
		if seen[a.Name] {
			c.errf(a.Pos, "atributo #[%s] repetido; escríbelo una sola vez", a.Name)
			continue
		}
		seen[a.Name] = true
		switch a.Name {
		case "local":
			c.errf(a.Pos, "#[local] ya no existe; usa #[sglthrd]")
			continue
		case "sglthrd":
			if a.Value != nil {
				c.errf(a.Pos, "#[sglthrd] no recibe argumentos")
				continue
			}
			checked.SingleThread = onStruct
		case "layout":
			if a.Value == nil || *a.Value != "c" {
				c.errf(a.Pos, `#[layout] pide "c"; escribe #[layout("c")]`)
				continue
			}
			checked.LayoutC = onStruct
		default:
			c.errf(a.Pos, "atributo desconocido #[%s]", a.Name)
			continue
		}
		if !onStruct {
			c.errf(a.Pos, "solo se permiten atributos delante de un struct")
		}
	}
	return checked
}
