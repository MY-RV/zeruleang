package check

import (
	"testing"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func TestProbeIsolation(t *testing.T) {
	param := &ir.TypeParam{Name: "T", Constraints: []ir.Constraint{{Name: "Stringable"}}}
	box := &ir.Struct{Name: "Caja", TypeParams: []*ir.TypeParam{param}}
	item := &ir.Enum{Name: "Dato", CloneMethod: &ir.Func{Name: "[clone]"}}
	asm := newAsmModule()
	// Un append sobre la misma reserva también cuenta como escritura.
	errs := []syntax.Error{{Msg: "previo"}, {Msg: "reserva"}}
	c := &checker{
		module:         &ir.Module{},
		errs:           errs[:1],
		asm:            asm,
		sourcePrelude:  &sourcePrelude{structs: map[string]*ir.Struct{"Caja": box}},
		enums:          map[string]*ir.Enum{"Dato": item, "Asm": asm.arch},
		protocolUses:   &protocolUses{concrete: map[*ir.Func]bool{}, synchronous: map[protocolSite]bool{}},
		stringableUses: ir.StringableUses{},
		autoCleanups:   map[cleanupSite]bool{},
	}
	c.st = newFlowState()
	v := &ir.Var{}
	c.st.moved[v] = movedAt{}
	types := c.typeProbe()
	c.headers = true
	bounds := c.constraintProbe()
	te := &syntax.TypeExpr{Name: "Caja", Args: []*syntax.TypeExpr{{Name: "Dato"}}}
	for _, p := range []*checker{types, bounds} {
		p.resolveType(te)
		p.resolveType(&syntax.TypeExpr{Name: "Asm"})
		if len(p.errs) != 0 || len(p.stringableUses) != 1 {
			t.Fatalf("no se comprobó Stringable en la sonda: %v", p.errs)
		}
		p.resolveType(&syntax.TypeExpr{Name: "Desconocido"})
		if len(p.errs) != 1 {
			t.Fatal("faltó el diagnóstico local")
		}
	}
	cleanup := cleanupProbe(c.methods, cleanupSite{})
	cleanup.recordCleanup(param, syntax.Pos{})
	if len(cleanup.autoCleanups) != 1 || len(c.autoCleanups) != 0 {
		t.Fatal("la sonda debe recoger las limpiezas por separado")
	}
	for _, p := range []*checker{types, bounds, cleanup} {
		p.st.dead = true
		delete(p.st.moved, v)
	}
	if _, ok := c.st.moved[v]; !ok || c.st.dead {
		t.Error("la sonda alteró el flujo")
	}
	if len(c.errs) != 1 || c.errs[0].Msg != "previo" || errs[1].Msg != "reserva" {
		t.Error("la sonda escribió en los diagnósticos del original")
	}
	if c.asm.usesArch || c.sourcePrelude.used {
		t.Error("la sonda marcó declaraciones como usadas")
	}
	if len(c.protocolUses.synchronous) != 0 || len(c.protocolUses.concrete) != 0 || len(c.stringableUses) != 0 {
		t.Error("la sonda registró usos de protocolos en el original")
	}
	c.headers = false
	c.resolveType(te)
	if len(c.protocolUses.synchronous) != 1 || len(c.stringableUses) != 1 {
		t.Fatal("fuera de la sonda deben registrarse Clone y Stringable")
	}
}
