package check

import (
	"testing"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func TestProbeIsolation(t *testing.T) {
	param := &ir.TypeParam{Name: "T", Constraints: []ir.Constraint{{Name: "Textable"}}}
	box := &ir.Struct{Name: "Box", TypeParams: []*ir.TypeParam{param}}
	item := &ir.Enum{Name: "Dato", CloneMethod: &ir.Func{Name: "[clone]"}}
	asm := newAsmModule()
	// Un append sobre la misma reserva también cuenta como escritura.
	errs := []syntax.Error{{Msg: "previo"}, {Msg: "reserva"}}
	c := &checker{
		module:        &ir.Module{},
		errs:          errs[:1],
		asm:           asm,
		sourcePrelude: &sourcePrelude{structs: map[string]*ir.Struct{"Box": box}},
		enums:         map[string]*ir.Enum{"Dato": item, "Asm": asm.arch},
		protocolUses:  &protocolUses{concrete: map[*ir.Func]bool{}, synchronous: map[protocolSite]bool{}},
		textableUses:  ir.TextableUses{},
		autoCleanups:  map[cleanupSite]bool{},
	}
	c.st = newFlowState()
	v := &ir.Var{}
	c.st.moved[v] = movedAt{}
	types := c.typeProbe()
	c.headers = true
	bounds := c.constraintProbe()
	te := &syntax.TypeExpr{Name: "Box", Args: []*syntax.TypeExpr{{Name: "Dato"}}}
	for _, p := range []*checker{types, bounds} {
		p.resolveType(te)
		p.resolveType(&syntax.TypeExpr{Name: "Asm"})
		if len(p.errs) != 0 || len(p.textableUses) != 1 {
			t.Fatalf("Textable was not checked in the probe: %v", p.errs)
		}
		p.resolveType(&syntax.TypeExpr{Name: "Desconocido"})
		if len(p.errs) != 1 {
			t.Fatal("local diagnostic missing")
		}
	}
	cleanup := cleanupProbe(c.methods, cleanupSite{})
	cleanup.recordCleanup(param, syntax.Pos{})
	if len(cleanup.autoCleanups) != 1 || len(c.autoCleanups) != 0 {
		t.Fatal("the probe must collect cleanups separately")
	}
	for _, p := range []*checker{types, bounds, cleanup} {
		p.st.dead = true
		delete(p.st.moved, v)
	}
	if _, ok := c.st.moved[v]; !ok || c.st.dead {
		t.Error("the probe changed the flow")
	}
	if len(c.errs) != 1 || c.errs[0].Msg != "previo" || errs[1].Msg != "reserva" {
		t.Error("the probe wrote to the original's diagnostics")
	}
	if c.asm.usesArch || c.sourcePrelude.used {
		t.Error("the probe marked declarations as used")
	}
	if len(c.protocolUses.synchronous) != 0 || len(c.protocolUses.concrete) != 0 || len(c.textableUses) != 0 {
		t.Error("the probe recorded protocol uses in the original")
	}
	c.headers = false
	c.resolveType(te)
	if len(c.protocolUses.synchronous) != 1 || len(c.textableUses) != 1 {
		t.Fatal("Clone and Textable must be recorded outside the probe")
	}
}
