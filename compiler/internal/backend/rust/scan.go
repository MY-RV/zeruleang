// Escaneo previo del programa IR: soporte de runtime y reserva de nombres.
package rust

import (
	"fmt"
	"maps"

	"github.com/my-rv/zeruleang/compiler/internal/adapter"
	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// Estado de un recorrido. Solo el plan se conserva para emitir.
type scanState struct {
	*plan
	seen            map[ir.Type]bool
	seenLists       map[*ir.TypeList]bool
	plainDeferSites map[*ir.Defer]bool
	takenFields     []*ir.FieldRef
	asmScope        asmTargets
	scanning        *ir.Func
	references      []*ir.Func
	truth           truthRequirements
	insideChecked   bool

	// Las copias checked comparten el cuerpo y los mismos adaptadores.
	clones []*ir.Function

	// Solo las funciones que esperan propagan futuros locales.
	waiting *ir.Func
	local   []*ir.Func
	callers map[*ir.Func][]*ir.Func
}

// scan detecta el soporte necesario y reserva nombres antes de crear temporales.
func (e *plan) scan(p *ir.Program) {
	s := &scanState{
		plan:            e,
		seen:            map[ir.Type]bool{},
		seenLists:       map[*ir.TypeList]bool{},
		plainDeferSites: map[*ir.Defer]bool{},
		asmScope:        asmAll,
		callers:         map[*ir.Func][]*ir.Func{},
	}
	s.scanDeclarations(p)
	s.scanFunctions(p)
	s.finish()
}

func (e *scanState) scanDeclarations(p *ir.Program) {
	for _, m := range p.Modules {
		if m.Package == ir.MemoryModule {
			e.needsZrrt = true
		}
		for _, imp := range m.Imports {
			e.reserved.names[imp.Name] = true
		}
	}
	if len(p.Enums) > 0 {
		e.usesError = true
	}
	// Los tipos guardados en un static deben ser Sync aun sin tareas.
	for _, m := range p.Modules {
		for _, g := range m.Globals {
			e.needsZrrt = true
			e.scanVariable(g.Var)
			e.scanExpr(g.Value)
		}
	}
	e.globalTypes = maps.Clone(e.seen)
	for _, i := range p.Interfaces {
		if i != e.errorInterface || len(i.Implementors) != 0 {
			e.scanType(i)
		}
	}
	for _, u := range p.Unions {
		if !mathConstraintUnion(u) {
			e.scanType(u)
		}
	}
	for _, en := range p.Enums {
		e.reserved.names[en.Name] = true
		e.scanType(en.ValueType)
		for _, ec := range en.Cases {
			e.reserved.names[ec.Name] = true
			e.scanExpr(ec.Value)
		}
	}
	for _, st := range p.Structs {
		if ir.IsHandleType(st) || mathNamespace(st) {
			continue
		}
		e.reserved.names[st.Name] = true
		e.scanType(st)
		e.planLentParams(st)
	}
}

func (e *scanState) scanFunctions(p *ir.Program) {
	// CheckProgram incluye los métodos por defecto en p.Funcs. Una IR
	// construida directamente también puede traerlos solo en el módulo.
	scanned := map[*ir.Func]bool{}
	for _, f := range p.Funcs {
		if ir.NextElement(f) != nil || f.Name == "[iterator]" && ir.LazyCursorElem(f.Ret) == nil {
			e.usesIterator = true
		}
		if ir.FuncWaits(f) {
			e.waiting = f
		}
		e.scanFunc(f)
		scanned[f] = true
		e.waiting = nil
	}
	for _, m := range p.Modules {
		for _, f := range m.Defaults {
			if !scanned[f] {
				e.scanFunc(f)
				scanned[f] = true
			}
		}
	}
}

func (e *scanState) scanFunc(f *ir.Func) {
	if _, inline := f.Bridge.(*adapter.Call); inline || f.IsMathDeclaration() {
		return
	}
	if f.Bridge != nil && f.Bridge.Waits() {
		e.usesAsyncBridge = true
		e.usesTasks, e.usesRuntime, e.usesRaise, e.usesError = true, true, true, true
	}
	for _, p := range f.TypeParams {
		e.scanType(p)
	}
	for _, p := range f.ReceiverParams {
		e.scanType(p)
	}
	e.reserved.names[f.Name] = true
	e.scanVariable(f.Receiver)
	e.scanType(f.Ret)
	for _, param := range f.Params {
		e.scanVariable(param)
	}
	e.clones = nil
	if f.Name == "main" && f.Owner == nil && f.Ret == ir.I32 {
		e.usesRuntime = true
	}
	e.scanning = f
	e.scanStmt(f.Body)
	e.scanning = nil
	if len(e.clones) > 0 {
		e.cloneSignatures[f.Body] = distinctSignatures(e.clones)
	}
}

func (e *scanState) finish() {
	e.truthTypes = e.truth.resolve(e.seen)
	if e.checkedInvoke {
		for _, f := range e.references {
			if needsCheckedVariant(baseFunc(f).Body) {
				e.checkedVariant(f)
			}
		}
	}
	if e.usesYield && e.usesAwaitable {
		e.localFutures = callbackFutures(e.callers, e.local)
	}
	for _, field := range e.takenFields {
		if e.movableField(field.X.Type(), field.Field) {
			markFieldOwnerMutable(field.X)
		}
	}
}

func (e *scanState) scanVariable(v *ir.Var) {
	if v != nil {
		e.usesUTFMut = e.usesUTFMut || utfMutableParam(v)
		e.reserved.names[v.Name] = true
		if u, ok := v.Type.(*ir.Union); ok && v.ContainerViews != nil {
			if e.unionStorage == nil {
				e.unionStorage = make(map[*ir.Union]*ir.Union)
			}
			e.unionStorage[u] = &ir.Union{Module: u.Module}
		}
		e.scanType(v.Type)
	}
}

func (e *scanState) recordCall(fn *ir.Func) {
	for i, p := range baseFunc(fn).TypeParams {
		if i < len(fn.TypeArgs) && p.Has("Hashable") && p.ListMembers() == nil {
			e.compareParts(fn.TypeArgs[i], true)
		}
		if i < len(fn.TypeArgs) && p.Has("Equatable") && ir.ComparesByParts(fn.TypeArgs[i]) {
			e.compareParts(fn.TypeArgs[i], false)
		}
	}
	e.truth.recordCall(fn)
	if e.waiting != nil {
		base := baseFunc(fn)
		e.callers[base] = append(e.callers[base], e.waiting)
	}
}

// Tareas, generadores y arrows ejecutan sus cuerpos por separado.
func (e *scanState) nestedBody(body *ir.Block) {
	outer, checked := e.waiting, e.insideChecked
	e.waiting, e.insideChecked = nil, false
	e.scanStmt(body)
	e.waiting, e.insideChecked = outer, checked
}

func (e *scanState) scanType(t ir.Type) {
	if t == ir.CancelToken || t == ir.LockToken || ir.IsKeyType(t) {
		e.needsZrrt = true
	}
	if t == ir.UTF {
		e.usesErasedUTF = true
	}
	if ir.IsText(t) && t != ir.String || t == ir.TextRunes {
		e.usesText = true
	}
	if t == nil || e.seen[t] {
		return
	}
	e.seen[t] = true
	if ir.IsError(t) {
		e.usesError = true
	}
	switch t := t.(type) {
	case *ir.Basic, *ir.TextUnitType, ir.ArrayLength, *ir.Enum:
		// Sin hijos. Las declaraciones de enum se recorren aparte.
	case *ir.Exclusive:
		e.scanType(t.Elem)
	case *ir.Uninit:
		e.needsZrrt = true
		e.scanType(t.Elem)
	case *ir.Owner:
		e.needsZrrt = true
		e.scanType(t.Elem)
	case *ir.Pointer:
		e.needsZrrt = true
		e.scanType(t.Elem)
	case *ir.TimeType:
		e.usesTime, e.usesRuntime = true, true
		e.usesDates = e.usesDates || t == ir.DateTime
	case *ir.Function:
		e.usesLending = e.usesLending || t.LendsCapture
		e.scanType(t.Ret)
		for _, p := range t.Params {
			e.usesUTFMut = e.usesUTFMut || utfMutableParam(p)
			e.scanType(p.Type)
		}
	case *ir.Interface:
		e.scanInterface(t)
	case *ir.Union:
		e.reserved.names[t.Name] = true
		for _, m := range t.Members {
			e.scanType(m.Type)
		}
	case *ir.Yield:
		e.usesYield, e.usesTasks, e.usesRuntime, e.usesRaise, e.usesError = true, true, true, true, true
		e.scanType(t.Elem)
	case *ir.Async:
		e.usesTasks, e.usesRuntime, e.usesRaise, e.usesError = true, true, true, true
		e.scanType(t.Elem)
	case *ir.Iterator:
		e.usesIterator = true
		e.scanType(t.Elem)
	case *ir.TypeParam:
		e.scanTypeParam(t)
	case *ir.Result:
		e.usesError, e.usesResult = true, true
		e.scanType(t.Elem)
	case *ir.Optional:
		e.scanType(t.Elem)
	case *ir.Group:
		for _, t := range t.Types {
			e.scanType(t)
		}
	case *ir.Tuple:
		for _, elem := range t.Elems {
			e.scanType(elem)
		}
	case *ir.Array:
		e.scanType(t.Elem)
		e.scanType(t.Len)
	case *ir.Struct:
		e.usesMathNamespace = e.usesMathNamespace || mathNamespace(t)
		e.scanStruct(t)
	default:
		panic(fmt.Sprintf("scan type %T", t))
	}
}

func (e *scanState) scanExpr(x ir.Expr) {
	if x == nil {
		return
	}
	e.scanType(x.Type())
	ir.ProtocolCalls(x, e.recordCall)
	switch x := x.(type) {
	case *ir.Const, *ir.Str, *ir.Nil, *ir.EnumCase, *ir.EnumValues, *ir.AsmArch, *ir.AsmHas:
		// Basta con registrar el tipo.
	case *ir.AsmExec:
		e.scanAsmExec(x)
	case *ir.PointerCall:
		e.scanExpr(x.X)
		for _, arg := range x.Args {
			e.scanExpr(arg)
		}
	case *ir.RawMem:
		if x.Name == "at" {
			e.usesRuntime = true // dirección nula
		}
		e.scanExpr(x.Receiver)
		e.scanExpr(x.Arg)
	case *ir.Address:
		e.scanExpr(x.X)
	case *ir.Deref:
		e.scanExpr(x.X)
	case *ir.HandleNew:
		e.scanExpr(x.X)
	case *ir.ActiveField:
		e.scanExpr(x.X)
	case *ir.ManualLock:
		e.scanManualLock(x)
	case *ir.Poison:
		e.scanExpr(x.X)
	case *ir.LockKeys:
		e.scanLockKeys(x)
	case *ir.Lock:
		e.scanLock(x)
	case *ir.Generator:
		for _, capture := range x.Captures {
			e.scanVariable(capture)
		}
		e.nestedBody(x.Body)
	case *ir.Task:
		e.scanTask(x)
	case *ir.TaskJoin:
		e.scanTaskJoin(x)
	case *ir.CancelCall:
		e.scanExpr(x.Receiver)
	case *ir.AtomicCall:
		if x.Name == "waitWhileEq" && !x.Blocking {
			e.usesTasks, e.usesRuntime, e.usesRaise, e.usesError = true, true, true, true
		}
		e.scanExpr(x.Receiver)
		e.scanExpr(x.Arg)
	case *ir.TimeCall:
		e.usesMonotonic = e.usesMonotonic || x.T == ir.Instant
		e.usesCalendar = e.usesCalendar || x.T == ir.DateTime && x.X == nil
		e.usesTime = e.usesTime || ir.IsTime(x.T)
		e.usesWideTimeInt = e.usesWideTimeInt || ir.IsTime(x.T) && x.X != nil && x.X.Type() == ir.U128
		e.scanExpr(x.X)
	case *ir.DateCall:
		e.usesTime, e.usesDates, e.usesRuntime = true, true, true
		e.usesError = e.usesError || x.T.Kind() == ir.KResult
		e.scanExpr(x.X)
		for _, arg := range x.Args {
			e.scanExpr(arg)
		}
	case *ir.TaskSleep:
		e.usesThreadSleep = e.usesThreadSleep || x.Thread
		e.usesAsyncSleep = e.usesAsyncSleep || !x.Thread
		e.scanExpr(x.Duration)
	case *ir.TaskUntil:
		e.usesTime, e.usesUntil = true, true
		e.usesCancelUntil = e.usesCancelUntil || x.Cancel != nil
		e.scanExpr(x.Condition)
		e.scanExpr(x.Timeout)
		e.scanExpr(x.Cancel)
	case *ir.TaskCombine:
		e.usesBoundCombiners = e.usesBoundCombiners || x.ThreadBound
		e.scanExpr(x.X)
	case *ir.CompositeText:
		e.formats = append(e.formats, x.Format)
		for _, leaf := range x.Format.Calls {
			e.recordCall(leaf.Method)
		}
		e.scanExpr(x.X)
	case *ir.Stringify:
		if textableMethod(x.Method) {
			e.printMethods = append(e.printMethods, x)
		}
		e.scanExpr(x.X)
	case *ir.UnionTest:
		e.scanExpr(x.X)
		e.scanExpr(x.Value)
	case *ir.NumberWiden:
		e.scanExpr(x.X)
	case *ir.ResultOpen:
		e.scanExpr(x.X)
	case *ir.ResultValue:
		e.scanExpr(x.X)
	case *ir.NumberLookup:
		e.usesError = true
		e.scanExpr(x.X)
	case *ir.UnionLookup:
		e.usesError = true
		e.scanExpr(x.X)
	case *ir.UnionValue:
		e.scanExpr(x.X)
	case *ir.UnionConvert:
		e.scanExpr(x.X)
	case *ir.InterfaceValue:
		e.scanType(x.Interface)
		e.scanExpr(x.X)
	case *ir.IteratorValue:
		e.scanExpr(x.X)
	case *ir.Raise:
		e.usesRuntime = true
		e.usesRaise = true
		e.usesErrorRaise = e.usesErrorRaise || ir.IsError(x.X.Type())
		e.scanExpr(x.X)
	case *ir.Checked:
		e.scanChecked(x)
	case *ir.OptionalField:
		e.scanExpr(x.X)
	case *ir.OptionalCall:
		e.scanExpr(x.X)
		e.scanVariable(x.Bind)
		e.scanExpr(x.Body)
	case *ir.MutableTemp:
		e.scanExpr(x.X)
	case *ir.GroupViews:
		e.scanExpr(x.Call)
	case *ir.ViewValue:
		e.scanExpr(x.X)
	case *ir.ViewBlock:
		e.scanExpr(x.X)
	case *ir.BlockExpr:
		e.scanStmt(x.Body)
	case *ir.GroupValue:
		for _, v := range x.Elems {
			e.scanExpr(v)
		}
	case *ir.EnumLookup:
		e.scanExpr(x.X)
	case *ir.ReadLine:
		e.usesStdi, e.usesRuntime, e.usesRaise = true, true, true
	case *ir.GetResult:
		e.usesError = true
		e.scanExpr(x.X)
	case *ir.MissingError:
		e.usesError = true
	case *ir.ProcessCall:
		e.usesProcess = e.usesProcess || x.Name != "exit"
		e.usesRuntime = e.usesRuntime || x.Name != "exit"
		e.scanExpr(x.Arg)
	case *ir.EnumData:
		e.scanExpr(x.X)
	case *ir.Switch:
		e.scanSwitch(x)
	case *ir.MemCreate:
		e.needsZrrt = true
		e.scanExpr(x.Receiver)
		e.scanExpr(x.Value)
	case *ir.MemAlloc:
		e.scanMemAlloc(x)
	case *ir.ArrayNew:
		e.scanType(x.T)
		e.scanExpr(x.Cap)
		e.scanExpr(x.Len)
		e.scanExpr(x.Fill)
	case *ir.ArrayCall:
		e.scanArrayCall(x)
	case *ir.IterableCall:
		if (x.Name == "contains" || x.Name == "indexOf") && x.Equality == nil && (ir.ComparesByParts(x.Elem) || ir.IsCollectionView(x.X.Type())) {
			e.compareParts(x.Elem, false)
		}
		e.scanType(x.T)
		e.scanType(x.Elem)
		e.scanExpr(x.X)
		e.scanExpr(x.Arg)
	case *ir.ArrayLit:
		for _, elem := range x.Elems {
			e.scanExpr(elem)
		}
	case *ir.Slice:
		e.scanSlice(x)
	case *ir.StringCall:
		e.scanTextCall(x)
	case *ir.ConstantRef:
		if x.Decl.Value != nil {
			e.scanExpr(x.Decl.Value)
		}
	case *ir.Index:
		e.usesRuntime = true
		e.scanExpr(x.X)
		e.scanExpr(x.At)
	case *ir.Len:
		e.scanExpr(x.X)
	case *ir.Push:
		e.scanExpr(x.X)
		e.scanExpr(x.Value)
	case *ir.FieldRef:
		e.scanFieldRef(x)
	case *ir.StructLit:
		for _, field := range x.Fields {
			e.scanExpr(field.Value)
		}
	case *ir.VarRef:
		if x.Var.CloneCallback {
			e.cloneCallback(x.Type())
		}
		e.scanVariable(x.Var)
	case *ir.Interp:
		for _, part := range x.Parts {
			e.scanExpr(part.Expr)
		}
	case *ir.Binary:
		e.scanBinary(x)
	case *ir.Unary:
		if x.Op == "~" && x.Type().Kind() == ir.KTypeParam {
			e.usesGenericBits = true
		}
		if x.Op == "-" && ir.IsInt(x.Type()) {
			e.usesRuntime = true
		}
		e.scanExpr(x.X)
	case *ir.Arrow:
		e.scanArrow(x)
	case *ir.FuncRef:
		e.scanFuncRef(x)
	case *ir.Invoke:
		e.scanInvoke(x)
	case *ir.Coalesce:
		e.scanExpr(x.X)
		e.scanExpr(x.Y)
	case *ir.Call:
		e.scanCall(x)
	case *ir.Cond:
		e.scanExpr(x.C)
		e.scanExpr(x.A)
		e.scanExpr(x.B)
	case *ir.Clone:
		e.scanClone(x)
	case *ir.Some:
		e.scanExpr(x.X)
	case *ir.Unwrap:
		e.usesRuntime = true
		e.scanExpr(x.X)
	case *ir.OptionalTruth:
		e.scanExpr(x.X)
	case *ir.AlwaysTrue:
		e.scanExpr(x.X)
	case *ir.ChoiceTruth:
		e.truth.recordCondition(x.X.Type())
		e.scanExpr(x.X)
	case *ir.HasValue:
		e.scanExpr(x.X)
	case *ir.ErrorValue:
		e.scanExpr(x.Msg)
	case *ir.VariadicArgs:
		e.scanVariadicArgs(x)
	case *ir.TupleValue:
		for _, elem := range x.Elems {
			e.scanExpr(elem)
		}
	default:
		panic(fmt.Sprintf("scan expr %T", x))
	}
}

func (e *scanState) scanStmt(s ir.Stmt) {
	ir.ProtocolCalls(s, e.recordCall)
	switch s := s.(type) {
	case *ir.YieldStmt:
		e.scanExpr(s.Value)
	case *ir.Defer:
		e.scanDefer(s)
	case *ir.Sequence:
		for _, child := range s.Stmts {
			e.scanStmt(child)
		}
	case *ir.Switch:
		e.scanExpr(s)
	case *ir.Block:
		e.scanBlock(s)
	case *ir.PointerAssign:
		if s.Protocol == nil {
			e.scanBits(s.Op, s.Target.Type(), s.Value)
		}
		e.scanExpr(s.Target)
		e.scanExpr(s.Value)
	case *ir.Let:
		e.scanVariable(s.Var)
		if s.Var.Delayed && s.Var.Name != "_" {
			e.usesDelayed, e.usesRuntime = true, true
		}
		e.scanExpr(s.Value)
	case *ir.Assign:
		if s.Protocol == nil {
			e.scanBits(s.Op, s.Var.Type, s.Value)
		}
		if s.Op != "=" && ir.IsInt(s.Var.Type) {
			e.usesRuntime = true
		}
		e.scanVariable(s.Var)
		e.scanExpr(s.Value)
	case *ir.IndexAssign:
		if s.Protocol == nil {
			e.scanBits(s.Op, s.Target.Type(), s.Value)
		}
		if index, ok := s.Target.(*ir.Index); ok && ir.IsText(index.X.Type()) {
			e.usesText = true
		}
		e.scanExpr(s.Target)
		e.scanExpr(s.Value)
	case *ir.FieldAssign:
		if s.Protocol == nil {
			e.scanBits(s.Op, s.Target.Type(), s.Value)
		}
		if s.Op != "=" && ir.IsInt(s.Target.Type()) {
			e.usesRuntime = true
		}
		e.scanExpr(s.Target)
		e.scanExpr(s.Value)
	case *ir.Destructure:
		for _, v := range s.Vars {
			e.scanVariable(v)
		}
		e.scanExpr(s.Value)
	case *ir.ExprStmt:
		e.scanExpr(s.X)
	case *ir.Return:
		if s.Label != "" {
			e.targetLabels[s.Label] = true
		}
		e.scanExpr(s.Value)
	case *ir.If:
		e.scanExpr(s.Cond)
		e.scanStmt(s.Then)
		if s.Else != nil {
			e.scanStmt(s.Else)
		}
	case *ir.Loop:
		e.scanLoop(s)
	case *ir.Break:
		if s.Label != "" {
			e.targetLabels[s.Label] = true
		}
	case *ir.Continue:
		if s.Label != "" {
			e.targetLabels[s.Label] = true
		}
	case *ir.Print:
		e.scanExpr(s.Arg)
	default:
		panic(fmt.Sprintf("scan stmt %T", s))
	}
}
