// Package rust traduce la IR de zerulean a código Rust.
package rust

import (
	"fmt"
	"github.com/my-rv/zeruleang/internal/adapter"
	"path/filepath"
	"strings"
	"unicode"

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
	CallRanges []CallRange
	RustCalls  []CallSite
	Code       string
	NeedsTokio bool
}

func EmitWithOptions(p *ir.Program, source string, options Options) string {
	return EmitArtifact(p, source, options).Code
}
func EmitArtifact(p *ir.Program, source string, options Options) Emission {
	e := &emitter{sb: &strings.Builder{}, stringType: "String", vectorType: "Vec", optionType: "Option", errorType: "ZrError", some: "Some", none: "None", names: map[string]bool{}}
	e.taskRuntime = options.Runtime
	e.interfaceClones = map[*ir.Interface]string{}
	e.interfaceViews = map[*ir.Interface][2]string{}
	e.allInterfaces = p.Interfaces
	e.errorInterface = p.Error
	e.hoisted = map[*ir.Var]bool{}
	e.loopVars = map[*ir.Var]bool{}
	e.targetLabels = map[string]bool{}
	e.deferTargets = map[string]bool{}
	e.plainDeferSites = map[*ir.Defer]bool{}
	e.deferActions = map[*ir.Defer]*deferAction{}
	e.activeDefers = map[string]bool{}
	e.deferAlias = map[string]string{}
	e.captureNames = map[*ir.Var]string{}
	e.captureOwned = map[*ir.Var]bool{}
	e.sharedTuples = map[int]bool{}
	e.movableFields = map[*ir.Struct]map[string]bool{}
	e.scan(p)
	if e.usesYield && e.usesAwaitable {
		e.localFutures = callbackFutures(p)
	}
	e.planFieldChecks(p.Structs)
	if e.usesText {
		e.textModule = e.generatedName("__zr_text")
	}
	e.planShared(p)
	e.sharedNames = map[*ir.Struct][4]string{}
	if e.usesRefs {
		for _, st := range p.Structs {
			for _, field := range st.Fields {
				e.names[field.Name] = true
			}
		}
		for _, st := range p.Structs {
			if !e.sharedStructs[st] {
				continue
			}
			e.sharedNames[st] = [4]string{e.fresh("pieces"), e.fresh("held"), e.fresh("fields"), e.fresh("payload")}
		}
	}
	for _, f := range p.Funcs {
		if e.checkedClones[f] != nil {
			clone := *f
			clone.Name = e.fresh("checked")
			clone.Origin = nil
			clone.Params = append(append([]*ir.Var{}, f.Params...), &ir.Var{Name: e.fresh("origin_param"), Type: ir.U64})
			e.checkedClones[f] = &clone
		}
	}
	e.runtime = "zr_rt"
	if e.usesRuntime {
		e.names[e.runtime] = true
		e.names["zr_main"] = true
		e.renameRuntimeSymbols(p)
	}
	e.structNames = map[*ir.Struct]string{}
	for _, st := range p.Structs {
		if strings.Contains(st.Name, ".") {
			e.structNames[st] = e.generatedName(strings.ReplaceAll(st.Name, ".", "_"))
		}
	}
	if e.names["Vec"] {
		e.vectorType = "::std::vec::Vec"
	}
	if e.names["Option"] {
		e.optionType = "::std::option::Option"
	}
	if e.names["String"] {
		e.stringType = "::std::string::String"
	}
	if e.names["Some"] || e.names["None"] || e.optionType != "Option" {
		e.some, e.none = "::std::option::Option::Some", "::std::option::Option::None"
	}
	for e.names[e.errorType] {
		e.errorType = "_" + e.errorType
	}
	e.names[e.errorType] = true
	if e.usesError {
		e.errorTrait = e.generatedName("ZrErrorTrait")
		e.errorBasic = e.generatedName("ZrBasicError")
		e.interfaceClones[e.errorInterface] = e.generatedName("__zr_clone_error")
		e.interfaceViews[e.errorInterface] = [2]string{e.generatedName("__zr_error_view"), e.generatedName("__zr_error_view_mut")}
	}
	e.moduleNames(p.Modules)
	e.protocolNames = map[*ir.Func]string{}
	e.extensions = map[*ir.Func]string{}
	e.iteratorRuntime = "__Zr"
	for e.names[e.iteratorRuntime+"Iterator"] || e.names[e.iteratorRuntime+"Iterable"] || e.names[e.iteratorRuntime+"Cursor"] || e.names[e.iteratorRuntime+"IterableTrait"] || e.names[e.iteratorRuntime+"Next"] || e.names[e.iteratorRuntime+"Traversal"] || e.names[e.iteratorRuntime+"NativeCursor"] {
		e.iteratorRuntime = "_" + e.iteratorRuntime
	}
	for _, iface := range p.Interfaces {
		for _, f := range iface.Methods {
			if f.Protocol {
				e.protocolNames[f] = e.generatedName("__zr_contract_protocol")
			}
		}
	}
	for _, f := range p.Funcs {
		if f.Protocol {
			names := map[string]string{"[text]": "string", "[==]": "eq", "[<]": "lt", "[+]": "add", "[-]": "sub", "[*]": "mul", "[/]": "div", "[%]": "rem", "[-u]": "neg", "[!]": "not", "[[]]": "index", "[call]": "call", "[iterator]": "iterator", "[dispose]": "dispose"}
			e.protocolNames[f] = e.generatedName("__zr_" + names[f.Name])
		}
		if f.Extension {
			e.extensions[f] = e.generatedName("ZrExtension" + strings.ToUpper(f.Name[:1]) + f.Name[1:])
			if clone := e.checkedClones[f]; clone != nil {
				e.extensions[clone] = e.extensions[f]
			}
		}
		if ir.NextElement(f) != nil {
			e.usesIterator = true
		}
		if f.Name == "[iterator]" && ir.LazyCursorElem(f.Ret) == nil {
			e.usesIterator = true
		}
	}
	e.line("#![forbid(unsafe_code)]")
	e.line("// Generado por zer desde %s. No editar.", source)
	e.line("#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,")
	allow := "    dead_code, unreachable_code, non_snake_case"
	if e.usesRescue || e.usesChecked || e.usesRefs {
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
	if len(p.Modules) == 0 {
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
		e.line("")
		e.line("impl crate::zr_rt::WorkerPool { const SYNC_CALLBACKS: bool = %t; }", e.syncCallbacks)
	}
	code, ranges := extractCallRanges(e.sb.String())
	return Emission{Code: code, CallRanges: ranges, RustCalls: e.rustCalls, NeedsTokio: e.usesTasks && e.taskRuntime != "std"}
}

func visibility(vis string) string {
	switch vis {
	case "itn":
		return "pub(crate) "
	case "pub":
		return "pub "
	}
	return ""
}

// Cada archivo conserva su espacio de nombres, incluso si comparte basename.
func (e *emitter) moduleNames(ms []*ir.Module) {
	e.modules = map[*ir.Module]string{}
	if len(ms) == 0 {
		return
	}
	e.root = ms[0]
	e.modules[e.root] = ""
	reserved := map[string]bool{}
	for _, name := range []string{"String", "Vec", "Option", "Some", "None", "std"} {
		reserved[name] = true
	}
	for name := range e.names {
		reserved[ident(name)] = true
	}
	for _, m := range ms[1:] {
		path, err := filepath.Rel(filepath.Dir(e.root.Path), m.Path)
		if strings.HasPrefix(m.Path, "rust:") {
			path = m.Path
		} else if err != nil {
			path = filepath.Base(m.Path)
		}
		path = strings.TrimSuffix(filepath.ToSlash(path), filepath.Ext(path))
		var b strings.Builder
		for _, r := range path {
			if unicode.IsLetter(r) || unicode.IsDigit(r) || r == '_' {
				b.WriteRune(r)
			} else {
				b.WriteByte('_')
			}
		}
		base := b.String()
		if base == "" || base == "_" || unicode.IsDigit([]rune(base)[0]) {
			base = "zr_" + base
		}
		name := base
		for i := 2; reserved[ident(name)]; i++ {
			name = fmt.Sprintf("%s_%d", base, i)
		}
		name = ident(name)
		reserved[name] = true
		e.names[name] = true
		e.modules[m] = name
	}
}

func inlineModule(m *ir.Module) bool {
	if !strings.HasPrefix(m.Path, "rust:") {
		return false
	}
	for _, f := range m.Funcs {
		if _, ok := f.Bridge.(*adapter.Call); !ok {
			return false
		}
	}
	return true
}

func (e *emitter) module(m *ir.Module) {
	e.current = m
	e.aliases = map[ir.Declaration]string{}
	for _, imp := range m.Imports {
		if st, ok := imp.Decl.(*ir.Struct); ok && st.RustPath != "" {
			continue
		}
		if f, ok := imp.Decl.(*ir.Func); ok {
			if _, inline := f.Bridge.(*adapter.Call); inline {
				continue
			}
		}
		if _, ok := imp.Decl.(*ir.Constant); ok {
			continue
		}
		if _, ok := imp.Decl.(*ir.GroupDecl); ok {
			continue
		}
		name := ident(imp.Name)
		if e.usesRuntime && m == e.root && (imp.Name == "zr_rt" || imp.Name == "zr_main") {
			name = e.fresh("user")
		}
		if name == e.symbolName(imp.Decl) {
			e.line("use %s;", e.qualified(imp.Decl))
		} else {
			e.line("use %s as %s;", e.qualified(imp.Decl), name)
		}
		if _, ok := e.aliases[imp.Decl]; !ok && imp.Name != "_" {
			e.aliases[imp.Decl] = name
		}
	}
	funcs := append([]*ir.Func(nil), m.Funcs...)
	funcs = append(funcs, m.Defaults...)
	for _, u := range m.Unions {
		e.union(u)
	}
	for _, i := range m.Interfaces {
		e.trait(i)
	}
	e.declarations(m.Structs, m.Enums, funcs)
}

func (e *emitter) qualified(d ir.Declaration) string {
	path := "crate::"
	if name := e.modules[d.DeclModule()]; name != "" {
		path += name + "::"
	}
	return path + e.declIdent(d)
}

func (e *emitter) declarationName(d ir.Declaration) string {
	if d.DeclModule() == e.current {
		return e.declIdent(d)
	}
	if alias, ok := e.aliases[d]; ok {
		return alias
	}
	return e.qualified(d)
}

func (e *emitter) errorName() string {
	if e.current != e.root {
		return "crate::" + e.errorType
	}
	return e.errorType
}

func (e *emitter) declarations(structs []*ir.Struct, enums []*ir.Enum, funcs []*ir.Func) {
	for _, st := range structs {
		if st.RustPath != "" {
			continue
		}
		e.line("")
		derive := "Clone"
		if st.Small || st.CopyGeneric {
			derive += ", Copy"
		}
		if e.splitDisposable(st) {
			e.sharedStructDeclaration(st, derive)
			e.sharedStructStorage(st)
			continue
		}
		if ir.IsCloneable(st) {
			e.line("#[derive(%s)]", derive)
		}
		e.line("%sstruct %s%s {", visibility(st.Vis), e.declarationName(st), e.genericParams(st.TypeParams))
		e.ind++
		for _, f := range st.Fields {
			e.line("%s%s: %s,", visibility(f.Vis), ident(f.Name), e.fieldType(st, f))
		}
		e.ind--
		e.line("}")
		e.sharedStructStorage(st)
	}
	for _, en := range enums {
		e.enum(en, funcs)
	}
	for _, st := range structs {
		if st.RustPath != "" {
			continue
		}
		var methods []*ir.Func
		for _, f := range funcs {
			if f.Owner == st && !f.Extension {
				methods = append(methods, f)
			}
		}
		fieldsPresent := e.fieldsPresent[st]
		if len(methods) == 0 && fieldsPresent == "" {
			continue
		}
		e.line("")
		e.line("impl%s %s {", e.genericParams(st.TypeParams), e.structType(st))
		e.ind++
		for i, f := range methods {
			if i > 0 {
				e.line("")
			}
			e.fn(f)
		}
		if fieldsPresent != "" {
			if len(methods) > 0 {
				e.line("")
			}
			e.line("pub(crate) fn %s(&self) -> bool { %s }", fieldsPresent, e.completeFields(st, "self"))
		}
		e.ind--
		e.line("}")
	}
	for _, iface := range e.allInterfaces {
		for _, owner := range iface.Implementors {
			home := iface.Module
			if d, ok := owner.(ir.Declaration); ok {
				home = d.DeclModule()
			}
			if home == e.current {
				e.traitImpl(owner, iface, funcs)
			}
		}
	}
	for _, st := range structs {
		e.traitProtocols(st, funcs)
	}
	for _, en := range enums {
		e.traitProtocols(en, funcs)
	}
	for _, f := range funcs {
		if f.Extension {
			e.extension(f)
		}
	}
	for _, f := range funcs {
		if _, inline := f.Bridge.(*adapter.Call); inline {
			continue
		}
		if f.Owner == nil {
			e.line("")
			e.fn(f)
		}
	}
}

type emitter struct {
	usesCallbackClone  bool
	cloneCallbacks     map[*ir.Function]string
	rustFunctionValues bool
	rustCalls          []CallSite
	usesAsyncBridge    bool
	syncCallbacks      bool
	localFutures       map[*ir.Func]bool
	usesAwaitable      bool
	usesText           bool
	usesErasedUTF      bool
	textModule         string
	immutableSlots     map[*ir.Var]bool
	usesYield          bool
	generatorSink      string
	checkedClones      map[*ir.Func]*ir.Func
	sharedTypes        map[ir.Type]bool
	sharedStructs      map[*ir.Struct]bool
	sharedParams       map[*ir.TypeParam]bool
	sharedCalls        []*ir.Func
	disposableViews    map[ir.Expr]string
	sharedTuples       map[int]bool
	sharedNames        map[*ir.Struct][4]string
	usesRefs           bool
	sharedLocks        []sharedGuard
	usesTasks          bool
	borrowedTaskWait   bool
	taskRuntime        string
	async              bool
	sb                 *strings.Builder
	ind                int
	receiver           *ir.Var
	stringType         string
	vectorType         string
	names              map[string]bool
	freshSerial        int
	usesError          bool
	optionType         string
	errorType          string
	errorTrait         string
	errorBasic         string
	errorInterface     *ir.Interface
	usesErrorRaise     bool
	some, none         string
	root, current      *ir.Module
	modules            map[*ir.Module]string
	aliases            map[ir.Declaration]string
	enumHelpers        map[*ir.Enum]*enumHelpers
	switchLabels       map[*ir.Switch]string
	loopLabels         []string
	usesSwitch         bool
	usesRuntime        bool
	usesStdi           bool
	targetLabels       map[string]bool
	usesRaise          bool
	usesRescue         bool
	usesDefer          bool
	usesDelayed        bool
	usesResult         bool
	usesChecked        bool
	declNames          map[ir.Declaration]string
	blockNames         map[string]string
	runtime            string
	checked            string
	deferredOrigin     string
	deferOwnedViews    map[*ir.Var]bool
	catches            []*catchBoundary
	returning          *ir.Func
	hoisted            map[*ir.Var]bool
	loopVars           map[*ir.Var]bool
	deferTargets       map[string]bool
	plainDeferSites    map[*ir.Defer]bool
	deferActions       map[*ir.Defer]*deferAction
	activeDefers       map[string]bool
	deferAlias         map[string]string
	captureNames       map[*ir.Var]string
	storageNames       map[*ir.Var]string
	captureOwned       map[*ir.Var]bool
	structNames        map[*ir.Struct]string
	movableFields      map[*ir.Struct]map[string]bool
	fieldsPresent      map[*ir.Struct]string
	interfaceClones    map[*ir.Interface]string
	interfaceViews     map[*ir.Interface][2]string
	allInterfaces      []*ir.Interface
	protocolNames      map[*ir.Func]string
	extensions         map[*ir.Func]string
	iteratorRuntime    string
	usesIterator       bool
	inTraitImpl        bool
	tmp                int
	tupleTemp          int
}

func (e *emitter) line(f string, a ...any) {
	if f != "" {
		e.sb.WriteString(strings.Repeat("    ", e.ind))
		fmt.Fprintf(e.sb, f, a...)
	}
	e.sb.WriteByte('\n')
}

// scan detecta el soporte necesario y reserva nombres antes de crear temporales.
func (e *emitter) scan(p *ir.Program) {
	for _, m := range p.Modules {
		for _, imp := range m.Imports {
			e.names[imp.Name] = true
		}
	}
	seen := map[ir.Type]bool{}
	e.sharedTypes = seen
	e.enumHelpers = map[*ir.Enum]*enumHelpers{}
	e.switchLabels = map[*ir.Switch]string{}
	var takenFields []*ir.FieldRef
	if len(p.Enums) > 0 {
		e.usesError = true
	}
	var typ func(ir.Type)
	typ = func(t ir.Type) {
		if t == ir.UTF {
			e.usesErasedUTF = true
		}
		if ir.IsText(t) && t != ir.String || t == ir.TextRunes {
			e.usesText = true
		}
		if t == nil || seen[t] {
			return
		}
		seen[t] = true
		if ir.IsError(t) {
			e.usesError = true
		}
		switch t := t.(type) {
		case *ir.Function:
			typ(t.Ret)
			for _, p := range t.Params {
				typ(p.Type)
			}
		case *ir.Interface:
			e.names[t.Name] = true
			for _, f := range t.Methods {
				e.names[f.Name] = true
				typ(f.Ret)
				for _, p := range f.Params {
					typ(p.Type)
				}
			}
		case *ir.Union:
			e.names[t.Name] = true
			for _, m := range t.Members {
				typ(m.Type)
			}
		case *ir.Ref:
			e.usesRefs, e.usesRuntime = true, true
			typ(t.Elem)
		case *ir.Yield:
			e.usesYield, e.usesTasks, e.usesRuntime, e.usesRaise, e.usesError = true, true, true, true, true
			typ(t.Elem)
		case *ir.Async:
			e.usesTasks, e.usesRuntime, e.usesRaise, e.usesError = true, true, true, true
			typ(t.Elem)
		case *ir.Iterator:
			e.usesIterator = true
			typ(t.Elem)
		case *ir.TypeParam:
			e.names[t.Name] = true
			for _, b := range t.Constraints {
				if ir.IsError(b.Interface) {
					typ(b.Interface)
				}
				if b.Name == "Iterator" || b.Name == "Iterable" {
					e.usesIterator = true
					typ(b.Elem)
				}
			}
		case *ir.Result:
			e.usesError, e.usesResult = true, true
			typ(t.Elem)
		case *ir.Optional:
			typ(t.Elem)
		case *ir.Group:
			if len(t.Types) > 1 {
				e.sharedTuples[len(t.Types)] = true
			}
			for _, t := range t.Types {
				typ(t)
			}
		case *ir.Tuple:
			e.sharedTuples[len(t.Elems)] = true
			for _, elem := range t.Elems {
				typ(elem)
			}
		case *ir.Array:
			typ(t.Elem)
			typ(t.Len)
		case *ir.Struct:
			for _, arg := range t.Args {
				typ(arg)
			}
			for _, field := range t.Fields {
				typ(field.Type)
			}
		}
	}
	variable := func(v *ir.Var) {
		if v != nil {
			e.names[v.Name] = true
			typ(v.Type)
		}
	}
	var stmt func(ir.Stmt)
	var expr func(ir.Expr)
	expr = func(x ir.Expr) {
		if x == nil {
			return
		}
		typ(x.Type())
		switch x := x.(type) {
		case *ir.RefNew:
			expr(x.X)
		case *ir.SharedAccess:
			expr(x.Key)
		case *ir.Lock:
			for _, access := range x.Accesses {
				expr(access)
			}
			stmt(x.Body)
		case *ir.Generator:
			for _, capture := range x.Captures {
				variable(capture)
			}
			stmt(x.Body)
		case *ir.Task:
			for _, v := range x.Captures {
				variable(v)
			}
			stmt(x.Body)
		case *ir.TaskJoin:
			e.borrowedTaskWait = e.borrowedTaskWait || x.Borrowed && !x.Repeat
			expr(x.X)
		case *ir.TaskCombine:
			expr(x.X)
		case *ir.Stringify:
			expr(x.X)
		case *ir.UnionTest:
			expr(x.X)
			expr(x.Value)
		case *ir.NumberWiden:
			expr(x.X)
		case *ir.ResultOpen:
			expr(x.X)
		case *ir.NumberLookup:
			e.usesError = true
			expr(x.X)
		case *ir.UnionLookup:
			e.usesError = true
			expr(x.X)
		case *ir.UnionValue:
			expr(x.X)
		case *ir.UnionConvert:
			expr(x.X)
		case *ir.InterfaceValue:
			typ(x.Interface)
			expr(x.X)
		case *ir.IteratorValue:
			expr(x.X)
		case *ir.Raise:
			e.usesRuntime = true
			e.usesRaise = true
			e.usesErrorRaise = e.usesErrorRaise || ir.IsError(x.X.Type())
			expr(x.X)
		case *ir.Checked:
			e.usesRuntime = true
			e.usesChecked = true
			e.usesError = true
			stmt(x.Body)
		case *ir.OptionalField:
			expr(x.X)
		case *ir.OptionalCall:
			expr(x.X)
			variable(x.Bind)
			expr(x.Body)
		case *ir.MutableTemp:
			expr(x.X)
		case *ir.GroupViews:
			expr(x.Call)
		case *ir.ViewValue:
			expr(x.X)
		case *ir.ViewBlock:
			expr(x.X)
		case *ir.BlockExpr:
			stmt(x.Body)
		case *ir.GroupValue:
			for _, v := range x.Elems {
				expr(v)
			}
		case *ir.EnumLookup:
			expr(x.X)
		case *ir.ReadLine:
			e.usesStdi, e.usesRuntime, e.usesRaise = true, true, true
		case *ir.EnumData:
			expr(x.X)
		case *ir.Switch:
			e.usesSwitch = true
			if x.Rescue != nil {
				e.usesRuntime = true
				e.usesRescue = true
				e.usesError = true
				variable(x.Rescue.Error)
				stmt(x.Rescue.Body)
			}
			expr(x.Subject)
			for _, b := range x.Branches {
				for _, k := range b.Keys {
					expr(k)
				}
				stmt(b.Body)
			}
		case *ir.ArrayNew:
			typ(x.T)
			expr(x.Cap)
			expr(x.Len)
			expr(x.Fill)
		case *ir.ArrayCall:
			typ(x.T)
			expr(x.X)
			switch x.Name {
			case "pushAt", "pop", "popStart", "popAt", "swap":
				e.usesRuntime = true
			case "copyFrom":
				if !ir.IsFixedArray(x.Args[0].Type()) {
					e.usesRuntime = true
				}
			}
			for _, arg := range x.Args {
				expr(arg)
			}
		case *ir.IterableCall:
			typ(x.T)
			typ(x.Elem)
			expr(x.X)
			expr(x.Arg)
		case *ir.ArrayLit:
			for _, elem := range x.Elems {
				expr(elem)
			}
		case *ir.Slice:
			if ir.IsText(x.Type()) {
				e.usesText = true
			}
			e.usesRuntime = true
			expr(x.X)
			expr(x.Lo)
			expr(x.Hi)
		case *ir.StringCall:
			e.usesText = true
			if x.Name == "fromBytes" {
				e.usesError = true
			}
			if x.Name == "pop" {
				e.usesRuntime = true
			}
			expr(x.X)
			for _, a := range x.Args {
				expr(a)
			}
		case *ir.ConstantRef:
			if x.Decl.Value != nil {
				expr(x.Decl.Value)
			}
		case *ir.Index:
			e.usesRuntime = true
			expr(x.X)
			expr(x.At)
		case *ir.Len:
			expr(x.X)
		case *ir.Push:
			expr(x.X)
			expr(x.Value)
		case *ir.FieldRef:
			if x.Take {
				takenFields = append(takenFields, x)
			}
			if x.NeedsSlot {
				st := structBase(x.X.Type().(*ir.Struct))
				if e.movableFields[st] == nil {
					e.movableFields[st] = map[string]bool{}
				}
				e.movableFields[st][x.Field.Name] = true
			}
			expr(x.X)
		case *ir.StructLit:
			for _, field := range x.Fields {
				expr(field.Value)
			}
		case *ir.VarRef:
			variable(x.Var)
		case *ir.Interp:
			for _, part := range x.Parts {
				expr(part.Expr)
			}
		case *ir.Binary:
			if ir.IsInt(x.T) && !isCmp(x.Op) {
				e.usesRuntime = true
			}
			expr(x.X)
			expr(x.Y)
		case *ir.Unary:
			if x.Op == "-" && ir.IsInt(x.Type()) {
				e.usesRuntime = true
			}
			expr(x.X)
		case *ir.Arrow:
			e.usesAwaitable = e.usesAwaitable || x.Awaitable
			for _, p := range x.Func.Params {
				variable(p)
			}
			stmt(x.Func.Body)
		case *ir.FuncRef:
			e.usesAwaitable = e.usesAwaitable || x.Awaitable
			e.sharedCalls = append(e.sharedCalls, x.Func)
			typ(x.Func.Owner)
			for _, arg := range x.Func.TypeArgs {
				typ(arg)
			}
			typ(x.T)
		case *ir.Invoke:
			if x.Checked {
				e.usesChecked, e.usesRuntime = true, true
			}
			expr(x.Fun)
			for _, a := range x.Args {
				expr(a)
			}
		case *ir.Coalesce:
			expr(x.X)
			expr(x.Y)
		case *ir.Call:
			if spec, ok := x.Func.Bridge.(*adapter.Call); ok {
				e.usesAsyncBridge = e.usesAsyncBridge || spec.Async
				for _, arg := range x.Args {
					e.rustFunctionValues = e.rustFunctionValues || arg.Type().Kind() == ir.KFunction
				}
			}
			for _, input := range x.Prepare {
				variable(input.Binding.Var)
				expr(input.Binding.Value)
			}
			e.sharedCalls = append(e.sharedCalls, x.Func)
			typ(x.Func.Owner)
			for _, arg := range x.Func.TypeArgs {
				typ(arg)
			}
			if ir.FuncWaits(x.Func) {
				e.usesTasks, e.usesRuntime, e.usesRaise, e.usesError = true, true, true, true
			}
			if x.Checked && !checkedInterfaceDispatch(x.Func) {
				if e.checkedClones == nil {
					e.checkedClones = map[*ir.Func]*ir.Func{}
				}
				base := baseFunc(x.Func)
				e.checkedClones[base] = base
			}
			expr(x.Receiver)
			for _, arg := range x.Args {
				expr(arg)
			}
		case *ir.Cond:
			expr(x.C)
			expr(x.A)
			expr(x.B)
		case *ir.Transfer:
			expr(x.X)
		case *ir.Clone:
			e.usesCallbackClone = e.usesCallbackClone || x.Type().Kind() == ir.KFunction
			expr(x.X)
		case *ir.Some:
			expr(x.X)
		case *ir.Unwrap:
			e.usesRuntime = true
			expr(x.X)
		case *ir.OptionalTruth:
			expr(x.X)
		case *ir.AlwaysTrue:
			expr(x.X)
		case *ir.ChoiceTruth:
			expr(x.X)
		case *ir.HasValue:
			expr(x.X)
		case *ir.ErrorValue:
			expr(x.Msg)
		case *ir.VariadicArgs:
			for _, binding := range x.Prepare {
				variable(binding.Var)
				expr(binding.Value)
			}
			typ(x.T)
			for _, elem := range x.Elems {
				expr(elem)
			}
		case *ir.TupleValue:
			for _, elem := range x.Elems {
				expr(elem)
			}
		}
	}
	stmt = func(s ir.Stmt) {
		switch s := s.(type) {
		case *ir.YieldStmt:
			expr(s.Value)
		case *ir.Defer:
			for _, input := range s.Inputs {
				variable(input.Var)
				expr(input.Value)
			}
			if !e.plainDeferSites[s] {
				e.usesRuntime = true
				e.usesDefer = true
			}
			e.deferTargets[s.Target] = true
			for _, v := range s.Captures {
				variable(v)
			}
			stmt(s.Body)
		case *ir.Sequence:
			for _, child := range s.Stmts {
				stmt(child)
			}
		case *ir.Switch:
			expr(s)
		case *ir.Block:
			for _, action := range plainDeferActions(s, []string{s.Label}) {
				e.plainDeferSites[action] = true
			}
			if s.Rescue != nil {
				e.usesRuntime = true
				e.usesRescue = true
				e.usesError = true
				variable(s.Rescue.Error)
				stmt(s.Rescue.Body)
			}
			for _, child := range s.Stmts {
				stmt(child)
			}
		case *ir.SharedAssign:
			expr(s.Target)
			expr(s.Value)
		case *ir.Let:
			variable(s.Var)
			if s.Var.Delayed && s.Var.Name != "_" {
				e.usesDelayed, e.usesRuntime = true, true
			}
			expr(s.Value)
		case *ir.Assign:
			if s.Op != "=" && ir.IsInt(s.Var.Type) {
				e.usesRuntime = true
			}
			variable(s.Var)
			expr(s.Value)
		case *ir.IndexAssign:
			if ir.IsText(s.Target.X.Type()) {
				e.usesText = true
			}
			expr(s.Target)
			expr(s.Value)
		case *ir.FieldAssign:
			if s.Op != "=" && ir.IsInt(s.Target.Type()) {
				e.usesRuntime = true
			}
			expr(s.Target)
			expr(s.Value)
		case *ir.Destructure:
			for _, v := range s.Vars {
				variable(v)
			}
			expr(s.Value)
		case *ir.ExprStmt:
			expr(s.X)
		case *ir.Return:
			if s.Label != "" {
				e.targetLabels[s.Label] = true
			}
			expr(s.Value)
		case *ir.If:
			expr(s.Cond)
			stmt(s.Then)
			if s.Else != nil {
				stmt(s.Else)
			}
		case *ir.Loop:
			e.loopVars[s.Var] = true
			if s.Key != nil {
				e.loopVars[s.Key] = true
			}
			e.names[s.Label] = true
			variable(s.Var)
			variable(s.Key)
			expr(s.Iter)
			expr(s.Cond)
			expr(s.Lo)
			expr(s.Hi)
			stmt(s.Body)
		case *ir.Break:
			if s.Label != "" {
				e.targetLabels[s.Label] = true
			}
		case *ir.Continue:
			if s.Label != "" {
				e.targetLabels[s.Label] = true
			}
		case *ir.Print:
			expr(s.Arg)
		}
	}
	for _, i := range p.Interfaces {
		if i != e.errorInterface || len(i.Implementors) != 0 {
			typ(i)
		}
	}
	for _, u := range p.Unions {
		typ(u)
	}
	for _, en := range p.Enums {
		e.names[en.Name] = true
		typ(en.ValueType)
		for _, ec := range en.Cases {
			e.names[ec.Name] = true
			expr(ec.Value)
		}
	}
	for _, st := range p.Structs {
		e.names[st.Name] = true
		typ(st)
	}
	funcs := append([]*ir.Func(nil), p.Funcs...)
	for _, m := range p.Modules {
		funcs = append(funcs, m.Defaults...)
	}
	for _, f := range funcs {
		if _, inline := f.Bridge.(*adapter.Call); inline {
			continue
		}
		if f.Bridge != nil && f.Bridge.Waits() {
			e.usesAsyncBridge = true
			e.usesTasks, e.usesRuntime, e.usesRaise, e.usesError = true, true, true, true
		}
		for _, p := range f.TypeParams {
			typ(p)
		}
		e.names[f.Name] = true
		variable(f.Receiver)
		typ(f.Ret)
		for _, param := range f.Params {
			variable(param)
		}
		stmt(f.Body)
	}
	for _, field := range takenFields {
		if e.movableField(field.X.Type(), field.Field) {
			markFieldOwnerMutable(field.X)
		}
	}
}

func (e *emitter) fresh(prefix ...string) string {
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

// ---- tipos y nombres ----

func (e *emitter) rustType(t ir.Type, param bool) string {
	if r, ok := t.(*ir.Ref); ok {
		prefix := ""
		if param {
			prefix = "&"
		}
		return prefix + "crate::zr_rt::Shared<" + e.rustType(r.Elem, false) + ">"
	}
	if f, ok := t.(*ir.Function); ok {
		return e.functionObjectType(f, false)
	}
	if t == ir.Void || t == ir.Never {
		return "()"
	}
	if a, ok := t.(*ir.Array); ok {
		if a.Len != nil {
			code := "[" + e.rustType(a.Elem, false) + "; " + e.rustType(a.Len, false) + "]"
			if param {
				return "&" + code
			}
			return code
		}
		if param {
			return "&[" + e.rustType(a.Elem, false) + "]"
		}
		return e.vectorType + "<" + e.rustType(a.Elem, false) + ">"
	}
	if p, ok := t.(*ir.TypeParam); ok && p.Numeric {
		return ident(p.Name)
	}
	if unit, ok := t.(*ir.TextUnitType); ok {
		return "<" + e.rustType(unit.Text, false) + " as crate::" + e.textModule + "::Source>::Unit"
	}
	if t == ir.TextRunes {
		return "crate::" + e.textModule + "::Runes<'_>"
	}
	if t == ir.Utf16 || t == ir.Utf32 {
		name := "Utf16"
		if t == ir.Utf32 {
			name = "Utf32"
		}
		if param {
			return "&" + wideTextUnits(t)
		}
		return "crate::" + e.textModule + "::" + name
	}
	if t == ir.Rune {
		return "char"
	}
	if t == ir.String {
		if param {
			return "&str" // parámetro sin marca = préstamo = vista
		}
		return e.stringType
	}
	if u, ok := t.(*ir.Union); ok {
		if param && !ir.IsCopy(u) {
			return "&" + e.declarationName(u)
		}
		return e.declarationName(u)
	}
	if t == ir.UTF {
		if param {
			return "crate::" + e.textModule + "::UtfView<'_>"
		}
		return "crate::" + e.textModule + "::UtfValue"
	}
	if ir.IsError(t) && !param {
		return e.errorName()
	}
	if i, ok := t.(*ir.Interface); ok {
		if param {
			return "&dyn " + e.declarationName(i)
		}
		return "::std::boxed::Box<dyn " + e.declarationName(i) + ">"
	}
	if en, ok := t.(*ir.Enum); ok {
		return e.declarationName(en)
	}
	if st, ok := t.(*ir.Struct); ok {
		if param {
			return "&" + e.structType(st)
		}
		return e.structType(st)
	}
	if param && !ir.IsCopy(t) {
		return "&" + e.rustType(t, false)
	}
	switch t := t.(type) {
	case *ir.Yield:
		return e.cursorType(t.Elem, "'static")
	case *ir.Async:
		return "crate::zr_rt::Task<" + e.rustType(t.Elem, false) + ">"
	case *ir.Iterator:
		n := "Iterator"
		if t.Iterable {
			n = "Iterable"
		} else if t.Traversal {
			n = "Traversal"
		}
		return "crate::" + e.iteratorRuntime + n + "<" + e.rustType(t.Elem, false) + ">"
	case *ir.Result:
		return "::std::result::Result<" + e.rustType(t.Elem, false) + ", " + e.errorName() + ">"
	case *ir.Optional:
		return e.optionType + "<" + e.rustType(t.Elem, false) + ">"
	case *ir.Group:
		var elems []string
		for _, t := range t.Types {
			elems = append(elems, e.rustType(t, false))
		}
		return tupleCode(elems)
	case *ir.Tuple:
		var elems []string
		for _, elem := range t.Elems {
			elems = append(elems, e.rustType(elem, false))
		}
		return "(" + strings.Join(elems, ", ") + ")"
	}
	return t.String()
}

func (e *emitter) cursorType(elem ir.Type, lifetime string) string {
	return "crate::zr_rt::Yield<" + lifetime + ", " + e.rustType(elem, false) + ">"
}

func (e *emitter) localType(t ir.Type) string {
	if ir.ContainsRustType(t) {
		return "_"
	}
	if elem := ir.LazyCursorElem(t); elem != nil {
		return e.cursorType(elem, "'_")
	}
	return e.rustType(t, false)
}

func (e *emitter) paramType(v *ir.Var) string {
	if v.Variadic {
		a, ok := v.Type.(*ir.Array)
		if ok {
			elem := e.variadicElementType(a.Elem, v.VariadicMode)
			if v.VariadicGeneric && v.VariadicMode != "*" {
				elem = "&" + e.rustType(a.Elem, false)
			}
			prefix := "&"
			if v.VariadicMode == "&" {
				prefix = "&mut "
			}
			return prefix + "[" + elem + "]"
		}
	}
	if elem := ir.LazyCursorElem(v.Type); elem != nil && v.Mode != "*" {
		if v.Mode == "&" {
			return "&mut " + e.cursorType(elem, "'_")
		}
		return "&" + e.cursorType(elem, "'_")
	}
	if _, ok := v.Type.(*ir.Function); ok {
		return e.functionParamType(v, false)
	}
	if i, ok := v.Type.(*ir.Interface); ok && i != ir.UTF && v.Mode == "&" {
		return "&mut dyn " + e.declarationName(i)
	}
	if ir.IsOwned(v.Type) || v.Type.Kind() == ir.KStruct {
		switch v.Mode {
		case "*":
			return e.rustType(v.Type, false)
		case "&":
			return "&mut " + e.rustType(v.Type, false)
		}
	}
	return e.rustType(v.Type, true)
}

func (e *emitter) varName(v *ir.Var) string {
	if name, ok := e.captureNames[v]; ok {
		return name
	}
	if n := e.storageNames[v]; n != "" {
		if e.immutableSlots[v] {
			return "(*" + n + ".get().unwrap())"
		}
		return "(*" + n + ")"
	}
	if v == e.receiver {
		return "self"
	}
	return ident(v.Name)
}

var rustKeywords = map[string]bool{}

func init() {
	for _, k := range strings.Fields(`as break const continue crate else enum extern false fn for
		if impl in let loop match mod move mut pub ref return self Self static struct super trait
		true type unsafe use where while async await dyn abstract become box do final macro
		override priv typeof unsized virtual yield try gen`) {
		rustKeywords[k] = true
	}
}

func ident(name string) string {
	switch name {
	case "self", "Self", "super", "crate":
		return name + "_"
	}
	if rustKeywords[name] {
		return "r#" + name
	}
	return name
}

func quote(s string) string {
	var b strings.Builder
	b.WriteByte('"')
	for _, r := range s {
		switch r {
		case '\\':
			b.WriteString(`\\`)
		case '"':
			b.WriteString(`\"`)
		case '\n':
			b.WriteString(`\n`)
		case '\t':
			b.WriteString(`\t`)
		case '\r':
			b.WriteString(`\r`)
		case 0:
			b.WriteString(`\0`)
		default:
			if r < 0x20 {
				fmt.Fprintf(&b, `\u{%x}`, r)
			} else {
				b.WriteRune(r)
			}
		}
	}
	b.WriteByte('"')
	return b.String()
}

// fmtLit escapa texto para un string de formato (llaves dobles).
func fmtLit(s string) string {
	q := quote(s)
	q = q[1 : len(q)-1]
	q = strings.ReplaceAll(q, "{", "{{")
	return strings.ReplaceAll(q, "}", "}}")
}

// ---- funciones y statements ----

func (e *emitter) fn(f *ir.Func) {
	e.emitFunction(f, "")
	if clone := e.checkedClones[f]; clone != nil {
		e.line("")
		e.emitFunction(clone, clone.Params[len(clone.Params)-1].Name)
	}
}
func (e *emitter) emitFunction(f *ir.Func, checked string) {
	priorReturning := e.returning
	e.returning = f
	defer func() { e.returning = priorReturning }()
	priorChecked, priorDeferred := e.checked, e.deferredOrigin
	e.checked, e.deferredOrigin = checked, ""
	defer func() { e.checked, e.deferredOrigin = priorChecked, priorDeferred }()
	priorAsync := e.async
	e.async = ir.FuncWaits(f)
	defer func() { e.async = priorAsync }()
	e.receiver = f.Receiver
	defer func() { e.receiver = nil }()
	if f.Name == "main" && f.Owner == nil && f.Module == e.root && e.usesRuntime {
		if e.usesTasks {
			call := "zr_main();"
			if ir.FuncWaits(f) {
				call = "zr_main().await;"
			}
			e.line("fn main() { zr_rt::run_tasks(async { %s }) }", call)
		} else {
			e.line("fn main() { zr_rt::run(zr_main) }")
		}
		e.line("")
	}
	e.line("%s {", e.fnSignature(f))
	if e.usesCallbackClone {
		e.declareCloneCallbacks(f)
	}
	if e.usesChecked {
		e.ind++
		origin := "crate::zr_rt::arrow_origin()"
		if checked != "" {
			origin = "Some(" + checked + ")"
		}
		originValue := e.fresh("call_origin")
		e.line("let %s = %s;", originValue, origin)
		e.deferredOrigin = originValue
		e.line("let %s = crate::zr_rt::Origin::enter(%s);", e.fresh("origin"), originValue)
		e.ind--
	}
	if f.Bridge != nil {
		e.ind++
		if f.Bridge.Waits() {
			e.line("crate::zr_rt::poll_rust(async move {")
			e.ind++
		}
		e.runtimeLines(f.Bridge.(adapter.Wrapper).RustBody(e.errorName()))
		if f.Bridge.Waits() {
			e.ind--
			e.line("}).await")
		}
		e.ind--
	} else {
		for _, v := range append(append([]*ir.Var{}, f.Params...), f.Receiver) {
			if v != nil && v.DeferredTake {
				name := e.varName(v)
				slot := e.fresh("live")
				if e.storageNames == nil {
					e.storageNames = map[*ir.Var]string{}
				}
				e.storageNames[v] = slot
				defer delete(e.storageNames, v)
				e.line("    let mut %s = crate::zr_rt::Live(::std::option::Option::Some(%s));", slot, name)
			}
		}
		e.stmts(f.Body)
	}
	e.line("}")
}

func (e *emitter) stmts(b *ir.Block) {
	e.ind++
	e.rescueValue(b, ir.Void, "")
	e.ind--
}

func (e *emitter) stmt(s ir.Stmt) {
	switch s := s.(type) {
	case *ir.YieldStmt:
		e.line("%s.emit(%s).await;", e.generatorSink, e.expr(s.Value, owned))
	case *ir.Sequence:
		for _, s := range s.Stmts {
			e.stmt(s)
		}
	case *ir.Switch:
		e.emitSwitch(s)
		if s.T != ir.Void {
			e.line(";")
		}
	case *ir.Defer:
		e.emitDefer(s)
	case *ir.SharedAssign:
		e.withShared(s.Target, func() {
			e.line("%s %s %s;", e.sharedPlace(s.Target, true), s.Op, e.expr(s.Value, owned))
		})
	case *ir.Let:
		if s.Value == nil {
			if n := e.storageNames[s.Var]; n != "" && !e.hoisted[s.Var] {
				typ := e.localType(s.Var.Type)
				if f, ok := s.Var.Type.(*ir.Function); ok {
					typ = e.localFunctionType(s.Var, f)
				}
				e.line("let mut %s: crate::zr_rt::Live<%s> = crate::zr_rt::Live(::std::option::Option::None);", n, typ)
			}
			return
		}
		if s.Var.Name == "_" && ir.LazyCursorElem(s.Var.Type) != nil {
			e.line("::std::mem::drop(%s);", e.expr(s.Value, owned))
			return
		}
		if s.Var.IsView {
			value := e.localView(s.Var, s.Value)
			if n := e.storageNames[s.Var]; n != "" {
				if e.deferOwnedViews[s.Var] {
					value = e.textOwned(value, s.Var.Type)
				}
				e.line("%s.0 = ::std::option::Option::Some(%s);", n, value)
				return
			}
			mut := ""
			if s.Var.Reassigned {
				mut = "mut "
			}
			annotation := ""
			if s.Var.InitiallyOwned {
				annotation = ": " + e.viewType(s.Var.Type, "'_", true)
			}
			e.line("let %s%s%s = %s;", mut, ident(s.Var.Name), annotation, value)
			return
		}
		if n := e.storageNames[s.Var]; n != "" {
			if e.immutableSlots[s.Var] {
				e.line("assert!(%s.set(%s).is_ok());", n, e.expr(s.Value, owned))
			} else {
				e.line("%s.0 = ::std::option::Option::Some(%s);", n, e.expr(s.Value, owned))
			}
			return
		}
		mut := ""
		if s.Var.Reassigned {
			mut = "mut "
		}
		typ := e.localType(s.Var.Type)
		if f, ok := s.Var.Type.(*ir.Function); ok {
			typ = e.localFunctionType(s.Var, f)
		}
		e.line("let %s%s: %s = %s;", mut, ident(s.Var.Name), typ, e.expr(s.Value, owned))
	case *ir.Assign:
		if s.Var.IsView {
			value := e.localView(s.Var, s.Value)
			if s.Var.Type != ir.String && !s.Var.MixedView && !s.Var.MutableView {
				value = e.argument(s.Value, &ir.Var{Type: s.Var.Type})
			}
			if n := e.storageNames[s.Var]; n != "" && e.captureNames[s.Var] == "" {
				if e.deferOwnedViews[s.Var] {
					value = e.textOwned(value, s.Var.Type)
				}
				e.line("%s.0 = ::std::option::Option::Some(%s);", n, value)
			} else {
				e.line("%s %s %s;", e.varName(s.Var), s.Op, value)
			}
			return
		}
		if s.Protocol != nil {
			e.protocolAssign(&ir.VarRef{Var: s.Var}, s.Protocol, s.Value)
			return
		}
		if n := e.storageNames[s.Var]; n != "" && e.captureNames[s.Var] == "" && s.Op == "=" {
			e.line("%s.0 = ::std::option::Option::Some(%s);", n, e.expr(s.Value, owned))
			return
		}
		c := owned
		if s.Op == "+=" && s.Var.Type == ir.String {
			c = view
		}
		target := e.varName(s.Var)
		if s.Var == e.receiver && s.Var.Mode == "&" {
			target = "(*self)"
		}
		e.line("%s %s %s;", target, s.Op, e.expr(s.Value, c))
	case *ir.Destructure:
		e.destructure(s)
	case *ir.IndexAssign:
		if a := sharedBase(s.Target); a != nil {
			if _, held := e.sharedHeld(a); !held {
				e.withShared(a, func() { e.stmt(s) })
				return
			}
		}
		if s.Protocol != nil {
			e.protocolAssign(s.Target, s.Protocol, s.Value)
			return
		}
		e.indexedAssign(s.Target, s.Op, s.Value)
	case *ir.FieldAssign:
		if a := sharedBase(s.Target); a != nil {
			if _, held := e.sharedHeld(a); !held {
				e.withShared(a, func() { e.stmt(s) })
				return
			}
		}
		if s.Protocol != nil {
			e.protocolAssign(s.Target, s.Protocol, s.Value)
			return
		}
		if s.Op == "=" && e.movableField(s.Target.X.Type(), s.Target.Field) {
			code, base := e.placeCode(s.Target.X)
			value := e.fieldValue(s.Target.X.Type(), s.Target.Field, e.storedFunction(s.Value, s.Target.Field))
			rhs := e.temp()
			e.line("{ let %s = %s; %s%s.%s = %s; }", rhs, value, code, base, ident(s.Target.Field.Name), rhs)
			return
		}
		if indexedPlace(s.Target) {
			e.indexedAssign(s.Target, s.Op, s.Value)
			return
		}
		c := owned
		if s.Op == "+=" && s.Target.Type() == ir.String {
			c = view
		}
		if _, ok := s.Target.Type().(*ir.Function); ok && s.Op == "=" {
			e.line("%s = %s;", e.place(s.Target), e.storedFunction(s.Value, s.Target.Field))
		} else {
			e.line("%s %s %s;", e.place(s.Target), s.Op, e.expr(s.Value, c))
		}
	case *ir.ExprStmt:
		if call, ok := s.X.(*ir.Call); ok && call.Func.ReturnBorrow != nil && call.Func.ReturnBorrow.Mutable {
			e.line("%s;", e.expr(call, discarded))
		} else if s.X.Type().Kind() == ir.KResult {
			e.line("let _ = %s;", e.expr(s.X, natural))
		} else {
			e.line("%s;", e.expr(s.X, natural))
		}
	case *ir.Return:
		e.exit("return", s.Label, s.Value, s.Borrow)
	case *ir.If:
		e.ifChain(s, "")
	case *ir.Loop:
		if e.deferTargets[s.Label] && !e.activeDefers[s.Label] {
			e.line("{")
			e.ind++
			e.deferredScope(s, []string{s.Label}, nil, ir.Void, false, func() { e.stmt(s) })
			e.ind--
			e.line("}")
			return
		}
		lbl := ""
		loopLabel := s.Label
		if loopLabel == "" && (e.usesSwitch || e.usesRescue || e.usesChecked) {
			loopLabel = e.fresh("blk")
		}
		if loopLabel != "" {
			lbl = e.label(loopLabel) + ": "
		}
		done := e.localLabel(loopLabel)
		defer done()
		e.loopLabels = append(e.loopLabels, loopLabel)
		defer func() { e.loopLabels = e.loopLabels[:len(e.loopLabels)-1] }()
		switch s.Kind {
		case ir.LoopInfinite:
			e.line("%sloop {", lbl)
		case ir.LoopWhile:
			e.line("%swhile %s {", lbl, e.expr(s.Cond, natural))
		case ir.LoopIterator:
			if ir.LazyCursorElem(s.Iter.Type()) != nil {
				e.yieldLoop(s, lbl)
				return
			}
			code := e.expr(s.Iter, owned)
			if it, ok := s.Iter.Type().(*ir.Iterator); ok && it.Iterable {
				code = "crate::" + e.iteratorRuntime + "IterableTrait::zr_iterator(" + e.expr(s.Iter, view) + ")"
			}
			if tp, ok := s.Iter.Type().(*ir.TypeParam); ok && tp.Has("Iterable") {
				code = "crate::" + e.iteratorRuntime + "IterableTrait::zr_iterator(&(" + code + "))"
			}
			if s.Key == nil {
				e.line("%sfor %s in %s {", lbl, ident(s.Var.Name), code)
			} else {
				e.line("%sfor (%s, %s) in (%s).enumerate() {", lbl, ident(s.Key.Name), ident(s.Var.Name), code)
			}
		case ir.LoopArray:
			iter := e.expr(s.Iter, view)
			t := s.Iter.Type()
			if ir.IsText(t) {
				iter = e.textView(s.Iter)
			}
			if t == ir.String {
				iter = "(" + iter + ").as_bytes()"
			}
			iterator := "(" + iter + ").iter()"
			bind := ident(s.Var.Name)
			if ir.IsText(t) && t != ir.String {
				iterator = e.textUnits(iter)
				bind = "ref " + bind
			} else if s.Var.ViewElement {
				if s.Var.Mode == "&" {
					iterator = "(" + iter + ").iter_mut()"
				} else {
					iterator += ".copied()"
				}
			}
			if s.Key == nil {
				e.line("%sfor %s in %s {", lbl, bind, iterator)
			} else {
				e.line("%sfor (%s, %s) in %s.enumerate() {", lbl, ident(s.Key.Name), bind, iterator)
			}
		case ir.LoopRange:
			op := ".."
			if s.Incl {
				op = "..="
			}
			hi := ""
			if s.Hi != nil {
				hi = e.operand(s.Hi, 1, true)
			}
			e.line("%sfor %s in %s%s%s {", lbl, ident(s.Var.Name), e.operand(s.Lo, 1, false), op, hi)
		}
		e.stmts(s.Body)
		e.line("}")
	case *ir.Break:
		e.branch("break", s.Label)
	case *ir.Continue:
		e.branch("continue", s.Label)
	case *ir.Print:
		e.print(s)
	case *ir.Block:
		e.line("{")
		e.stmts(s)
		e.line("}")
	default:
		panic(fmt.Sprintf("stmt %T", s))
	}
}

func (e *emitter) preparedBinding(binding *ir.Let) string {
	mut := ""
	if binding.Var.Reassigned {
		mut = "mut "
	}
	return "let " + mut + e.varName(binding.Var) + " = " + e.expr(binding.Value, owned) + ";"
}

func (e *emitter) destructure(s *ir.Destructure) {
	valueContext := owned
	if s.Declare {
		for _, v := range s.Vars {
			if v.IsView {
				valueContext = viewStorage
				break
			}
		}
		hoist := false
		for _, v := range s.Vars {
			hoist = hoist || e.hoisted[v]
		}
		if hoist {
			var temps []string
			for range s.Vars {
				temps = append(temps, e.fresh())
			}
			e.line("let (%s) = %s;", tupleItems(temps), e.destructureValue(s, valueContext))
			for i, v := range s.Vars {
				if v.Name == "_" {
					continue
				}
				if e.hoisted[v] {
					e.line("%s.0 = ::std::option::Option::Some(%s);", e.storageNames[v], temps[i])
				} else {
					mut := ""
					if v.Reassigned {
						mut = "mut "
					}
					e.line("let %s%s = %s;", mut, ident(v.Name), temps[i])
				}
			}
			return
		}
	}

	var names []string
	for _, v := range s.Vars {
		name := e.varName(v)
		if s.Declare && v.Reassigned && v.Name != "_" {
			name = "mut " + name
		}
		names = append(names, name)
	}
	if s.Declare {
		e.line("let (%s) = %s;", tupleItems(names), e.destructureValue(s, valueContext))
		return
	}
	var types []ir.Type
	switch t := s.Value.Type().(type) {
	case *ir.Tuple:
		types = t.Elems
	case *ir.Group:
		types = t.Types
	}
	promote := false
	for i, v := range s.Vars {
		if v.Name != "_" && (v.Type != types[i] || e.storageNames[v] != "" && e.captureNames[v] == "") {
			promote = true
		}
	}
	if !promote {
		e.line("(%s) = %s;", tupleItems(names), e.destructureValue(s, valueContext))
		return
	}
	var temps []string
	for _, v := range s.Vars {
		if v.Name == "_" {
			temps = append(temps, "_")
		} else {
			temps = append(temps, e.fresh())
		}
	}
	e.line("let (%s) = %s;", tupleItems(temps), e.destructureValue(s, valueContext))
	for i, v := range s.Vars {
		if v.Name == "_" {
			continue
		}
		value := temps[i]
		if v.Type != types[i] {
			value = e.some + "(" + value + ")"
		}
		if n := e.storageNames[v]; n != "" && e.captureNames[v] == "" {
			e.line("%s.0 = ::std::option::Option::Some(%s);", n, value)
		} else {
			e.line("%s = %s;", e.varName(v), value)
		}
	}
}

func (e *emitter) branch(word, l string) {
	if l == "" && len(e.loopLabels) > 0 {
		l = e.loopLabels[len(e.loopLabels)-1]
	}
	if l == "" {
		e.line("%s;", word)
		return
	}
	e.exitCode(word, l, "()", ir.Void, "")
}

func (e *emitter) ifChain(s *ir.If, prefix string) {
	e.line("%sif %s {", prefix, e.expr(s.Cond, natural))
	e.stmts(s.Then)
	switch els := s.Else.(type) {
	case nil:
		e.line("}")
	case *ir.If:
		e.ifChain(els, "} else ")
	case *ir.Block:
		e.line("} else {")
		e.stmts(els)
		e.line("}")
	}
}

func (e *emitter) print(s *ir.Print) {
	mac := "print"
	if s.Stderr {
		mac = "eprint"
	}
	if s.Newline {
		mac += "ln"
	}
	switch a := s.Arg.(type) {
	case nil:
		e.line("%s!();", mac)
	case *ir.Str:
		e.line("%s!(\"%s\");", mac, fmtLit(a.Value))
	case *ir.Interp:
		f, args := e.format(a)
		e.line("%s!(%s);", mac, strings.Join(append([]string{f}, args...), ", "))
	default:
		e.line("%s!(\"{}\", %s);", mac, e.printable(a))
	}
}

func (e *emitter) format(in *ir.Interp) (string, []string) {
	var f strings.Builder
	var args []string
	f.WriteByte('"')
	for _, p := range in.Parts {
		if p.Expr == nil {
			f.WriteString(fmtLit(p.Lit))
			continue
		}
		f.WriteString("{}")
		args = append(args, e.printable(p.Expr))
	}
	f.WriteByte('"')
	return f.String(), args
}

func (e *emitter) printable(x ir.Expr) string {
	if ir.IsText(x.Type()) && x.Type() != ir.String {
		return e.text8(x)
	}
	if ir.IsError(x.Type()) {
		method := e.errorInterface.Methods[0]
		return e.declarationName(e.errorInterface) + "::" + e.funcName(method) + "(" + e.argument(x, method.Receiver) + ")"
	}
	code := e.expr(x, natural)
	if optional, ok := x.Type().(*ir.Optional); ok {
		code = "(" + code + ").as_ref()"
		elem := optional.Elem
		if inner, ok := elem.(*ir.Optional); ok {
			code += ".and_then(|v| v.as_ref())"
			elem = inner.Elem
		}
		if elem == ir.UTF {
			return code + ".map(|v| v.as_utf().text()).unwrap_or_else(|| " + e.stringType + "::from(\"nil\"))"
		}
		if ir.IsText(elem) && elem != ir.String {
			return code + ".map(|v| crate::" + e.textModule + "::Source::text(v)).unwrap_or_else(|| " + e.stringType + "::from(\"nil\"))"
		}
		return code + ".map(|v| v.to_string()).unwrap_or_else(|| " + e.stringType + "::from(\"nil\"))"
	}
	return code
}

// ---- expresiones ----

// ctx: qué forma de string pide quien usa la expresión.
type ctx int

const (
	natural     ctx = iota // lo que salga (println!, comparaciones ==)
	owned                  // String (guardar, devolver)
	view                   // &str (pasar a un parámetro)
	asStr                  // &str para comparar con < >
	viewStorage            // representación sin adaptar de una vista devuelta
	discarded              // el resultado no sale de la sentencia
)

// adapt convierte un String recién creado al ctx pedido.
func adapt(code string, c ctx, atomic bool) string {
	switch c {
	case view:
		return "&" + code
	case asStr:
		if !atomic {
			code = "(" + code + ")"
		}
		return code + ".as_str()"
	}
	return code
}

func prec(op string) int {
	switch op {
	case "*", "/", "%":
		return 10
	case "+", "-":
		return 9
	case "==", "!=", "<", "<=", ">", ">=":
		return 4
	case "&&":
		return 3
	case "||":
		return 2
	}
	return 0
}

func isCmp(op string) bool { return prec(op) == 4 }

// operand emite un hijo de un operador binario de precedencia p, con paréntesis si hace falta.
func (e *emitter) operand(x ir.Expr, p int, right bool) string {
	code := e.expr(x, natural)
	switch x := x.(type) {
	case *ir.Binary:
		if x.T == ir.String && x.Op == "+" {
			return code // format!(…) es atómico
		}
		cp := prec(x.Op)
		if cp < p || (right && cp == p) || (isCmp(x.Op) && p == 4) {
			return "(" + code + ")"
		}
	case *ir.Cond:
		return "(" + code + ")"
	}
	return code
}

func (e *emitter) expr(x ir.Expr, c ctx) string {
	x = e.captureExpr(x)
	switch x := x.(type) {
	case *ir.Slice:
		if ir.IsText(x.Type()) {
			return e.textSlice(x, c)
		}
		lo, hi := "", ""
		if x.Lo != nil {
			lo = "(" + e.expr(x.Lo, natural) + ") as usize"
		}
		if x.Hi != nil {
			hi = "(" + e.expr(x.Hi, natural) + ") as usize"
		}
		code := "&(" + e.expr(x.X, view) + ")[" + lo + ".." + hi + "]"
		if c == owned {
			return "(" + code + ").to_owned()"
		}
		return code
	case *ir.StringCall:
		return e.textCall(x, c)
	case *ir.RefNew:
		if !x.Create {
			return "(" + e.expr(x.X, natural) + ").clone()"
		}
		return "crate::zr_rt::Shared::new(" + e.expr(x.X, owned) + ")"
	case *ir.SharedAccess:
		return e.sharedValue(x, c)
	case *ir.Lock:
		return e.lockValue(x, c)
	case *ir.Generator:
		return e.valueAdapt(e.generatorExpr(x), x.T, c)
	case *ir.GroupViews:
		return e.groupViews(x, c)
	case *ir.ViewBlock:
		code := e.expr(x.X, natural)
		if g, ok := x.Type().(*ir.Group); ok {
			return e.adaptGroupViews(code, g, x.Result, nil)
		}
		if x.Result.Mixed {
			return e.mixedView(code, x.Type(), c, false)
		}
		if c == owned {
			return e.ownView(code, x.Type())
		}
		return code
	case *ir.ViewValue:
		if c == view || c == viewStorage && !x.Mixed {
			return e.borrowedValue(x.X)
		}
		return e.expr(x.X, c)
	case *ir.Task:
		return e.taskExpr(x)
	case *ir.TaskJoin:
		method := "wait"
		mode := owned
		if x.Repeat {
			method, mode = "wait_copy", natural
		} else if x.Borrowed {
			method, mode = "wait_borrowed", view
		}
		code := "(" + e.expr(x.X, mode) + ")." + method + "().await"
		return e.valueAdapt(code, x.Type(), c)
	case *ir.TaskCombine:
		elem := x.X.Type().(*ir.Array).Elem.(*ir.Async).Elem
		extract := "::std::option::Option::take"
		if ir.RepeatableTaskResult(elem) {
			extract = "|value| *value"
		}
		return "crate::zr_rt::" + x.Name + "(" + e.expr(x.X, owned) + ", " + extract + ")"
	case *ir.Arrow:
		return e.arrowValue(x, c)
	case *ir.FuncRef:
		if x.Awaitable {
			return e.awaitableReference(x)
		}
		code := "::std::boxed::Box::new(" + e.functionReference(x) + ")"
		if x.CloneCallback {
			return coerceBorrowedCallback(code, e.cloneCallbackType(x.T))
		}
		if x.T.ReturnBorrow != nil {
			return coerceBorrowedCallback(code, e.functionObjectType(x.T, x.ThreadSafe))
		}
		if e.async {
			code = "(" + code + " as " + e.functionObjectType(x.T, x.ThreadSafe) + ")"
		}
		return code
	case *ir.Invoke:
		var args, prepared []string
		hasPrepare := x.Checked
		for _, a := range x.Args {
			if pack, ok := a.(*ir.VariadicArgs); ok {
				hasPrepare = hasPrepare || len(pack.Prepare) > 0
			}
		}
		fun := e.expr(x.Fun, natural)
		if hasPrepare {
			name := e.fresh("callable")
			prefix := "&"
			if x.Mode == "&" {
				prefix = "&mut "
			} else if x.Mode == "*" {
				prefix = ""
			}
			prepared = append(prepared, "let "+name+" = "+prefix+"("+fun+");")
			fun = name
		}
		for i, a := range x.Args {
			p := x.T.Params[i]
			if f, ok := x.Fun.(*ir.FieldRef); ok && f.Field.CallbackPattern != nil && i < len(f.Field.CallbackPattern.Params) {
				if _, ok := f.Field.CallbackPattern.Params[i].Type.(*ir.TypeParam); ok {
					q := *p
					q.Generic = true
					p = &q
				}
			}
			if pack, ok := a.(*ir.VariadicArgs); ok {
				for _, binding := range pack.Prepare {
					prepared = append(prepared, e.variadicInput(binding))
				}
			}
			arg := e.argument(a, p)
			if iface, ok := p.Type.(*ir.Interface); ok && iface != ir.UTF && p.Mode != "*" && !p.Generic {
				arg = "(" + arg + ")." + e.interfaceView(iface, p.Mode == "&") + "()"
			}
			if hasPrepare {
				name := e.fresh()
				annotation := ""
				if p.Variadic {
					annotation = ": " + e.paramType(p)
				}
				prepared = append(prepared, "let "+name+annotation+" = "+arg+";")
				arg = name
			}
			args = append(args, arg)
		}
		code := "(" + fun + ")(" + strings.Join(args, ", ") + ")"
		if x.Waits {
			code = e.awaitableInvoke(fun, args, x.Mode, x.Checked, e.async && e.generatorSink == "" && x.AwaitableSend)
		} else if x.Checked {
			code = "crate::zr_rt::checked_arrow(" + e.expr(e.checkedCallOrigin(), natural) + ", || " + code + ")"
		}
		if len(prepared) > 0 {
			code = "{ " + strings.Join(prepared, " ") + " " + code + " }"
		}
		if f, ok := x.Fun.(*ir.FieldRef); ok && f.Field.CallbackPattern != nil {
			pattern := f.Field.CallbackPattern
			have, want := pattern.ReturnBorrow, x.T.ReturnBorrow
			if have != nil && want != nil && ir.CallbackViewProjection(pattern, x.Type()) {
				name := e.fresh("view")
				code = "(" + code + ").map(|" + name + "| " + e.callbackProjection(name, x.Type()) + ")"
			} else if (have == nil) != (want == nil) {
				code = e.adaptBorrowedResult(code, x.Type(), have, want)
			}
		}
		if x.T.ReturnBorrow != nil {
			return e.mixedView(code, x.Type(), c, false)
		}
		return e.valueAdapt(code, x.Type(), c)
	case *ir.Stringify:
		kind := x.Method.Owner.Kind()
		waits := ir.FuncWaits(x.Method)
		if kind != ir.KInterface && kind != ir.KTypeParam && !waits {
			return e.printable(x.X)
		}
		if optional, ok := x.X.Type().(*ir.Optional); ok {
			name := e.fresh()
			v := &ir.Var{Name: name, Type: optional.Elem, Borrowed: true}
			_, v.Generic = optional.Elem.(*ir.TypeParam)
			value := e.expr(&ir.Call{Func: x.Method, Receiver: &ir.VarRef{Var: v}}, owned)
			if waits {
				code := "match (" + e.expr(x.X, view) + ").as_ref() { " + e.some + "(" + name + ") => " + value + ", " + e.none + " => " + e.stringType + "::from(\"nil\") }"
				return adapt(code, c, false)
			}
			code := "(" + e.expr(x.X, view) + ").as_ref().map(|" + name + "| " + value + ").unwrap_or_else(|| " + e.stringType + "::from(\"nil\"))"
			return adapt(code, c, true)
		}
		return e.expr(&ir.Call{Func: x.Method, Receiver: x.X}, c)
	case *ir.UnionConvert:
		return e.unionConvert(x, c)
	case *ir.UnionTest:
		pattern := e.unionPattern(x.X.Type().(*ir.Union), x.Index, x.Value)
		code := "matches!(&(" + e.expr(x.X, natural) + "), " + pattern + ")"
		if x.Neg {
			return "!" + code
		}
		return code
	case *ir.UnionValue:
		code := e.declarationName(x.Union) + "::" + unionCase(x.Index)
		if x.X != nil {
			code += "(" + e.expr(x.X, owned) + ")"
		}
		return code
	case *ir.NumberWiden:
		return e.rustType(x.T, false) + "::from(" + e.expr(x.X, natural) + ")"
	case *ir.ResultOpen:
		return e.openResult(x, c)
	case *ir.NumberLookup:
		return e.valueAdapt(e.numberLookup(x), x.Type(), c)
	case *ir.UnionLookup:
		return e.valueAdapt(e.unionLookup(x), x.Type(), c)
	case *ir.InterfaceValue:
		if x.Interface == ir.UTF {
			if c == view {
				return e.utfView(x)
			}
			return e.utfOwned(x.X)
		}
		code := "::std::boxed::Box::new(" + e.expr(x.X, owned) + ")"
		if ir.IsError(x.Interface) {
			return e.valueAdapt("("+code+" as "+e.errorName()+")", x.Type(), c)
		}
		return code
	case *ir.IteratorValue:
		return e.iteratorValue(x, c)
	case *ir.Raise:
		if ir.IsError(x.X.Type()) {
			return "crate::" + e.runtime + "::raise(" + e.copyExpr(x.X) + ")"
		}
		return "crate::" + e.runtime + "::fail(&(" + e.expr(x.X, natural) + ").to_string())"
	case *ir.Checked:
		return e.checkedValue(x, c)
	case *ir.OptionalField:
		return e.optionalField(x, c)
	case *ir.OptionalCall:
		return e.optionalCall(x, c)
	case *ir.BlockExpr:
		code := e.buffered(func() { e.line("{"); e.ind++; e.rescueValue(x.Body, x.T, x.Label); e.ind--; e.line("}") })
		return e.valueAdapt(strings.TrimSpace(code), x.T, c)
	case *ir.GroupValue:
		var elems []string
		for _, v := range x.Elems {
			want := owned
			if c == viewStorage {
				if field, ok := v.(*ir.ViewValue); ok {
					want = view
					if field.Mixed {
						want = viewStorage
					}
				} else if ref, ok := v.(*ir.VarRef); ok && ref.Var.IsView {
					want = view
					if ref.Var.MixedView {
						want = viewStorage
					}
				}
			}
			elems = append(elems, e.expr(v, want))
		}
		return tupleCode(elems)

	case *ir.EnumCase:
		return e.declarationName(x.Enum) + "::" + ident(x.Name)
	case *ir.EnumValues:
		code := e.declarationName(x.Enum) + "::" + e.helpers(x.Enum).values + "()"
		if c == owned {
			return code + ".to_vec()"
		}
		return code
	case *ir.ReadLine:
		return e.valueAdapt("crate::"+e.runtime+"::read_line()", x.Type(), c)
	case *ir.EnumData:
		code, _ := e.enumTablePlace(x)
		return e.enumTableRead(code, x.T, c)
	case *ir.EnumLookup:
		if data, ok := x.X.(*ir.EnumData); ok && !x.Key && data.X.Type() == x.Enum {
			entry, _ := e.enumTablePlace(data)
			return e.declarationName(x.Enum) + "::" + e.helpers(x.Enum).staticValue + "(&(" + entry + "))"
		}
		helper := e.helpers(x.Enum).fromValue
		want := x.Enum.ValueType
		if x.Key {
			helper = e.helpers(x.Enum).fromKey
			want = ir.String
		}
		return e.declarationName(x.Enum) + "::" + helper + "(" + e.argument(x.X, &ir.Var{Type: want}) + ")"
	case *ir.Switch:
		old, ind := e.sb, e.ind
		e.sb = &strings.Builder{}
		e.ind = 0
		e.emitSwitch(x)
		code := strings.TrimSpace(e.sb.String())
		if x.Rescue != nil {
			code = "{\n" + code + "\n}"
		}
		e.sb = old
		e.ind = ind
		if x.T == ir.String {
			return adapt("("+code+")", c, true)
		}
		if x.T.Kind() == ir.KArray {
			return arrayAdapt("("+code+")", c)
		}
		if ir.IsOwned(x.T) && c == view {
			return "&(" + code + ")"
		}
		return "(" + code + ")"
	case *ir.ArrayNew:
		return e.arrayNew(x, c)
	case *ir.ArrayCall:
		return e.arrayCall(x, c)
	case *ir.IterableCall:
		return e.iterableCall(x, c)

	case *ir.ArrayLit:
		var elems []string
		for _, el := range x.Elems {
			elems = append(elems, e.expr(el, owned))
		}
		literal := "[" + strings.Join(elems, ", ") + "]"
		if x.T.Len == nil {
			literal = "vec!" + literal
		}
		return arrayAdapt(literal, c)
	case *ir.Index:
		if code, ok := e.enumTablePlace(x); ok {
			return e.enumTableRead(code, x.Type(), c)
		}
		if v, ok := x.X.(*ir.VarRef); ok && e.borrowedVariadic(v.Var) {
			code := e.varName(v.Var) + "[(" + e.expr(x.At, natural) + ") as usize]"
			if c == owned {
				return e.variadicOwnedElement(code, x.Type())
			}
			return code
		}
		if a := sharedBase(x); a != nil {
			if _, held := e.sharedHeld(a); !held {
				return e.sharedRead(x, a, c)
			}
		}
		if ir.IsText(x.X.Type()) {
			return e.textUnitAt(e.textView(x.X), "("+e.expr(x.At, natural)+") as usize", x.X.Type())
		}
		if x.X.Type() == ir.TextRunes {
			return "(" + e.expr(x.X, natural) + ").clone().nth((" + e.expr(x.At, natural) + ") as usize).expect(\"index out of bounds\")"
		}
		code := e.readPlace(x)
		if x.Type().Kind() == ir.KFunction {
			return code
		}
		if x.Type() == ir.String {
			if c == owned {
				return "(" + code + ").clone()"
			}
			return "(" + code + ").as_str()"
		}
		if x.Type().Kind() == ir.KStruct {
			if c == owned && !ir.IsCopy(x.Type()) {
				return "(" + code + ").clone()"
			}
			return code
		}
		if x.Type().Kind() == ir.KArray {
			if c == owned {
				return "(" + code + ").clone()"
			}
			return "&(" + code + ")"
		}
		if ir.IsOwned(x.Type()) {
			if c == owned {
				return "(" + code + ").clone()"
			}
			if c == view {
				return "&(" + code + ")"
			}
		}
		return code
	case *ir.Len:
		if a := sharedBase(x.X); a != nil {
			if _, held := e.sharedHeld(a); !held {
				return e.sharedRead(x, a, c)
			}
			return "((" + e.readPlace(x.X) + ").len())"
		}
		return "((" + e.expr(x.X, natural) + ").len())"
	case *ir.Push:
		// Evaluar el valor antes de tomar el préstamo exclusivo del destino.
		v := e.temp()
		indices, receiver := e.placeCode(x.X)
		return "{ " + indices + "let " + v + " = " + e.expr(x.Value, owned) + "; (" + receiver + ").push(" + v + "); }"
	case *ir.ConstantRef:
		return "(" + e.expr(x.Decl.Value, c) + ")"
	case *ir.Const:
		return constText(x)
	case *ir.Str:
		return e.textLiteral(x, c)
	case *ir.Interp:
		f, args := e.format(x)
		code := "format!(" + strings.Join(append([]string{f}, args...), ", ") + ")"
		if x.Type() == ir.String {
			return adapt(code, c, true)
		}
		return e.valueAdapt(e.textBuild(code, x.Type()), x.Type(), c)
	case *ir.VarRef:
		if x.Var.ViewElement {
			code := e.varName(x.Var)
			if c == owned {
				return e.variadicOwnedElement(code, x.Type())
			}
			return code
		}
		if x.Var.Variadic {
			if c == owned && e.borrowedVariadic(x.Var) {
				return e.variadicOwned(x.Var)
			}
			if c == owned {
				return e.varName(x.Var) + ".to_vec()"
			}
			return e.varName(x.Var)
		}
		if n := e.storageNames[x.Var]; n != "" && e.captureNames[x.Var] == "" && c == owned && !x.Var.IsView && !ir.IsCopy(x.Type()) {
			if e.immutableSlots[x.Var] {
				return n + ".take().unwrap()"
			}
			return n + ".0.take().unwrap()"
		}
		if x.Type() == ir.UTF && !x.Var.MixedView && (x.Var.IsView || x.Var.Param && x.Var.Mode == "") {
			name := e.varName(x.Var)
			if e.deferOwnedViews[x.Var] {
				name = "(" + name + ").as_utf()"
			}
			if c == owned {
				return e.textOwned(name, x.Type())
			}
			return name
		}
		if x.Var.MixedView {
			return e.mixedView(e.varName(x.Var), x.Type(), c, true)
		}
		if x.Type() == ir.Utf16 || x.Type() == ir.Utf32 {
			name := e.varName(x.Var)
			if e.deferOwnedViews[x.Var] {
				code := "&" + name + "[..]"
				if c == owned {
					return e.textOwned(code, x.Type())
				}
				return code
			}
			borrowed := x.Var.IsView || x.Var.Borrowed || x.Var.Param && x.Var.Mode == ""
			if c == owned && borrowed {
				return e.textOwned(name, x.Type())
			}
			if c == view && !borrowed {
				return "&" + name + "[..]"
			}
			return name
		}
		if x.Var.IsView {
			if ir.IsText(x.Type()) && x.Type() != ir.String {
				code := e.varName(x.Var)
				if e.deferOwnedViews[x.Var] {
					code = "crate::" + e.textModule + "::Source::text_slice(&" + code + ", 0, " + e.none + ")"
				}
				if c == owned {
					return e.textOwned(code, x.Type())
				}
				return code
			}
			n := e.varName(x.Var)
			if e.deferOwnedViews[x.Var] {
				n = "(" + n + ").as_str()"
			}
			if c == owned {
				return e.ownView(n, x.Type())
			}
			if c == natural && ir.IsCopy(x.Type()) {
				return "(*" + n + ")"
			}
			return n
		}
		name := e.varName(x.Var)
		if x.Type().Kind() == ir.KFunction && x.Var.Param && x.Var.Mode == "*" && c == owned && !x.Var.Awaitable {
			return "::std::boxed::Box::new(" + name + ")"
		}
		if i, ok := x.Var.Type.(*ir.Interface); ok && i != ir.UTF && x.Var.Param && x.Var.Mode != "*" {
			if c == owned {
				return name + "." + e.interfaceClone(i) + "()"
			}
			return name
		}
		borrowed := x.Var.Borrowed || x.Var.Param && x.Var.Mode != "*"
		if x.Var.Type.Kind() == ir.KArray {
			if borrowed {
				if c == owned {
					if ir.IsFixedArray(x.Type()) {
						return name + ".clone()"
					}
					return name + ".to_vec()"
				}
				return name
			}
			return arrayAdapt(name, c)
		}
		if x.Var == e.receiver && x.Var.Mode != "*" && ir.IsCopy(x.Type()) && x.Type().Kind() != ir.KStruct && x.Type().Kind() != ir.KEnum {
			return "(*self)"
		}
		if x.Var.Type.Kind() == ir.KStruct {
			if c == owned && borrowed {
				return "(*" + name + ").clone()"
			}
			return name
		}
		if x.Var.Type != ir.String {
			if ir.IsOwned(x.Var.Type) {
				if c == owned && borrowed {
					return "(*" + name + ").clone()"
				}
				if c == view && !borrowed {
					return "&" + name
				}
				return name
			}
			if x.Var.Borrowed {
				return "(*" + name + ")"
			}
			return name
		}
		if x.Var.Borrowed || x.Var.Param && x.Var.Mode == "" {
			if c == owned {
				return name + ".to_string()"
			}
			if x.Var.Borrowed {
				return name + ".as_str()"
			}
			return name
		}
		if x.Var.Param && x.Var.Mode == "&" {
			if c == owned {
				return "(*" + name + ").clone()"
			}
			return name + ".as_str()"
		}
		switch c {
		case view:
			return "&" + name
		case asStr:
			return name + ".as_str()"
		}
		return name
	case *ir.FieldRef:
		if x.Take && e.movableField(x.X.Type(), x.Field) {
			slot := e.place(x.X) + "." + ident(x.Field.Name)
			return e.valueAdapt(slot+".take().unwrap()", x.Type(), c)
		}
		if code, ok := e.enumTablePlace(x); ok {
			return e.enumTableRead(code, x.Type(), c)
		}
		if a := sharedBase(x); a != nil {
			if _, held := e.sharedHeld(a); !held {
				return e.sharedRead(x, a, c)
			}
			code := e.readPlace(x)
			if c == owned && !ir.IsCopy(x.Type()) {
				code = "(" + code + ").clone()"
			}
			return e.valueAdapt(code, x.Type(), c)
		}
		base := e.postfixBase(x.X)
		if fields, ok := e.disposableView(x.X); ok {
			base = fields
		}
		code := e.fieldPlace(base, x.X.Type(), x.Field, false)
		if x.Type() == ir.String {
			return adapt(code, c, true)
		}
		if x.Type().Kind() == ir.KArray {
			return arrayAdapt(code, c)
		}
		if ir.IsOwned(x.Type()) && x.Type().Kind() != ir.KStruct && c == view {
			return "&(" + code + ")"
		}
		return code
	case *ir.StructLit:
		var fields []string
		for _, f := range x.Fields {
			fields = append(fields, ident(f.Field.Name)+": "+e.fieldValue(x.Struct, f.Field, e.storedFunction(f.Value, f.Field)))
		}
		return e.sharedStructLiteral(x.Struct, strings.Join(fields, ", "))
	case *ir.Coalesce:
		if _, nilLeft := x.X.(*ir.Nil); nilLeft {
			return e.expr(x.Y, c)
		}
		name := e.fresh()
		present := name
		if x.T.Kind() == ir.KOptional && x.X.Type().(*ir.Optional).Elem != x.T {
			present = e.some + "(" + present + ")"
		}
		code := "match " + e.expr(x.X, owned) + " { " + e.some + "(" + name + ") => " + present + ", " + e.none + " => " + e.expr(x.Y, owned) + " }"
		return e.valueAdapt("("+code+")", x.T, c)
	case *ir.Call:
		if x.Func.Name == "[dispose]" {
			value := e.expr(x.Receiver, owned)
			if !baseFunc(x.Func).ExplicitCleanupOnly {
				return "::std::mem::drop(" + value + ")"
			}
			n := e.fresh("disposing")
			call := n + "." + e.funcName(x.Func) + "()"
			if ir.FuncWaits(x.Func) {
				call = "::std::boxed::Box::pin(" + call + ").await"
			}
			return "{ let " + n + " = " + value + "; " + call + " }"
		}
		if spec, ok := x.Func.Bridge.(*adapter.Call); ok {
			return e.nativeCall(x, spec, c)
		}
		checkedDispatch := x.Checked && checkedInterfaceDispatch(x.Func)
		if x.Checked && !checkedDispatch {
			copy := *x
			fn := *x.Func
			clone := e.checkedClones[baseFunc(x.Func)]
			fn.Name = clone.Name
			fn.Origin = clone
			fn.Params = append(append([]*ir.Var{}, fn.Params...), clone.Params[len(clone.Params)-1])
			copy.Func = &fn
			copy.Checked = false
			copy.Args = append(append([]ir.Expr{}, x.Args...), e.checkedCallOrigin())
			return e.expr(&copy, c)
		}
		if code, ok := e.sharedCall(x, c); ok {
			return code
		}
		if code, ok := e.disposableCall(x, c); ok {
			return code
		}
		if usesIteratorStep(x.Func) {
			receiver := e.argument(x.Receiver, x.Func.Receiver)
			code := "crate::" + e.iteratorRuntime + "Next::zr_step(" + receiver + ")"
			return e.valueAdapt(code, x.Type(), c)
		}
		for index, a := range x.Args {
			if a.Type() != ir.Never || len(x.ArgTemps) > 0 {
				continue
			}
			var parts []string
			if x.Receiver != nil {
				parts = append(parts, "let "+e.fresh()+" = "+e.argument(x.Receiver, x.Func.Receiver)+";")
			}
			for i, prior := range x.Args[:index] {
				parts = append(parts, "let "+e.fresh()+" = "+e.argument(prior, x.Func.Params[i])+";")
			}
			value := e.fresh()
			parts = append(parts, "let "+value+": "+e.rustType(x.Type(), false)+" = "+e.expr(a, natural)+";", value)
			return e.valueAdapt("{ "+strings.Join(parts, " ")+" }", x.Type(), c)
		}
		var args []string
		var prepared []string
		hasPrepare := checkedDispatch || len(x.Prepare) > 0 || len(x.ArgTemps) > 0
		for _, a := range x.Args {
			if pack, ok := a.(*ir.VariadicArgs); ok {
				hasPrepare = hasPrepare || len(pack.Prepare) > 0
			}
		}
		if hasPrepare && x.Receiver != nil {
			name := e.fresh("receiver")
			var recv string
			if iface, ok := x.Func.Owner.(*ir.Interface); ok && !x.Func.Extension {
				recv = e.interfaceArgument(x.Receiver, &ir.Var{Type: iface, Mode: x.Func.Receiver.Mode})
			} else {
				recv = e.argument(x.Receiver, x.Func.Receiver)
			}
			prepared = append(prepared, "let "+name+" = "+recv+";")
			v := &ir.Var{Name: name, Type: x.Receiver.Type(), Param: x.Func.Receiver.Mode != "*", Mode: x.Func.Receiver.Mode}
			copy := *x
			copy.Receiver = &ir.VarRef{Var: v}
			x = &copy
		}
		for i, a := range x.Args {
			for _, input := range x.Prepare {
				if input.At == i {
					binding := input.Binding
					prepared = append(prepared, e.preparedBinding(binding))
				}
			}
			if pack, ok := a.(*ir.VariadicArgs); ok {
				for _, binding := range pack.Prepare {
					prepared = append(prepared, e.variadicInput(binding))
				}
			}
			arg := e.argument(a, x.Func.Params[i])
			if hasPrepare {
				var name string
				if v := x.ArgTemps[i]; v != nil {
					name = e.varName(v)
				} else {
					name = e.fresh()
				}
				annotation := ""
				if x.Func.Params[i].Variadic {
					annotation = ": " + e.paramType(x.Func.Params[i])
				}
				prepared = append(prepared, "let "+name+annotation+" = "+arg+";")
				arg = name
			}
			if _, ok := x.Func.Owner.(*ir.Interface); ok && !x.Func.Extension {
				if iface, ok := x.Func.Params[i].Type.(*ir.Interface); ok && iface != ir.UTF && x.Func.Params[i].Mode != "*" {
					mutable := x.Func.Params[i].Mode == "&"
					arg = "(" + arg + ")." + e.interfaceView(iface, mutable) + "()"
				}
			}
			args = append(args, arg)
		}
		for _, input := range x.Prepare {
			if input.At == len(x.Args) {
				binding := input.Binding
				prepared = append(prepared, e.preparedBinding(binding))
			}
		}
		callee := e.funcName(x.Func)
		if x.Func.Owner == nil {
			callee = e.declarationName(x.Func)
		}
		if x.Func.Owner != nil && !x.Func.Extension {
			if x.Func.Associated {
				callee = e.rustType(x.Func.Owner, false) + "::" + callee
				if strings.Contains(callee, "<") {
					callee = strings.Replace(callee, "<", "::<", 1)
				}
			} else if iface, ok := baseFunc(x.Func).Owner.(*ir.Interface); ok && x.Func.Owner.Kind() == ir.KTypeParam {
				callee = e.declarationName(iface) + "::" + callee
				mode := x.Func.Receiver.Mode
				recv := e.argument(x.Receiver, &ir.Var{Type: x.Receiver.Type(), Mode: mode, Generic: true})
				if mode == "*" {
					recv = "::std::boxed::Box::new(" + recv + ")"
				}
				args = append([]string{recv}, args...)
			} else if iface, ok := x.Func.Owner.(*ir.Interface); ok {
				callee = e.declarationName(iface) + "::" + callee
				args = append([]string{e.interfaceArgument(x.Receiver, &ir.Var{Type: iface, Mode: x.Func.Receiver.Mode})}, args...)
			} else {
				receiver := e.postfixBase(x.Receiver)
				if x.Func.Receiver.Mode == "&" {
					receiver = e.place(x.Receiver)
				}
				if x.Func.Receiver.Mode == "*" {
					receiver = e.expr(x.Receiver, owned)
					if _, ok := x.Receiver.(*ir.VarRef); !ok {
						receiver = "(" + receiver + ")"
					}
				}
				callee = receiver + "." + callee
			}
		}
		if len(x.Func.TypeArgs) > 0 {
			var ts []string
			for _, t := range x.Func.TypeArgs {
				ts = append(ts, e.rustType(t, false))
			}
			callee += "::<" + strings.Join(ts, ", ") + ">"
		}
		if x.Func.Extension {
			callee = e.extensionPath(x.Func) + "::" + e.funcName(x.Func)
			if len(x.Func.TypeArgs) > 0 {
				var ts []string
				for _, t := range x.Func.TypeArgs {
					ts = append(ts, e.rustType(t, false))
				}
				callee += "::<" + strings.Join(ts, ", ") + ">"
			}
			recv := e.argument(x.Receiver, &ir.Var{Type: x.Receiver.Type(), Mode: x.Func.Receiver.Mode, Generic: true})
			if iface, ok := x.Func.Owner.(*ir.Interface); ok && x.Receiver.Type() == iface {
				recv = e.interfaceArgument(x.Receiver, &ir.Var{Type: iface, Mode: x.Func.Receiver.Mode})
			}
			args = append([]string{recv}, args...)
		}
		genericIterable := false
		if tp, ok := x.Func.Owner.(*ir.TypeParam); ok {
			genericIterable = tp.Has("Iterable") && x.Func.Name == "[iterator]"
		}
		if it, ok := x.Func.Owner.(*ir.Iterator); genericIterable || ok && it.Iterable {
			callee = "crate::" + e.iteratorRuntime + "IterableTrait::zr_iterator"
			args = append([]string{e.argument(x.Receiver, &ir.Var{Type: x.Receiver.Type(), Generic: true})}, args...)
		}
		code := callee + "(" + strings.Join(args, ", ") + ")"
		if checkedDispatch {
			code = "crate::zr_rt::checked_arrow(" + e.expr(e.checkedCallOrigin(), natural) + ", || " + code + ")"
		}
		if ir.FuncWaits(x.Func) {
			if e.generatorSink != "" && e.localFutures[baseFunc(x.Func)] {
				code = e.blockOnCallback(code)
			} else {
				code = "::std::boxed::Box::pin(" + code + ").await"
			}
		}
		if optionalReturnFlattens(x.Func) {
			code = "(" + code + ").flatten()"
		}
		if x.Func.ReturnBorrow != nil && !x.Func.ReturnBorrow.Mutable {
			code = e.concreteReturnView(code, x.Func)
		}
		if len(prepared) > 0 {
			if borrow := x.Func.ReturnBorrow; borrow != nil && c == owned {
				code = e.adaptBorrowedResult(code, x.Type(), borrow, nil)
				return "{ " + strings.Join(prepared, " ") + " " + code + " }"
			}
			code = "{ " + strings.Join(prepared, " ") + " " + code + " }"
		}
		if borrow := x.Func.ReturnBorrow; borrow != nil {
			if c == viewStorage {
				return code
			}
			if borrow.Mutable && c != owned {
				return code
			}
			if g, ok := x.Type().(*ir.Group); ok {
				return e.adaptGroupViews(code, g, borrow, nil)
			}
			if borrow.Mixed {
				if ir.IsCopy(x.Type()) && c == natural {
					return e.mixedView(code, x.Type(), owned, false)
				}
				return e.mixedView(code, x.Type(), c, false)
			}
		}
		if x.Func.ReturnBorrow != nil && x.Func.Ret != ir.String {
			if ir.IsText(x.Func.Ret) {
				if c == owned {
					return e.textOwned(code, x.Func.Ret)
				}
				return code
			}
			if c == owned {
				return e.ownView(code, x.Type())
			}
			if c == natural && ir.IsCopy(x.Type()) {
				return "(*(" + code + "))"
			}
			return code
		}
		if x.Func.Ret == ir.String {
			if x.Func.ReturnBorrow != nil {
				if c == owned {
					return "(" + code + ").to_owned()"
				}
				return code
			}
			return adapt(code, c, true)
		}
		if x.Type().Kind() == ir.KArray {
			return arrayAdapt(code, c)
		}
		if ir.IsOwned(x.Type()) && x.Type().Kind() != ir.KStruct && c == view {
			return "&" + code
		}
		return code
	case *ir.Binary:
		if x.Op == "===" {
			return "::std::sync::Arc::ptr_eq(&(" + e.expr(x.X, natural) + ").inner, &(" + e.expr(x.Y, natural) + ").inner)"
		}
		if x.Protocol != nil {
			return e.protocolBinary(x, c)
		}
		if tp, ok := x.X.Type().(*ir.TypeParam); ok && tp.Has("Ordered") && isCmp(x.Op) {
			l, r := e.temp(), e.temp()
			a, b := l, r
			if x.Op == ">" || x.Op == "<=" {
				a, b = b, a
			}
			op := x.Op
			if op == ">" || op == "<=" || op == ">=" {
				op = "<"
			}
			value := a + " " + op + " " + b
			if x.Op == "<=" || x.Op == ">=" {
				value = "!(" + value + ")"
			}
			return "{ let " + l + " = &" + e.postfixBase(x.X) + "; let " + r + " = &" + e.postfixBase(x.Y) + "; " + value + " }"
		}
		if ir.IsText(x.X.Type()) && ir.IsText(x.Y.Type()) {
			if x.Op == "+" {
				code := e.textBuild("format!(\"{}{}\", "+e.text8(x.X)+", "+e.text8(x.Y)+")", x.T)
				return e.valueAdapt(code, x.T, c)
			}
			if x.Op == "==" || x.Op == "!=" {
				return "(" + e.text8(x.X) + " " + x.Op + " " + e.text8(x.Y) + ")"
			}
		}
		if x.T == ir.String { // a + b con strings
			return adapt(fmt.Sprintf("format!(\"{}{}\", %s, %s)", e.expr(x.X, natural), e.expr(x.Y, natural)), c, true)
		}
		p := prec(x.Op)
		if isCmp(x.Op) && x.X.Type() == ir.String && x.Op != "==" && x.Op != "!=" {
			return fmt.Sprintf("%s %s %s", e.expr(x.X, asStr), x.Op, e.expr(x.Y, asStr))
		}
		return fmt.Sprintf("%s %s %s", e.operand(x.X, p, false), x.Op, e.operand(x.Y, p, true))
	case *ir.Unary:
		inner := e.expr(x.X, natural)
		switch y := x.X.(type) {
		case *ir.Binary, *ir.Cond, *ir.OptionalTruth:
			inner = "(" + inner + ")"
		case *ir.Const:
			if strings.HasPrefix(y.Text, "-") {
				inner = "(" + inner + ")"
			}
		}
		return x.Op + inner
	case *ir.Cond:
		bc := natural
		if ir.IsOwned(x.Type()) || x.Type().Kind() == ir.KStruct {
			bc = owned
		}
		code := fmt.Sprintf("if %s { %s } else { %s }", e.expr(x.C, natural), e.expr(x.A, bc), e.expr(x.B, bc))
		if x.Type() == ir.String {
			if c == view {
				return "&(" + code + ")"
			}
			return adapt(code, c, false)
		}
		if x.Type().Kind() == ir.KArray {
			return arrayAdapt("("+code+")", c)
		}
		if ir.IsOwned(x.Type()) && c == view {
			return "&(" + code + ")"
		}
		return code
	case *ir.Transfer:
		if x.Clone {
			return e.expr(&ir.Clone{X: x.X}, c)
		}
		return e.expr(x.X, c)
	case *ir.Clone:
		if call, ok := x.X.(*ir.Call); ok && len(call.Prepare) > 0 && call.Func.ReturnBorrow != nil {
			return e.valueAdapt(e.expr(call, owned), call.Type(), c)
		}
		if ft, ok := x.Type().(*ir.Function); ok {
			return e.cloneCallbacks[ft] + "::duplicate(&*(" + e.expr(x.X, natural) + "))"
		}
		if x.Type() == ir.UTF {
			return e.valueAdapt(e.textOwned(e.utfView(x.X), x.Type()), x.Type(), c)
		}
		if x.Type() == ir.Utf16 || x.Type() == ir.Utf32 {
			return e.valueAdapt(e.textOwned(e.expr(x.X, view), x.Type()), x.Type(), c)
		}
		if a := sharedBase(x.X); a != nil {
			if _, held := e.sharedHeld(a); !held {
				return e.sharedRead(x, a, c)
			}
		}
		if a, ok := x.X.(*ir.SharedAccess); ok {
			return e.sharedValue(a, c)
		}
		if _, ok := x.Type().(*ir.Ref); ok {
			return "(" + e.expr(x.X, natural) + ").clone()"
		}
		if v, ok := x.X.(*ir.VarRef); ok && v.Var.IsView {
			if v.Var.MixedView {
				return e.valueAdapt(e.mixedView(e.varName(v.Var), x.Type(), owned, true), x.Type(), c)
			}
			code := e.ownView(e.varName(v.Var), x.Type())
			if x.Type() == ir.String {
				return adapt(code, c, true)
			}
			return code
		}
		if _, ok := x.X.(*ir.Unwrap); ok && !ir.IsCopy(x.Type()) {
			code := e.copyExpr(x.X)
			if x.Type() == ir.String {
				return adapt(code, c, true)
			}
			if c == view {
				return "&(" + code + ")"
			}
			return code
		}
		if x.Type().Kind() == ir.KArray {
			return arrayAdapt(e.copyExpr(x.X), c)
		}
		if x.Type().Kind() == ir.KStruct {
			code := e.postfixBase(x.X)
			if ref, ok := x.X.(*ir.VarRef); ok && (ref.Var.Borrowed || ref.Var.Param && ref.Var.Mode != "*") {
				code = "(*" + e.varName(ref.Var) + ")"
			}
			return code + ".clone()"
		}
		if x.Type() != ir.String {
			if ir.IsCopy(x.Type()) {
				return e.expr(x.X, c)
			}
			code := e.copyExpr(x.X)
			if c == view {
				return "&(" + code + ")"
			}
			return code
		}
		var code string
		switch y := x.X.(type) {
		case *ir.VarRef:
			if y.Var.Borrowed || y.Var.Param && y.Var.Mode == "" {
				code = e.varName(y.Var) + ".to_string()"
			} else {
				code = e.varName(y.Var) + ".clone()"
			}
		case *ir.FieldRef:
			code = e.expr(y, natural) + ".clone()"
		case *ir.Str:
			code = e.stringType + "::from(" + quote(y.Value) + ")"
		default:
			code = e.expr(x.X, owned) // ya es una copia nueva
		}
		return adapt(code, c, true)
	case *ir.Nil:
		if o, ok := x.Type().(*ir.Optional); ok && o.Elem == ir.Never {
			return e.none + "::<()>"
		}
		if c == view && !ir.IsCopy(x.Type()) {
			return "&" + e.none
		}
		return e.none
	case *ir.Some:
		payload := e.expr(x.X, owned)
		if c == view && !ir.IsCopy(x.Type()) {
			payload = e.copyExpr(x.X)
		}
		code := e.some + "(" + payload + ")"
		if c == view && !ir.IsCopy(x.Type()) {
			return "&" + code
		}
		return code
	case *ir.OptionalTruth:
		return "(" + e.expr(x.X, natural) + ").unwrap_or(false)"
	case *ir.AlwaysTrue:
		return "{ let _ = " + e.expr(x.X, natural) + "; true }"
	case *ir.ChoiceTruth:
		return e.choiceTruth(x.X.Type(), "&("+e.expr(x.X, natural)+")")
	case *ir.HasValue:
		return "(" + e.expr(x.X, natural) + ").is_some()"
	case *ir.Unwrap:
		code := e.expr(x.X, natural)
		unwrap := ".unwrap()"
		if ir.IsCopy(x.Type()) {
			return "(" + code + ")" + unwrap
		}
		if c == owned {
			return "(" + e.expr(x.X, owned) + ")" + unwrap
		}
		if x.Type() == ir.String {
			return "(" + code + ").as_deref()" + unwrap
		}
		return "(" + code + ").as_ref()" + unwrap
	case *ir.ErrorValue:
		return e.valueAdapt(e.basicError("("+e.expr(x.Msg, view)+").to_string()"), x.Type(), c)
	case *ir.TupleValue:
		var elems []string
		for _, elem := range x.Elems {
			if c == view {
				elems = append(elems, e.copyExpr(elem))
			} else {
				elems = append(elems, e.expr(elem, owned))
			}
		}
		code := "(" + strings.Join(elems, ", ") + ")"
		if c == view && !ir.IsCopy(x.Type()) {
			return "&" + code
		}
		return code
	}
	panic(fmt.Sprintf("expr %T", x))
}

// postfixBase mantiene juntas las expresiones que reciben un campo o método.
func (e *emitter) postfixBase(x ir.Expr) string {
	if a, ok := x.(*ir.SharedAccess); ok {
		return e.sharedPlace(a, false)
	}
	code := e.expr(x, natural)
	switch x.(type) {
	case *ir.Cond, *ir.Binary, *ir.Unary, *ir.StructLit:
		return "(" + code + ")"
	}
	return code
}

func (e *emitter) argument(x ir.Expr, p *ir.Var) string {
	if args, ok := x.(*ir.VariadicArgs); ok {
		return e.variadicArgs(args)
	}
	if v, ok := x.(*ir.VarRef); ok && v.Var.Variadic && e.borrowedVariadic(v.Var) && !p.Variadic {
		return "&(" + e.variadicOwned(v.Var) + ")"
	}
	if x.Type() == ir.Never {
		return e.expr(x, natural)
	}
	x = e.captureExpr(x)
	if p.Mode != "*" && p.Type == x.Type() {
		switch x := x.(type) {
		case *ir.Call:
			if b := x.Func.ReturnBorrow; b != nil && b.Mutable {
				return e.expr(x, view)
			}
		case *ir.VarRef:
			if x.Var.MutableView {
				return e.varName(x.Var)
			}
		}
	}
	if p.Type == ir.UTF && p.Mode == "" && !p.Generic {
		return e.utfView(x)
	}
	if sharedBase(x) != nil && p.Mode != "*" && (p.Generic || !ir.IsCopy(p.Type) || p.Type.Kind() == ir.KStruct) {
		prefix := "&"
		if p.Mode == "&" {
			prefix = "&mut "
		}
		return prefix + e.readPlace(x)
	}
	if _, ok := p.Type.(*ir.Function); ok {
		if p.CallbackPattern != nil {
			return e.callbackArgument(x, p)
		}
		if p.Mode == "*" {
			return e.expr(x, owned)
		}
		prefix := "&"
		if p.Mode == "&" {
			prefix = "&mut "
		}
		if ref, ok := x.(*ir.VarRef); ok && ref.Var.Param && ref.Var.Mode != "*" {
			return e.varName(ref.Var)
		}
		if p.Awaitable {
			prefix += "*"
		}
		return prefix + "(" + e.expr(x, natural) + ")"
	}
	if u, ok := x.(*ir.UnionValue); ok && p.Mode != "*" && u.X != nil {
		code := e.declarationName(u.Union) + "::" + unionCase(u.Index) + "(" + e.copyExpr(u.X) + ")"
		if ir.IsCopy(p.Type) {
			return code
		}
		return "&(" + code + ")"
	}
	if p.Generic && p.Mode != "*" {
		if ref, ok := x.(*ir.VarRef); ok && ref.Var.Param && ref.Var.Mode == "&" && ref.Type().Kind() != ir.KInterface && !ir.IsCopy(ref.Type()) {
			return e.varName(ref.Var)
		}
		if call, ok := x.(*ir.Call); ok && call.Func.ReturnBorrow != nil && !ir.IsCopy(x.Type()) &&
			!ir.IsText(x.Type()) && x.Type().Kind() != ir.KArray && x.Type().Kind() != ir.KInterface {
			return e.expr(call, view)
		}
		if ref, ok := x.(*ir.VarRef); ok && ref.Var.IsView && ir.IsText(x.Type()) {
			return "&(" + e.copyExpr(x) + ")"
		}
		prefix := "&"
		if p.Mode == "&" {
			prefix = "&mut "
		}
		if ref, ok := x.(*ir.VarRef); ok && (ref.Var.IsView || ref.Var.Borrowed || ref.Var.Param && ref.Var.Mode != "*") {
			if ref.Var.Borrowed || ref.Var.Generic || ref.Var.Type.Kind() == ir.KStruct || ir.IsFixedArray(ref.Type()) || ir.IsOwned(ref.Type()) && !ir.IsText(ref.Type()) && ref.Type().Kind() != ir.KArray && ref.Type().Kind() != ir.KInterface {
				if ref.Var.MixedView {
					return e.expr(x, view)
				}
				return e.varName(ref.Var)
			}
			return prefix + "(" + e.copyExpr(x) + ")"
		}
		if _, ok := x.(*ir.VarRef); ok {
			return prefix + "(" + e.readPlace(x) + ")"
		}
		if _, ok := x.(*ir.FieldRef); ok {
			return prefix + "(" + e.readPlace(x) + ")"
		}
		if _, ok := x.(*ir.Index); ok {
			return prefix + "(" + e.readPlace(x) + ")"
		}
		return prefix + "(" + e.copyExpr(x) + ")"
	}
	if p.Type.Kind() == ir.KInterface && p.Type != ir.UTF {
		return e.interfaceArgument(x, p)
	}
	if temp, ok := x.(*ir.MutableTemp); ok {
		return "&mut (" + e.expr(temp.X, owned) + ")"
	}
	if ir.IsCopy(p.Type) && p.Type.Kind() != ir.KStruct {
		return e.expr(x, natural)
	}
	if p.Mode == "*" {
		return e.expr(x, owned)
	}
	if p.Mode == "" && (p.Type.Kind() == ir.KOptional || p.Type.Kind() == ir.KTuple) {
		return e.expr(x, view)
	}
	if (ir.IsText(p.Type) || p.Type.Kind() == ir.KArray) && p.Mode == "" {
		return e.expr(x, view)
	}
	prefix := "&"
	if p.Mode == "&" {
		prefix = "&mut "
	}
	if ref, ok := x.(*ir.VarRef); ok && (ref.Var.Borrowed || ref.Var.Param && ref.Var.Mode != "*") {
		if p.Mode == "" && ref.Var.Mode == "" {
			return e.varName(ref.Var)
		}
		return prefix + "*" + e.varName(ref.Var)
	}
	if _, ok := x.(*ir.Unwrap); ok {
		if p.Mode == "&" {
			return e.place(x)
		}
		if !ir.IsCopy(x.Type()) {
			return e.expr(x, natural)
		}
	}
	if p.Mode == "&" {
		return prefix + e.place(x)
	}
	return prefix + e.postfixBase(x)
}

// copyExpr conserva el origen al construir un valor para una llamada prestada.
func (e *emitter) copyExpr(x ir.Expr) string {
	if x.Type() == ir.UTF {
		return e.textOwned(e.utfView(x), x.Type())
	}
	if ir.IsText(x.Type()) && x.Type() != ir.String {
		return e.textOwned(e.expr(x, view), x.Type())
	}
	if i, ok := x.Type().(*ir.Interface); ok {
		if r, ok := x.(*ir.VarRef); ok && r.Var.Param && r.Var.Mode != "*" {
			return e.varName(r.Var) + "." + e.interfaceClone(i) + "()"
		}
	}
	if ir.IsCopy(x.Type()) {
		return e.expr(x, owned)
	}
	if x.Type() == ir.String {
		return "(" + e.expr(x, view) + ").to_string()"
	}
	if x.Type().Kind() == ir.KArray {
		if ir.IsFixedArray(x.Type()) {
			return "(" + e.expr(x, view) + ").clone()"
		}
		return "(" + e.expr(x, view) + ").to_vec()"
	}
	switch x := x.(type) {
	case *ir.Some:
		return e.some + "(" + e.copyExpr(x.X) + ")"
	case *ir.GroupValue:
		var elems []string
		for _, elem := range x.Elems {
			elems = append(elems, e.copyExpr(elem))
		}
		return tupleCode(elems)
	case *ir.TupleValue:
		var elems []string
		for _, elem := range x.Elems {
			elems = append(elems, e.copyExpr(elem))
		}
		return "(" + strings.Join(elems, ", ") + ")"
	case *ir.VarRef:
		if x.Var.Borrowed || x.Var.Param && x.Var.Mode != "*" {
			return "(*" + e.varName(x.Var) + ").clone()"
		}
		return "(*(&" + e.varName(x.Var) + ")).clone()"
	case *ir.FieldRef, *ir.Index:
		return "(" + e.readPlace(x) + ").clone()"
	case *ir.Unwrap:
		return "(*(" + e.expr(x, view) + ")).clone()"
	}
	return e.expr(x, owned)
}

func constText(x *ir.Const) string {
	if x.T == ir.Rune {
		r := []rune(x.Text)[0]
		return fmt.Sprintf("'\\u{%x}'", r)
	}
	switch {
	case x.T == ir.Bool, x.T == ir.I32, x.T == ir.F64 && !x.FromInt:
		return x.Text
	}
	return x.Text + x.T.String() // 42i64, 1f64, 3.5f32
}

func arrayAdapt(code string, c ctx) string {
	if c == view {
		return "&(" + code + ")"
	}
	return code
}

func (e *emitter) readPlace(x ir.Expr) string { return e.placeMode(x, false) }
func (e *emitter) place(x ir.Expr) string     { return e.placeMode(x, true) }

func (e *emitter) placeMode(x ir.Expr, mutable bool) string {
	switch x := x.(type) {
	case *ir.SharedAccess:
		return e.sharedPlace(x, mutable)
	case *ir.VarRef:
		if x.Var.InitiallyOwned && mutable {
			return "(*(" + e.varName(x.Var) + ").as_mut().err().unwrap())"
		}
		if x.Var.MixedView && !mutable {
			return e.expr(x, view)
		}
		return e.varName(x.Var)
	case *ir.Unwrap:
		method := "as_ref"
		if mutable {
			method = "as_mut"
		}
		return "(" + e.expr(x.X, natural) + ")." + method + "().unwrap()"
	case *ir.FieldRef:
		if fields, ok := e.disposableView(x.X); ok {
			return e.fieldPlace(fields, x.X.Type(), x.Field, mutable)
		}
		return e.fieldPlace(e.placeMode(x.X, mutable), x.X.Type(), x.Field, mutable)
	case *ir.Index:
		if !mutable && (ir.IsText(x.X.Type()) || x.X.Type() == ir.TextRunes) {
			return e.expr(x, natural)
		}
		base := e.placeMode(x.X, mutable)
		index := "(" + e.expr(x.At, natural) + ") as usize"
		return "(" + base + ")[" + index + "]"
	default:
		return e.expr(x, natural)
	}
}

func (e *emitter) temp() string { return e.fresh("tmp") }

func (e *emitter) collectNames(b *ir.Block) {
	for _, s := range b.Stmts {
		switch s := s.(type) {
		case *ir.Let:
			e.names[s.Var.Name] = true
		case *ir.Block:
			e.collectNames(s)
		case *ir.If:
			e.collectNames(s.Then)
			if s.Else != nil {
				e.collectNames(&ir.Block{Stmts: []ir.Stmt{s.Else}})
			}
		case *ir.Loop:
			if s.Var != nil {
				e.names[s.Var.Name] = true
			}
			if s.Key != nil {
				e.names[s.Key.Name] = true
			}
			e.collectNames(s.Body)
		}
	}
}

// stagePlace evalúa los índices de afuera hacia adentro antes del préstamo exclusivo.
func (e *emitter) stagePlace(x ir.Expr) string {
	if f, ok := x.(*ir.FieldRef); ok {
		return e.fieldPlace(e.stagePlace(f.X), f.X.Type(), f.Field, true)
	}
	if index, ok := x.(*ir.Index); ok {
		base := e.stagePlace(index.X)
		idx := e.temp()
		e.line("let %s = (%s) as usize;", idx, e.expr(index.At, natural))
		place := "(" + base + ")[" + idx + "]"
		e.line("let _ = &(%s);", place)
		return place
	}
	return e.place(x)
}

func (e *emitter) placeCode(x ir.Expr) (string, string) {
	if f, ok := x.(*ir.FieldRef); ok {
		code, base := e.placeCode(f.X)
		return code, e.fieldPlace(base, f.X.Type(), f.Field, true)
	}
	if index, ok := x.(*ir.Index); ok {
		code, base := e.placeCode(index.X)
		idx := e.temp()
		code += "let " + idx + " = (" + e.expr(index.At, natural) + ") as usize; "
		place := "(" + base + ")[" + idx + "]"
		code += "let _ = &(" + place + "); "
		return code, place
	}
	return "", e.place(x)
}

func (e *emitter) collectionReceiverPlace(x ir.Expr, method string) (string, string) {
	code, place := e.placeCode(x)
	ref, isVar := x.(*ir.VarRef)
	if isVar && ref.Var.Param && ref.Var.Mode == "&" {
		return code, "*(" + place + ")"
	}
	switch method {
	case "pop", "popStart", "popAt", "tryPop", "tryPopStart", "copyFrom":
		// An optional call or a narrowed optional already holds the exclusive reference.
		if _, unwrapped := x.(*ir.Unwrap); unwrapped || isVar && (ref.Var.Borrowed || method == "copyFrom" && ref.Var.MutableView) {
			return code, "*(" + place + ")"
		}
	}
	return code, place
}

func indexedPlace(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.Index:
		return true
	case *ir.FieldRef:
		return indexedPlace(x.X)
	}
	return false
}

func (e *emitter) indexedAssign(place ir.Expr, op string, value ir.Expr) {
	if index, ok := place.(*ir.Index); ok && ir.IsText(index.X.Type()) {
		suffix := "8"
		if index.X.Type() == ir.Utf16 {
			suffix = "16"
		}
		if index.X.Type() == ir.Utf32 {
			suffix = "32"
		}
		v, i := e.temp(), e.temp()
		e.line("{")
		e.ind++
		code, base := e.placeCode(index.X)
		if ref, ok := index.X.(*ir.VarRef); ok && ref.Var.Param && ref.Var.Mode == "&" {
			base = "*(" + base + ")"
		}
		if op != "=" {
			if code != "" {
				e.line("%s", strings.TrimSpace(code))
				code = ""
			}
			e.line("let %s = (%s) as usize;", i, e.expr(index.At, natural))
			unit := e.textUnitAt("&("+base+")", i, index.X.Type())
			e.line("let %s = %s %s (%s);", v, unit, strings.TrimSuffix(op, "="), e.expr(value, natural))
		} else {
			e.line("let %s = %s;", v, e.expr(value, natural))
			e.line("let %s = (%s) as usize;", i, e.expr(index.At, natural))
		}
		if _, generic := index.X.Type().(*ir.TypeParam); generic {
			e.line("%s crate::"+e.textModule+"::Utf::text_set(&mut (%s), %s, %s);", code, base, i, v)
			e.ind--
			e.line("}")
			return
		}
		e.line("%s crate::"+e.textModule+"::set%s(&mut (%s), %s, %s);", code, suffix, base, i, v)
		e.ind--
		e.line("}")
		return
	}

	e.line("{")
	e.ind++
	v := e.temp()
	var target string
	if op != "=" {
		target = e.stagePlace(place)
	}
	if op == "+=" && place.Type() == ir.String {
		value = &ir.Clone{X: value}
	}
	e.line("let %s = %s;", v, e.expr(value, owned))
	if op == "=" {
		target = e.stagePlace(place)
	}
	if op == "+=" && place.Type() == ir.String {
		v = "&" + v
	}
	e.line("%s %s %s;", target, op, v)
	e.ind--
	e.line("}")
}

func tupleItems(xs []string) string {
	s := strings.Join(xs, ", ")
	if len(xs) == 1 {
		s += ","
	}
	return s
}
func tupleCode(xs []string) string { return "(" + tupleItems(xs) + ")" }

func (e *emitter) declIdent(d ir.Declaration) string {
	if d == e.errorInterface {
		return e.errorTrait
	}
	if st, ok := d.(*ir.Struct); ok {
		if st.Base != nil {
			st = st.Base
		}
		if name := e.structNames[st]; name != "" {
			return ident(name)
		}
	}
	return e.symbolName(d)
}
