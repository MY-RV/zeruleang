package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// plan reúne las decisiones del programa completo. La emisión solo lo consulta.
type plan struct {
	comparisons map[ir.Type]bool
	program     *ir.Program
	manual      map[ir.Stmt]*ir.ManualRegion

	// Soporte de runtime y adaptadores.
	usesRuntime        bool
	usesBuffers        bool
	usesStdi           bool
	usesRaise          bool
	usesError          bool
	usesErrorRaise     bool
	usesRescue         bool
	usesDefer          bool
	usesDelayed        bool
	usesResult         bool
	usesProcess        bool
	usesChecked        bool
	usesShifts         bool
	usesGenericBits    bool
	usesMathLimitation bool
	usesMathNamespace  bool
	usesText           bool
	usesTextUnits      bool
	usesTextDecode     bool
	usesErasedUTF      bool
	usesUTFMut         bool
	usesGenericUTF     bool
	usesIterator       bool
	usesGlobalLocks    bool
	usesSharedTasks    bool
	usesHandles        bool
	usesTasks          bool
	usesAsyncTasks     bool
	usesFibers         bool
	usesBoundCombiners bool
	usesAtomic         bool
	usesCollections    bool
	usesTime           bool
	usesMonotonic      bool
	usesCalendar       bool
	usesDates          bool
	usesWideTimeInt    bool
	usesThreadSleep    bool
	usesAsyncSleep     bool
	usesUntil          bool
	usesTimedWait      bool
	usesCancelWait     bool
	usesCancelUntil    bool
	usesYield          bool
	needsTokio         bool
	needsZrrt          bool // Las primitivas que lo requieren empiezan en la tanda de punteros.
	borrowedTaskWait   bool
	usesAwaitable      bool
	usesLending        bool
	usesAsyncBridge    bool
	usesCallbackClone  bool
	cloneSignatures    map[*ir.Block][]*ir.Function
	rustFunctionValues bool
	localFutures       map[*ir.Func]bool
	sendMethods        map[*ir.Func]bool
	sendText           bool
	sendPrint          bool
	textTypes          map[ir.Type]bool
	formats            []*ir.TextFormat
	printMethods       []*ir.Stringify
	printPlans         [2]*printPlan
	formatGenerics     bool
	quoteText          string
	textable           string
	stringify          string
	checkedClones      map[*ir.Func]*ir.Func
	checkedDefers      map[*ir.Defer]bool
	checkedInvoke      bool
	checkedListAbs     map[*ir.Func]string

	// Representación de valores y hechos recogidos en los cuerpos.
	globalTypes     map[ir.Type]bool
	unionStorage    map[*ir.Union]*ir.Union
	lentParams      map[*ir.TypeParam]bool
	handleParams    map[*ir.TypeParam]bool
	truthTypes      map[ir.Type]bool
	truthTrait      string
	truthUnits      bool
	exclusiveParams map[*ir.TypeParam]bool
	methodClones    map[*ir.Block][]*ir.TypeParam
	movableFields   map[*ir.Struct]map[string]bool
	loopVars        map[*ir.Var]bool
	targetLabels    map[string]bool
	deferTargets    map[string]bool
	usesSwitch      bool

	asmLexicalTargets map[*ir.AsmExec]asmTargets

	// Nombres globales, incluidas las reservas para los temporales.
	reserved        nameAllocator
	runtime         string
	iteratorRuntime string
	textModule      string
	lendingModule   string
	stringType      string
	vectorType      string
	optionType      string
	some, none      string
	errorInterface  *ir.Interface
	errorType       string
	errorTrait      string
	errorBasic      string
	errorClone      string
	errorViews      [2]string
	root            *ir.Module
	modules         map[*ir.Module]string
	declNames       map[ir.Declaration]string
	structNames     map[*ir.Struct]string
	fieldsPresent   map[*ir.Struct]string
	protocolNames   map[*ir.Func]string
	extensions      map[*ir.Func]string
	typeLists       []*ir.TypeList
	typeListNames   map[*ir.TypeList]string
}

func planProgram(p *ir.Program, options Options) *plan {
	e := &plan{
		program:         p,
		declNames:       map[ir.Declaration]string{},
		reserved:        nameAllocator{names: map[string]bool{}},
		stringType:      "String",
		vectorType:      "Vec",
		optionType:      "Option",
		errorType:       "ZrError",
		some:            "Some",
		none:            "None",
		errorInterface:  p.Error,
		cloneSignatures: map[*ir.Block][]*ir.Function{},
		methodClones:    map[*ir.Block][]*ir.TypeParam{},
		loopVars:        map[*ir.Var]bool{},
		targetLabels:    map[string]bool{},
		deferTargets:    map[string]bool{},
		movableFields:   map[*ir.Struct]map[string]bool{},
	}
	e.scan(p)
	e.scanMathLists()
	e.planSendMethods()
	e.planHandleParams(p.Funcs)
	e.needsTokio = e.usesTasks && options.Runtime != "std"
	e.planNames(p)
	return e
}

