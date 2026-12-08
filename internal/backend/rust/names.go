package rust

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"strings"
)

// Los helpers conservan sus nombres; las declaraciones zerulean que coinciden se renombran.
func (e *emitter) renameRuntimeSymbols(p *ir.Program) {
	if len(p.Modules) > 0 {
		e.root = p.Modules[0]
	}
	e.declNames = map[ir.Declaration]string{}
	reserve := func(d ir.Declaration) {
		if d.DeclModule() == e.root && (d.DeclName() == "zr_rt" || d.DeclName() == "zr_main") {
			e.declNames[d] = e.fresh("user")
		}
	}
	for _, s := range p.Structs {
		reserve(s)
	}
	for _, s := range p.Enums {
		reserve(s)
	}
	for _, u := range p.Unions {
		reserve(u)
	}
	for _, i := range p.Interfaces {
		reserve(i)
	}
	for _, f := range p.Funcs {
		if f.Owner == nil {
			reserve(f)
		}
	}
}
func (e *emitter) symbolName(d ir.Declaration) string {
	if name := e.declNames[d]; name != "" {
		return name
	}
	return ident(d.DeclName())
}
func (e *emitter) label(l string) string {
	if strings.HasPrefix(l, "__zr_") && !strings.HasPrefix(l, "__zr_blk_") {
		if e.blockNames == nil {
			e.blockNames = map[string]string{}
		}
		if e.blockNames[l] == "" {
			e.blockNames[l] = e.fresh("blk")
		}
		return "'" + e.blockNames[l]
	}
	if rustKeywords[l] || l == "_" {
		return "'__zr_label_" + l
	}
	return "'" + l
}
