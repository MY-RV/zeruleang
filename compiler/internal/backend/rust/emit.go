// Package rust traduce la IR de zerulean a código Rust.
package rust

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

// Emit genera main.rs a partir de la IR.
func Emit(p *ir.Program, source string) string { return EmitWithOptions(p, source, Options{}) }

type CallSite struct {
	File      string
	Line, Col int
	Path      string
	Callback  bool
	Waits     bool
}

type CallRange struct{ Start, End, Call int }

type Emission struct {
	CallRanges     []CallRange
	RustCalls      []CallSite
	Code           string
	Bridges        map[string]string // Nombre del crate y contenido de src/lib.rs.
	NeedsTokio     bool
	NeedsZrrt      bool
	UsesAsyncTasks bool
}

func EmitWithOptions(p *ir.Program, source string, options Options) string {
	return EmitArtifact(p, source, options).Code
}

func EmitArtifact(p *ir.Program, source string, options Options) Emission {
	return emitProgram(planProgram(p, options), source)
}

func emitProgram(pl *plan, source string) Emission {
	p := pl.program
	e := &emitter{
		plan:            pl,
		cbridge:         planCBridge(p),
		nameAllocator:   pl.reserved.clone(),
		sb:              &strings.Builder{},
		asmTargets:      asmAll,
		interfaceClones: map[*ir.Interface]string{},
		interfaceViews:  map[*ir.Interface][2]string{},
		enumHelpers:     map[*ir.Enum]*enumHelpers{},
		switchLabels:    map[*ir.Switch]string{},
		hoisted:         map[*ir.Var]bool{},
		deferActions:    map[*ir.Defer]*deferAction{},
		activeDefers:    map[string]bool{},
		deferAlias:      map[string]string{},
		captureNames:    map[*ir.Var]string{},
		captureOwned:    map[*ir.Var]bool{},
	}
	if e.usesError {
		e.interfaceClones[e.errorInterface] = e.errorClone
		e.interfaceViews[e.errorInterface] = e.errorViews
	}
	e.line("#![forbid(unsafe_code)]")
	e.line("// Generado por zer desde %s. No editar.", source)
	e.line("#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,")
	allow := "    dead_code, unreachable_code, non_snake_case"
	if e.usesRescue || e.usesChecked {
		allow += ", non_camel_case_types"
	}
	if e.usesDefer {
		allow += ", non_camel_case_types"
	}
	if e.usesRuntime {
		allow += ", arithmetic_overflow, unconditional_panic"
	}
	e.line("%s)]", allow)
	if e.usesError {
		e.errorSupport()
	}
	if e.usesText {
		e.textSupport()
	}
	if e.usesRuntime {
		e.runtimeSupport()
	}
	if e.usesIterator {
		e.iteratorSupport()
	}
	if e.usesLending {
		e.lendingSupport()
	}
	e.stringableSupport()
	e.printSupport()
	e.truthSupport()
	if len(p.Modules) == 0 {
		e.emitTypeLists(nil)
		e.declarations(p.Structs, p.Enums, p.Funcs)
		for _, u := range p.Unions {
			e.union(u)
		}
		for _, i := range p.Interfaces {
			if i != e.errorInterface {
				e.trait(i)
			}
		}
	} else {
		e.module(p.Modules[0])
		for _, m := range p.Modules[1:] {
			if inlineModule(m) {
				continue
			}
			e.line("")
			e.line("mod %s {", e.modules[m])
			e.ind++
			e.module(m)
			e.ind--
			e.line("}")
		}
	}
	if e.usesTasks {
		// Esta constante refleja los puentes emitidos. Una llamada puede
		// omitir argumentos de la IR después de un argumento Never.
		e.line("")
		e.line("impl crate::zr_rt::WorkerPool { const SYNC_CALLBACKS: bool = %t; }", e.emittedSyncCallback)
	}
	code, ranges := extractCallRanges(e.sb.String())
	return Emission{
		Code:           code,
		Bridges:        e.bridges(),
		CallRanges:     ranges,
		RustCalls:      e.rustCalls,
		NeedsTokio:     e.needsTokio,
		NeedsZrrt:      e.needsZrrt,
		UsesAsyncTasks: e.usesAsyncTasks,
	}
}

type emitter struct {
	cbridge *cBridge
	*plan
	nameAllocator
	asmTargets          asmTargets
	asmFunctions        map[*ir.AsmExec]*asmFunction
	asmBridges          []*asmFunction
	cloneCallbacks      map[*ir.Function]string
	rustCalls           []CallSite
	emittedSyncCallback bool
	immutableSlots      map[*ir.Var]bool
	generatorSink       string
	async               bool
	inFiber             bool
	sb                  *strings.Builder
	ind                 int
	receiver            *ir.Var
	argLifetime         string
	current             *ir.Module
	aliases             map[ir.Declaration]string
	enumHelpers         map[*ir.Enum]*enumHelpers
	switchLabels        map[*ir.Switch]string
	loopLabels          []string
	blockNames          map[string]string
	checked             string
	deferredOrigin      string
	deferOwnedViews     map[*ir.Var]bool
	catches             []*catchBoundary
	returning           *ir.Func
	hoisted             map[*ir.Var]bool
	deferActions        map[*ir.Defer]*deferAction
	deferDrops          map[*ir.Var]*deferAction
	activeDefers        map[string]bool
	deferAlias          map[string]string
	captureNames        map[*ir.Var]string
	lockLoans           []lockLoan
	lockLocals          map[*ir.Var]string
	keyChecks           map[*ir.LockTarget]string
	captureFields       []capturedField
	lendingBody         *ir.Func
	storageNames        map[*ir.Var]string
	captureOwned        map[*ir.Var]bool
	interfaceClones     map[*ir.Interface]string
	interfaceViews      map[*ir.Interface][2]string
	inTraitImpl         bool
}

func (e *emitter) line(f string, a ...any) {
	if f != "" {
		e.sb.WriteString(strings.Repeat("    ", e.ind))
		fmt.Fprintf(e.sb, f, a...)
	}
	e.sb.WriteByte('\n')
}