// El orden de reserva fija también la numeración de los temporales de emisión.
func (e *plan) planNames(p *ir.Program) {
	names := e.reserved.names
	e.planFieldChecks(p.Structs)
	if e.usesText {
		e.textModule = e.reserved.generatedName("__zr_text")
	}
	if e.usesLending {
		e.lendingModule = e.reserved.generatedName("__zr_lending")
	}
	for _, f := range p.Funcs {
		if e.checkedClones[f] != nil {
			clone := *f
			clone.Name = e.reserved.fresh("checked")
			clone.Origin = nil
			clone.Params = append(append([]*ir.Var{}, f.Params...), &ir.Var{Name: e.reserved.fresh("origin_param"), Type: ir.U64})
			e.checkedClones[f] = &clone
		}
	}
	e.runtime = "zr_rt"
	if e.usesRuntime {
		names[e.runtime] = true
		names["zr_main"] = true
		e.renameRuntimeSymbols(p)
	}
	for _, m := range p.Modules {
		for _, g := range m.Globals {
			e.declNames[g] = e.reserved.fresh("global")
		}
	}
	e.structNames = map[*ir.Struct]string{}
	for _, st := range p.Structs {
		if strings.Contains(st.Name, ".") {
			e.structNames[st] = e.reserved.generatedName(strings.ReplaceAll(st.Name, ".", "_"))
		}
	}
	if names["Vec"] {
		e.vectorType = "::std::vec::Vec"
	}
	if names["Option"] {
		e.optionType = "::std::option::Option"
	}
	if names["String"] {
		e.stringType = "::std::string::String"
	}
	if names["Some"] || names["None"] || e.optionType != "Option" {
		e.some, e.none = "::std::option::Option::Some", "::std::option::Option::None"
	}
	for names[e.errorType] {
		e.errorType = "_" + e.errorType
	}
	names[e.errorType] = true
	if e.usesError {
		e.errorTrait = e.reserved.generatedName("ZrErrorTrait")
		e.errorBasic = e.reserved.generatedName("ZrBasicError")
		e.errorClone = e.reserved.generatedName("__zr_clone_error")
		e.errorViews = [2]string{e.reserved.generatedName("__zr_error_view"), e.reserved.generatedName("__zr_error_view_mut")}
	}
	for _, u := range p.Unions {
		if storage := e.unionStorage[u]; storage != nil {
			storage.Name = e.reserved.generatedName(u.Name + "_storage")
		}
	}
	e.moduleNames(p.Modules)
	e.planProtocolNames(p)
	e.planPrinting()
	if len(e.truthTypes) != 0 {
		e.truthTrait = e.reserved.generatedName("ZrTruth")
		for t := range e.truthTypes {
			if unit, ok := t.(*ir.TextUnitType); ok && unit.Text.Kind() == ir.KTypeParam {
				e.truthUnits = true
				break
			}
		}
	}
}

func (e *plan) planProtocolNames(p *ir.Program) {
	names := e.reserved.names
	e.protocolNames = map[*ir.Func]string{}
	e.nameTypeLists()
	e.extensions = map[*ir.Func]string{}
	e.iteratorRuntime = "__Zr"
	for names[e.iteratorRuntime+"Iterator"] || names[e.iteratorRuntime+"Iterable"] || names[e.iteratorRuntime+"Cursor"] || names[e.iteratorRuntime+"IterableTrait"] || names[e.iteratorRuntime+"Next"] || names[e.iteratorRuntime+"Traversal"] || names[e.iteratorRuntime+"NativeCursor"] {
		e.iteratorRuntime = "_" + e.iteratorRuntime
	}
	for _, iface := range p.Interfaces {
		if iface.Lockeable {
			// El contrato se emite en la raíz y puede coincidir con un tipo local.
			e.declNames[iface] = e.reserved.generatedName(iface.Name)
		} else if iface.LockArg != nil {
			e.declNames[iface] = e.reserved.generatedName("__ZrMustLock")
		}
		for _, f := range iface.Methods {
			if f.Protocol {
				e.protocolNames[f] = e.reserved.generatedName("__zr_contract_protocol")
			}
		}
	}
	for _, f := range p.Funcs {
		if f.Protocol {
			names := map[string]string{"[clone]": "clone", "[text]": "string", "[==]": "eq", "[<]": "lt", "[+]": "add", "[-]": "sub", "[*]": "mul", "[/]": "div", "[%]": "rem", "[&]": "bitand", "[|]": "bitor", "[^]": "bitxor", "[<<]": "shl", "[>>]": "shr", "[-u]": "neg", "[!]": "not", "[~]": "bitnot", "[[]]": "index", "[call]": "call", "[iterator]": "iterator", "[dispose]": "dispose", "[lock]": "lock"}
			e.protocolNames[f] = e.reserved.generatedName("__zr_" + names[f.Name])
		}
		if f.Extension {
			e.extensions[f] = e.reserved.generatedName("ZrExtension" + strings.ToUpper(f.Name[:1]) + f.Name[1:])
			if clone := e.checkedClones[f]; clone != nil {
				e.extensions[clone] = e.extensions[f]
			}
		}
	}
}

// La primera aparición de cada firma determina el orden de sus temporales.
func distinctSignatures(signatures []*ir.Function) []*ir.Function {
	seen := map[*ir.Function]bool{}
	distinct := signatures[:0]
	for _, t := range signatures {
		if !seen[t] {
			distinct = append(distinct, t)
			seen[t] = true
		}
	}
	return distinct
}

// Un generador puede cambiar de trabajador entre yields. Las llamadas que
// llegan a un futuro local deben completarse antes de volver a ceder el control.
// Propagamos sobre las aristas de scan, sin volver a recorrer los cuerpos.
func callbackFutures(callers map[*ir.Func][]*ir.Func, pending []*ir.Func) map[*ir.Func]bool {
	local := map[*ir.Func]bool{}
	for len(pending) != 0 {
		f := pending[0]
		pending = pending[1:]
		if !local[f] {
			local[f] = true
			pending = append(pending, callers[f]...)
		}
	}
	return local
}
