package check

import "github.com/my-rv/zeruleang/internal/syntax"

func (c *checker) checkFileAttrs(file *syntax.File) {
	for _, a := range file.MisplacedAttrs {
		c.errf(a.Pos, "un atributo debe ir delante de una declaración")
	}
	for _, d := range file.Structs {
		c.checkAttrs(d.Attrs, true)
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
	for _, d := range file.Imports {
		c.checkAttrs(d.Attrs, false)
	}
}

func (c *checker) checkAttrs(attrs []syntax.Attr, onStruct bool) {
	seen := map[string]bool{}
	for _, a := range attrs {
		if seen[a.Name] {
			c.errf(a.Pos, "atributo #[%s] repetido; escríbelo una sola vez", a.Name)
			continue
		}
		seen[a.Name] = true
		switch a.Name {
		case "local":
			if a.Value != nil {
				c.errf(a.Pos, "#[local] no recibe argumentos")
				continue
			}
		case "layout":
			if a.Value == nil || *a.Value != "c" {
				c.errf(a.Pos, `#[layout] pide "c"; escribe #[layout("c")]`)
				continue
			}
		default:
			c.errf(a.Pos, "atributo desconocido #[%s]", a.Name)
			continue
		}
		if !onStruct {
			c.errf(a.Pos, "solo se permiten atributos delante de un struct")
		}
	}
}
