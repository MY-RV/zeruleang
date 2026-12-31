package check

import (
	"maps"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// Se comparten el ámbito, la identidad de tipos y métodos y las tablas de
// implementaciones de la IR. Flujo, diagnósticos y usos quedan en la sonda.
func (c *checker) typeProbe() *checker {
	p := *c
	p.editor = nil
	p.hints = nil
	p.errs, p.pending = nil, nil
	p.protocolUses = nil
	p.textableUses = ir.TextableUses{}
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
