package rust

import (
	"fmt"
	"maps"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

type nameAllocator struct {
	names       map[string]bool
	freshSerial int
}

// Los nombres locales continúan la secuencia del plan sin modificar sus reservas.
func (e nameAllocator) clone() nameAllocator {
	e.names = maps.Clone(e.names)
	return e
}

func (e *nameAllocator) fresh(prefix ...string) string {
	kind := "tmp"
	if len(prefix) > 0 {
		kind = prefix[0]
	}
	for {
		name := fmt.Sprintf("__zr_%s_%d", kind, e.freshSerial)
		e.freshSerial++
		if !e.names[name] {
			e.names[name] = true
			return name
		}
	}
}

func (e *nameAllocator) generatedName(base string) string {
	n := base
	for i := 2; e.names[n]; i++ {
		n = base + fmt.Sprint(i)
	}
	e.names[n] = true
	return n
}

// Los helpers conservan sus nombres; las declaraciones zerulean que coinciden se renombran.
func (e *plan) renameRuntimeSymbols(p *ir.Program) {
	if len(p.Modules) > 0 {
		e.root = p.Modules[0]
	}
	e.declNames = map[ir.Declaration]string{}
	reserve := func(d ir.Declaration) {
		if d.DeclModule() == e.root && (d.DeclName() == "zr_rt" || d.DeclName() == "zr_main") {
			e.declNames[d] = e.reserved.fresh("user")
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
