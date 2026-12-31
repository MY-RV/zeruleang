package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Iterator, Iterable y las comparaciones tienen adaptadores síncronos en
// Rust. Una función libre puede usar directamente el método concreto. El
// borrado de tipo, en cambio, perdería la espera y el préstamo del cursor.
type protocolSite struct {
	module   *ir.Module
	method   *ir.Func
	pos      syntax.Pos
	contract string
}

type protocolUses struct {
	concrete    map[*ir.Func]bool
	synchronous map[protocolSite]bool
}

func (c *checker) protocolMethods(t ir.Type, contract string) (*ir.Func, *ir.Func) {
	switch contract {
	case "Iterable":
		if f := c.method(t, "[iterator]", false); f != nil {
			return f, ir.FuncOrigin(f).IteratorNext
		}
	case "Iterator":
		return c.method(t, "next", false), nil
	case "Ordered":
		return c.method(t, "[<]", false), c.method(t, "[==]", false)
	case "Equatable":
		return c.method(t, "[==]", false), nil
	}
	return nil, nil
}

func (c *checker) protocolArgument(t ir.Type, contract string, concrete bool, pos syntax.Pos) bool {
	if c.protocolUses == nil {
		return false
	}
	first, second := c.protocolMethods(t, contract)
	specialize := false
	for _, f := range []*ir.Func{first, second} {
		f = ir.FuncOrigin(f)
		if f == nil || f.Module == nil {
			continue
		}
		if concrete {
			if _, seen := c.protocolUses.concrete[f]; !seen {
				c.protocolUses.concrete[f] = ir.LazyCursorElem(f.Ret) != nil
			}
			specialize = specialize || c.protocolUses.concrete[f]
		} else {
			c.protocolUses.synchronous[protocolSite{c.module, f, pos, contract}] = true
		}
	}
	return specialize
}

// Las llamadas genéricas pueden descubrir otras llamadas al especializarse.
// Solo hay que volver a revisar los cuerpos cuando aparece una espera nueva.
func (u *protocolUses) update(blocking map[*ir.Func]bool) bool {
	changed := false
	for f, known := range u.concrete {
		if !known && (ir.FuncWaits(f) || blocking[f]) {
			u.concrete[f] = true
			changed = true
		}
	}
	return changed
}

func (u *protocolUses) check(refs *variadicReferences, blocking map[*ir.Func]bool) {
	for site := range u.synchronous {
		if site.contract == "Clone" {
			if ir.FuncWaits(site.method) {
				refs.owners[site.module].errf(site.pos, "%s.[clone] can wait; clone the value directly before using it in another type or in a generic", site.method.Owner)
			}
			continue
		}
		if blocking[site.method] || ir.LazyCursorElem(site.method.Ret) != nil {
			refs.owners[site.module].errf(site.pos, "%s requires a synchronous method in this signature and %s can wait; use the concrete type or a free generic function", site.contract, site.method.Name)
		}
	}
}

func inferProtocolWaits(prog *ir.Program, refs *variadicReferences, lists []*ir.TypeList) (map[*ir.Func]bool, func(any) bool) {
	for _, list := range lists {
		for _, m := range list.Methods {
			for _, impl := range m.Implementations {
				prog.Dispatch.Add(m.Signature, impl)
			}
		}
	}
	for _, helper := range refs.helpers {
		prog.Funcs = append(prog.Funcs, helper.fn)
	}
	for _, m := range prog.Modules {
		prog.Funcs = append(prog.Funcs, m.Defaults...)
	}
	for _, iface := range prog.Interfaces {
		for _, instance := range iface.Instances {
			if len(instance.Implementors) > 0 {
				prog.Interfaces = append(prog.Interfaces, instance)
			}
		}
	}
	ir.InferWaits(prog)
	return ir.BlockingWaits(prog)
}
