// Escaneo previo del programa IR: soporte de runtime y reserva de nombres.
package rust

import (
	"fmt"
	"maps"

	"github.com/my-rv/zeruleang/internal/adapter"
	"github.com/my-rv/zeruleang/internal/ir"
)

// scan detecta el soporte necesario y reserva nombres antes de crear temporales.
func (e *plan) scan(p *ir.Program) {
	names := e.reserved.names
	for _, m := range p.Modules {
		if m.Package == ir.MemoryModule {
			e.needsZrrt = true
		}
		for _, imp := range m.Imports {
			names[imp.Name] = true
		}
	}
	seen := map[ir.Type]bool{}
	plainDeferSites := map[*ir.Defer]bool{}
	var takenFields []*ir.FieldRef
	if len(p.Enums) > 0 {
		e.usesError = true
	}
	seenLists := map[*ir.TypeList]bool{}
	var typ func(ir.Type)
	typ = func(t ir.Type) {
		if t == ir.CancelToken || t == ir.LockToken || ir.IsKeyType(t) {
			e.needsZrrt = true
		}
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
		case *ir.Basic, *ir.TextUnitType, ir.ArrayLength, *ir.Enum:
			// Sin hijos. Las declaraciones de enum se recorren aparte.
		case *ir.Exclusive:
			typ(t.Elem)
		case *ir.Uninit:
			e.needsZrrt = true
			typ(t.Elem)
		case *ir.Owner:
			e.needsZrrt = true
			typ(t.Elem)
		case *ir.Pointer:
			e.needsZrrt = true
			typ(t.Elem)
		case *ir.TimeType:
			e.usesTime, e.usesRuntime = true, true
		case *ir.Function:
			e.usesLending = e.usesLending || t.LendsCapture
			typ(t.Ret)
			for _, p := range t.Params {
				e.usesUTFMut = e.usesUTFMut || utfMutableParam(p)
				typ(p.Type)
			}
		case *ir.Interface:
			names[t.Name] = true
			if t.Base != nil {
				e.usesGenericUTF = e.usesGenericUTF || instantiatedErasedUTF(t.Base.TypeParams, t.Args)
				typ(t.Base)
			}
			for _, a := range t.Args {
				typ(a)
			}
			for _, p := range t.TypeParams {
				typ(p)
			}
			for _, f := range t.Methods {
				names[f.Name] = true
				typ(f.Ret)
				for _, p := range f.Params {
					typ(p.Type)
				}
			}
		case *ir.Union:
			names[t.Name] = true
			for _, m := range t.Members {
				typ(m.Type)
			}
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
			names[t.Name] = true
			for _, b := range t.Constraints {
				if list := b.List; list != nil && !seenLists[list] {
					seenLists[list] = true
					e.typeLists = append(e.typeLists, list)
					for _, member := range list.Members {
						typ(member)
					}
				}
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
			for _, t := range t.Types {
				typ(t)
			}
		case *ir.Tuple:
			for _, elem := range t.Elems {
				typ(elem)
			}
		case *ir.Array:
			typ(t.Elem)
			typ(t.Len)
		case *ir.Struct:
			if t.Base != nil {
				e.usesGenericUTF = e.usesGenericUTF || instantiatedErasedUTF(t.Base.TypeParams, t.Args)
			}
			if ir.IsHandleType(t) {
				e.needsZrrt, e.usesHandles = true, true
				for _, arg := range t.Args {
					typ(arg)
				}
				return
			}
			if ir.IsAtomic(t) {
				e.usesAtomic, e.needsZrrt = true, true
			}
			for _, p := range t.TypeParams {
				typ(p)
			}
			for i, arg := range t.Args {
				if t.Base != nil && ir.ContainsExclusive(arg) {
					if e.exclusiveParams == nil {
						e.exclusiveParams = map[*ir.TypeParam]bool{}
					}
					e.exclusiveParams[t.Base.TypeParams[i]] = true
				}
				typ(arg)
			}
			for _, field := range t.Fields {
				typ(field.Type)
			}
		default:
			panic(fmt.Sprintf("scan type %T", t))
		}
	}
	variable := func(v *ir.Var) {
		if v != nil {
			e.usesUTFMut = e.usesUTFMut || utfMutableParam(v)
			names[v.Name] = true
			if u, ok := v.Type.(*ir.Union); ok && v.ContainerViews != nil {
				if e.unionStorage == nil {
					e.unionStorage = make(map[*ir.Union]*ir.Union)
				}
				e.unionStorage[u] = &ir.Union{Module: u.Module}
			}
			typ(v.Type)
		}
	}
	// Las copias checked comparten el cuerpo y los mismos adaptadores.
	var clones []*ir.Function
	cloneCallback := func(t ir.Type) {
		if fn, ok := t.(*ir.Function); ok {
			clones = append(clones, fn)
		}
	}
	var stmt func(ir.Stmt)
	var expr func(ir.Expr)
	asmScope := asmAll

	var scanning *ir.Func
	var references []*ir.Func
	truth := truthRequirements{}
	insideChecked := false
	requireClone := func(t ir.Type) {
		e.requireClone(t)
		if scanning == nil || scanning.Owner == nil {
			return
		}
		e.methodClones[scanning.Body] = append(e.methodClones[scanning.Body], implementationParams(t)...)
	}

	// Solo las funciones que esperan propagan futuros locales. Tareas,
	// generadores y arrows ejecutan sus cuerpos de forma independiente.
	var waiting *ir.Func
	var local []*ir.Func
	callers := map[*ir.Func][]*ir.Func{}
	call := func(fn *ir.Func) {
		truth.recordCall(fn)
		if waiting != nil {
			base := baseFunc(fn)
			callers[base] = append(callers[base], waiting)
		}
	}
	nestedBody := func(body *ir.Block) {
		outer, checked := waiting, insideChecked
		waiting, insideChecked = nil, false
		stmt(body)
		waiting, insideChecked = outer, checked
	}
	expr = func(x ir.Expr) {
		if x == nil {
			return
		}
		typ(x.Type())
		ir.ProtocolCalls(x, call)
		switch x := x.(type) {
		case *ir.Const, *ir.Str, *ir.Nil, *ir.EnumCase, *ir.EnumValues, *ir.AsmArch, *ir.AsmHas:
			// Basta con registrar el tipo.
		case *ir.AsmExec:
			if e.asmLexicalTargets == nil {
				e.asmLexicalTargets = make(map[*ir.AsmExec]asmTargets)
			}
			e.asmLexicalTargets[x] |= asmScope
			for _, arg := range x.Inputs {
				expr(arg)
			}
		case *ir.PointerCall:
			expr(x.X)
			for _, arg := range x.Args {
				expr(arg)
			}
		case *ir.RawMem:
			if x.Name == "at" {
				e.usesRuntime = true // dirección nula
			}
			expr(x.Receiver)
			expr(x.Arg)
		case *ir.Address:
			expr(x.X)
		case *ir.Deref:
			expr(x.X)
		case *ir.HandleNew:
			expr(x.X)
		case *ir.ActiveField:
			expr(x.X)
		case *ir.ManualLock:
			e.needsZrrt, e.usesHandles, e.usesError = true, true, true
			expr(x.Keys)
			expr(x.Options.Forward)
			expr(x.Options.Token)
			expr(x.Options.Immediate)
			expr(x.Options.PoisonedError)
			if u := x.Options.Until; u != nil {
				expr(u.Timeout)
				expr(u.Cancel)
				expr(u.Condition)
			}
		case *ir.Poison:
			expr(x.X)
		case *ir.LockKeys:
			e.needsZrrt, e.usesHandles = true, true
			for _, target := range x.Targets {
				expr(target.Expr())
				variable(target.Value)
				if target.Saved != "" {
					names[target.Saved] = true
				}
				if target.Address != nil {
					e.usesGlobalLocks = true
				}
			}
		case *ir.Lock:
			variable(x.Key)
			variable(x.Active)
			if u := x.Options.Until; u != nil {
				expr(u.Timeout)
				expr(u.Cancel)
				expr(u.Condition)
			}
			expr(x.Options.Immediate)
			expr(x.Options.PoisonedError)
			expr(x.Options.Token)
			if x.Token != nil {
				variable(x.Token)
			}
			for _, target := range x.Targets {
				expr(target.Expr())
				if target.Value != nil {
					variable(target.Value)
				}
				if target.Address != nil {
					e.usesGlobalLocks = true
				}
			}
			e.needsZrrt, e.usesHandles = true, true
			stmt(x.Body)
		case *ir.Generator:
			for _, capture := range x.Captures {
				variable(capture)
			}
			nestedBody(x.Body)
		case *ir.Task:
			e.usesAsyncTasks = e.usesAsyncTasks || !x.Thread
			e.usesFibers = e.usesFibers || x.Fiber
			for _, v := range x.Captures {
				variable(v)
			}
			nestedBody(x.Body)
		case *ir.TaskJoin:
			e.usesSharedTasks = e.usesSharedTasks || x.SharedResult != nil
			e.borrowedTaskWait = e.borrowedTaskWait || x.Borrowed && !x.Repeat && !x.Interruptible()
			e.usesTimedWait = e.usesTimedWait || x.Timeout != nil
			e.usesCancelWait = e.usesCancelWait || x.Cancel != nil
			expr(x.Timeout)
			expr(x.Cancel)
			expr(x.X)
		case *ir.CancelCall:
			expr(x.Receiver)
		case *ir.AtomicCall:
			if x.Name == "waitWhileEq" && !x.Blocking {
				e.usesTasks, e.usesRuntime, e.usesRaise, e.usesError = true, true, true, true
			}
			expr(x.Receiver)
			expr(x.Arg)
		case *ir.TimeCall:
			e.usesMonotonic = e.usesMonotonic || x.T == ir.Instant
			e.usesCalendar = e.usesCalendar || x.T == ir.DateTime
			e.usesWideTimeInt = e.usesWideTimeInt || x.T == ir.Time && x.X.Type() == ir.U128
			expr(x.X)
		case *ir.TaskSleep:
			e.usesThreadSleep = e.usesThreadSleep || x.Thread
			e.usesAsyncSleep = e.usesAsyncSleep || !x.Thread
			expr(x.Duration)
		case *ir.TaskUntil:
			e.usesTime, e.usesUntil = true, true
			e.usesCancelUntil = e.usesCancelUntil || x.Cancel != nil
			expr(x.Condition)
			expr(x.Timeout)
			expr(x.Cancel)
		case *ir.TaskCombine:
			e.usesBoundCombiners = e.usesBoundCombiners || x.ThreadBound
			expr(x.X)
		case *ir.CompositeText:
			e.formats = append(e.formats, x.Format)
			for _, leaf := range x.Format.Calls {
				call(leaf.Method)
			}
			expr(x.X)
		case *ir.Stringify:
			if stringableMethod(x.Method) {
				e.printMethods = append(e.printMethods, x)
			}
			expr(x.X)
		case *ir.UnionTest:
			expr(x.X)
			expr(x.Value)
		case *ir.NumberWiden:
			expr(x.X)
		case *ir.ResultOpen:
			expr(x.X)
		case *ir.ResultValue:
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
			prior := insideChecked
			insideChecked = true
			stmt(x.Body)
			insideChecked = prior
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
			branches := asmBranches(x)
			outer := asmScope
			for _, b := range x.Branches {
				if branches != nil {
					asmScope = branches[b] & outer
				}
				for _, k := range b.Keys {
					expr(k)
				}
				stmt(b.Body)
			}
			asmScope = outer
		case *ir.MemCreate:
			e.needsZrrt = true
			expr(x.Receiver)
			expr(x.Value)
		case *ir.MemAlloc:
			e.usesBuffers = e.usesBuffers || !ir.IsSystemMem(x.Receiver.Type())
			e.needsZrrt = true
			expr(x.Receiver)
			expr(x.Capacity)
			expr(x.Fill)
			expr(x.Map)
			if x.Fill != nil {
				requireClone(x.Elem)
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
			e.usesUTFMut = e.usesUTFMut || x.X.Type() == ir.UTF && utfMutation(x.Name)
			if textDecodeCall(x.Name) {
				e.usesTextDecode = true
				e.usesError = true
			}
			e.usesTextUnits = e.usesTextUnits || textUnitCall(x)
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
			if x.Var.CloneCallback {
				cloneCallback(x.Type())
			}
			variable(x.Var)
		case *ir.Interp:
			for _, part := range x.Parts {
				expr(part.Expr)
			}
		case *ir.Binary:
			if ir.IsInt(x.T) && !isCmp(x.Op) {
				e.usesRuntime = true
			}
			if x.T == ir.Time && x.Y.Type() == ir.U128 {
				e.usesWideTimeInt = true
			}
			expr(x.X)
			expr(x.Y)
		case *ir.Unary:
			if x.Op == "-" && ir.IsInt(x.Type()) {
				e.usesRuntime = true
			}
			expr(x.X)
		case *ir.Arrow:
			if x.CloneCallback {
				cloneCallback(x.T)
			}
			e.usesAwaitable = e.usesAwaitable || x.Awaitable
			for _, p := range x.Func.Params {
				variable(p)
			}
			nestedBody(x.Func.Body)
		case *ir.FuncRef:
			truth.recordCall(x.Func)
			references = append(references, x.Func)
			if x.CloneCallback {
				cloneCallback(x.T)
			}
			e.usesAwaitable = e.usesAwaitable || x.Awaitable
			typ(x.Func.Owner)
			for _, arg := range x.Func.TypeArgs {
				typ(arg)
			}
			e.usesGenericUTF = e.usesGenericUTF || usesErasedUTFInstantiation(x.Func)
			typ(x.T)
		case *ir.Invoke:
			if waiting != nil && x.Waits {
				local = append(local, waiting)
			}
			if x.Checked {
				e.checkedInvoke, e.usesChecked, e.usesRuntime = true, true, true
			}
			expr(x.Fun)
			for _, a := range x.Args {
				expr(a)
			}
		case *ir.Coalesce:
			expr(x.X)
			expr(x.Y)
		case *ir.Call:
			call(x.Func)
			if x.Func.IsNumberMethod() && x.Func.Name == "abs" && ir.IsSigned(x.Func.Owner) {
				e.usesRuntime = true
			}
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
			typ(x.Func.Owner)
			for _, arg := range x.Func.TypeArgs {
				typ(arg)
				requireClone(arg)
			}
			e.usesGenericUTF = e.usesGenericUTF || usesErasedUTFInstantiation(x.Func)
			if ir.FuncWaits(x.Func) {
				e.usesTasks, e.usesRuntime, e.usesRaise, e.usesError = true, true, true, true
			}
			if x.Checked {
				e.checkedTarget(x.Func)
			}
			expr(x.Receiver)
			for _, arg := range x.Args {
				expr(arg)
			}
		case *ir.Cond:
			expr(x.C)
			expr(x.A)
			expr(x.B)
		case *ir.Clone:
			requireClone(x.Type())
			if t, ok := x.Type().(*ir.Function); ok {
				e.usesCallbackClone = true
				clones = append(clones, t)
			}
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
			truth.recordCondition(x.X.Type())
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
		default:
			panic(fmt.Sprintf("scan expr %T", x))
		}
	}
	stmt = func(s ir.Stmt) {
		ir.ProtocolCalls(s, call)
		switch s := s.(type) {
		case *ir.YieldStmt:
			expr(s.Value)
		case *ir.Defer:
			if insideChecked {
				if e.checkedDefers == nil {
					e.checkedDefers = map[*ir.Defer]bool{}
				}
				e.checkedDefers[s] = true
			}
			if !plainDeferSites[s] {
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
			if len(s.Manual) > 0 {
				if e.manual == nil {
					e.manual = map[ir.Stmt]*ir.ManualRegion{}
				}
				maps.Copy(e.manual, s.Manual)
			}
			for _, action := range plainDeferActions(s, []string{s.Label}) {
				plainDeferSites[action] = true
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
		case *ir.PointerAssign:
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
			if index, ok := s.Target.(*ir.Index); ok && ir.IsText(index.X.Type()) {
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
			names[s.Label] = true
			variable(s.Var)
			variable(s.Key)
			// Las firmas seguían el orden de ir.Walk (Iter después de Body).
			// El escaneo de tipos mantiene Iter antes de Body.
			prior := clones
			clones = nil
			expr(s.Iter)
			iter := clones
			clones = prior
			expr(s.Cond)
			expr(s.Lo)
			expr(s.Hi)
			stmt(s.Body)
			clones = append(clones, iter...)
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
		default:
			panic(fmt.Sprintf("scan stmt %T", s))
		}
	}
	// Los tipos guardados en un static deben ser Sync aun sin tareas.
	for _, m := range p.Modules {
		for _, g := range m.Globals {
			e.needsZrrt = true
			variable(g.Var)
			expr(g.Value)
		}
	}
	e.globalTypes = maps.Clone(seen)
	for _, i := range p.Interfaces {
		if i != e.errorInterface || len(i.Implementors) != 0 {
			typ(i)
		}
	}
	for _, u := range p.Unions {
		typ(u)
	}
	for _, en := range p.Enums {
		names[en.Name] = true
		typ(en.ValueType)
		for _, ec := range en.Cases {
			names[ec.Name] = true
			expr(ec.Value)
		}
	}
	for _, st := range p.Structs {
		if ir.IsHandleType(st) {
			continue
		}
		names[st.Name] = true
		typ(st)
		e.planLentParams(st)
	}
	scanFunc := func(f *ir.Func) {
		if _, inline := f.Bridge.(*adapter.Call); inline {
			return
		}
		if f.Bridge != nil && f.Bridge.Waits() {
			e.usesAsyncBridge = true
			e.usesTasks, e.usesRuntime, e.usesRaise, e.usesError = true, true, true, true
		}
		for _, p := range f.TypeParams {
			typ(p)
		}
		for _, p := range f.ReceiverParams {
			typ(p)
		}
		names[f.Name] = true
		variable(f.Receiver)
		typ(f.Ret)
		for _, param := range f.Params {
			variable(param)
		}
		clones = nil
		scanning = f
		stmt(f.Body)
		scanning = nil
		if len(clones) > 0 {
			e.cloneSignatures[f.Body] = distinctSignatures(clones)
		}
	}
	// CheckProgram incluye los métodos por defecto en p.Funcs. Una IR
	// construida directamente también puede traerlos solo en el módulo.
	scanned := map[*ir.Func]bool{}
	for _, f := range p.Funcs {
		if ir.NextElement(f) != nil || f.Name == "[iterator]" && ir.LazyCursorElem(f.Ret) == nil {
			e.usesIterator = true
		}
		if ir.FuncWaits(f) {
			waiting = f
		}
		scanFunc(f)
		scanned[f] = true
		waiting = nil
	}
	for _, m := range p.Modules {
		for _, f := range m.Defaults {
			if !scanned[f] {
				scanFunc(f)
				scanned[f] = true
			}
		}
	}
	e.truthTypes = truth.resolve(seen)
	if e.checkedInvoke {
		for _, f := range references {
			if needsCheckedVariant(baseFunc(f).Body) {
				e.checkedVariant(f)
			}
		}
	}
	if e.usesYield && e.usesAwaitable {
		e.localFutures = callbackFutures(callers, local)
	}
	for _, field := range takenFields {
		if e.movableField(field.X.Type(), field.Field) {
			markFieldOwnerMutable(field.X)
		}
	}
}
