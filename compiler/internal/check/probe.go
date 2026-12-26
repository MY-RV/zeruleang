package check

import (
	"maps"

	"github.com/my-rv/zeruleang/internal/ir"
)

// Se comparten el ámbito, la identidad de tipos y métodos y las tablas de
// implementaciones de la IR. Flujo, diagnósticos y usos quedan en la sonda.
func (c *checker) typeProbe() *checker {
	p := *c
	p.editor = nil
	p.errs, p.pending = nil, nil
	p.protocolUses = nil
	p.stringableUses = ir.StringableUses{}
	p.methodAmbiguities = maps.Clone(c.methodAmbiguities)
	p.exprPositions, p.autoCleanups = nil, nil
	p.st = newFlowState()
	if c.asm != nil {
		asm := *c.asm
		p.asm = &asm
	}
	if c.sourcePrelude != nil {
		prelude := *c.sourcePrelude
		p.sourcePrelude = &prelude
	}
	return &p
}

// Incluso al leer cabeceras hay que decidir ahora si el receptor cumple.
func (c *checker) constraintProbe() *checker {
	p := c.typeProbe()
	p.headers = false
	return p
}

// El lugar léxico ya se revisó. Solo se consultan los métodos de dispose.
func cleanupProbe(methods map[ir.Type]map[string]*ir.Func, site cleanupSite) *checker {
	p := &checker{methods: methods, autoCleanups: map[cleanupSite]bool{}}
	p.st = newFlowState()
	p.cleanupBlock, p.fn = site.block, site.owner
	return p
}

// zr.T ignora los nombres locales. Sus diagnósticos sí vuelven al llamador.
func (c *checker) builtinTypeScope(args map[string]ir.Type) *checker {
	global := *c
	global.scope = nil
	global.imports = nil
	global.funcs = nil
	global.constants = nil
	global.interfaces = nil
	global.aliases = nil
	global.enums = nil
	global.structs = nil
	global.timeImports = nil
	global.typeParams = nil
	global.concreteTypes = args
	return &global
}
