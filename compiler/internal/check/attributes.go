package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func (c *checker) checkFileAttrs(file *syntax.File) map[*syntax.StructDecl]ir.StructAttrs {
	for _, a := range file.MisplacedAttrs {
		c.errf(a.Pos, "an attribute must precede a declaration")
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
			c.errf(a.Pos, "duplicate attribute #[%s]; write it once", a.Name)
			continue
		}
		seen[a.Name] = true
		switch a.Name {
		case "local":
			c.errf(a.Pos, "#[local] no longer exists; use #[sglthrd]")
			continue
		case "sglthrd":
			if a.Value != nil {
				c.errf(a.Pos, "#[sglthrd] takes no arguments")
				continue
			}
			checked.SingleThread = onStruct
		case "layout":
			if a.Value == nil || *a.Value != "c" {
				c.errf(a.Pos, `#[layout] takes "c"; write #[layout("c")]`)
				continue
			}
			checked.LayoutC = onStruct
		default:
			c.errf(a.Pos, "unknown attribute #[%s]", a.Name)
			continue
		}
		if !onStruct {
			c.errf(a.Pos, "attributes are only allowed on struct declarations")
		}
	}
	return checked
}
