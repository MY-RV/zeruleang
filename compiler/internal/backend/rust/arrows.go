package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

func (e *emitter) functionBound(f *ir.Function, mode string) string {
	if f.LendsCapture {
		return e.lendingBound(f)
	}
	name := "Fn"
	if mode == "&" {
		name = "FnMut"
	}
	if mode == "*" {
		name = "FnOnce"
	}
	var ps []string
	for _, p := range f.Params {
		ps = append(ps, e.paramType(p))
	}
	ret := e.rustType(f.Ret, false)
	if b := f.MemoryBorrow; b != nil && !b.SystemMemory {
		lifetime := "'static"
		if !b.Static {
			lifetime = "'zr_cb"
			name = "for<" + lifetime + "> " + name
			i := b.Sources[0]
			ps[i] = callbackLifetime(ps[i], lifetime)
		}
		ret = e.memoryType(f.Ret, lifetime)
	} else if b := callbackBorrow(f); b != nil {
		const lifetime = "'zr_cb"
		name = "for<" + lifetime + "> " + name
		i := b.Sources[0]
		ps[i] = callbackLifetime(ps[i], lifetime)
		ret = e.callbackReturn(f, lifetime)
	}
	return name + "(" + strings.Join(ps, ", ") + ") -> " + ret
}

func callbackBorrow(f *ir.Function) *ir.BorrowResult {
	if f.CursorBorrow != nil {
		return f.CursorBorrow
	}
	return f.ReturnBorrow
}

func (e *emitter) callbackReturn(f *ir.Function, lifetime string) string {
	if f.CursorBorrow != nil {
		return e.cursorType(ir.LazyCursorElem(f.Ret), lifetime)
	}
	return e.viewType(f.Ret, lifetime, f.ReturnBorrow.Mixed)
}

func callbackLifetime(param, lifetime string) string {
	if strings.Contains(param, "UtfView<'_>") {
		return strings.Replace(param, "UtfView<'_>", "UtfView<"+lifetime+">", 1)
	}
	return strings.Replace(param, "&", "&"+lifetime+" ", 1)
}

func (e *emitter) functionObjectType(t *ir.Function, threadSafe bool) string {
	bound := e.functionBound(t, t.Mode)
	if e.usesTasks || threadSafe && e.rustFunctionValues {
		bound += " + Send + Sync"
	} else if threadSafe {
		bound += " + Send"
	}
	return "::std::boxed::Box<dyn " + bound + ">"
}

// La anotación vincula la vida del retorno con la del parámetro al inferir la clausura.
func coerceBorrowedCallback(boxed, objectType string) string {
	return "{ let __zr_callback: " + objectType + " = " + boxed + "; __zr_callback }"
}

func (e *emitter) functionReference(x *ir.FuncRef) string {
	code := e.functionTarget(x)
	// Storage with a synchronous ABI drives a waiting reference just like
	// a synchronous arrow. Native Rust callbacks await through their bridge.
	drive := !x.RustCallback && ir.FuncWaits(x.Func)
	if !drive && x.T.ReturnBorrow == nil && x.Func.ReturnBorrow == nil && (x.T.CursorBorrow == nil || x.Func.CursorBorrow != nil) {
		return code
	}
	var ps, args []string
	for _, p := range x.T.Params {
		n := e.fresh("arg")
		ps = append(ps, n+": "+e.paramType(p))
		args = append(args, n)
	}
	call := "(" + code + ")(" + strings.Join(args, ", ") + ")"
	if drive {
		call = e.blockOnCallback(call)
	}
	return "|" + strings.Join(ps, ", ") + "| " + e.adaptBorrowedResult(call, x.T.Ret, x.Func.ReturnBorrow, x.T.ReturnBorrow)
}

func (e *emitter) functionTarget(x *ir.FuncRef) string {
	typeArgs := e.callTypeArgs(x.Func)
	code := e.declarationName(x.Func) + typeArgs
	clone := e.checkedClones[baseFunc(x.Func)]
	dispatch := e.checkedInvoke && clone != nil && clone != baseFunc(x.Func)
	bridge := dispatch
	for _, p := range x.Func.Params {
		variadicBridge := p.VariadicGeneric && p.VariadicMode != "*"
		if array, ok := p.Type.(*ir.Array); ok && array.Elem.Kind() == ir.KTypeParam {
			variadicBridge = false
		}
		if p.AddressParam || p.Generic && p.Type.Kind() != ir.KTypeParam && p.Mode != "*" || variadicBridge {
			bridge = true
		}
	}
	if bridge {
		var ps, args []string
		for _, v := range x.T.Params {
			n := e.fresh("arg")
			q := &ir.Var{Name: n, Type: v.Type, Param: true, Mode: v.Mode, Variadic: v.Variadic, VariadicMode: v.VariadicMode}
			ps = append(ps, n+": "+e.paramType(q))
			target := x.Func.Params[len(args)]
			if target.VariadicGeneric && target.VariadicMode != "*" {
				array := target.Type.(*ir.Array)
				if array.Elem.Kind() == ir.KTypeParam {
					args = append(args, n)
				} else if array.Elem == ir.String {
					args = append(args, "&("+n+".iter().map(|v| v.to_string()).collect::<::std::vec::Vec<_>>()).iter().collect::<::std::vec::Vec<_>>()")
				} else {
					args = append(args, "&("+n+").iter().collect::<::std::vec::Vec<_>>()")
				}
			} else {
				args = append(args, e.argument(&ir.VarRef{Var: q}, target))
			}
		}
		prefix := ""
		call := code + "(" + strings.Join(args, ", ") + ")"
		if dispatch {
			origin := "crate::zr_rt::arrow_origin()"
			if x.Awaitable {
				origin = "crate::zr_rt::current_origin()"
			}
			waits := ir.FuncWaits(x.Func)
			if waits {
				prefix = "async "
			}
			call = e.checkedDispatch(origin, call, e.declarationName(clone)+typeArgs, args, waits)
		}
		return prefix + "|" + strings.Join(ps, ", ") + "| " + call
	}
	return code
}
func (e *emitter) arrowValue(a *ir.Arrow, c ctx) string {
	return e.arrowCode(a, c, false)
}

func (e *emitter) arrowCode(a *ir.Arrow, c ctx, condition bool) string {
	sink := e.generatorSink
	e.generatorSink = ""
	defer func() { e.generatorSink = sink }()
	var copies []string
	oldNames, oldOwned := e.captureNames, e.captureOwned
	e.captureNames = map[*ir.Var]string{}
	e.captureOwned = map[*ir.Var]bool{}
	for v, n := range oldNames {
		e.captureNames[v] = n
	}
	for v, b := range oldOwned {
		e.captureOwned[v] = b
	}
	defer func() { e.captureNames, e.captureOwned = oldNames, oldOwned }()
	var lend func([]string, string) string
	if a.T.LendsCapture {
		fields, prior := e.captureFields, e.lendingBody
		defer func() { e.captureFields, e.lendingBody = fields, prior }()
		lend = e.lendingEnvironment(a)
		e.lendingBody = a.Func
	}
	for _, cap := range a.Captures {
		v := cap.Var
		en, enum := v.Type.(*ir.Enum)
		repeatCase := enum && !ir.IsCopy(en)
		if lend == nil && a.Own && (repeatCase || ir.IsCopy(v.Type) && (v.Borrowed || v.Param && v.Mode != "*" && (v.Generic || v.Type.Kind() == ir.KStruct))) {
			name := e.fresh("capture")
			mut := ""
			if cap.Mode == "&" {
				mut = "mut "
			}
			var value ir.Expr = &ir.VarRef{Var: v}
			if repeatCase {
				value = &ir.Clone{X: value, CaseOnly: true}
			}
			copies = append(copies, "let "+mut+name+" = "+e.expr(value, owned)+";")
			e.captureNames[v] = name
			e.captureOwned[v] = true
		}
	}
	var ps []string
	for _, p := range a.Func.Params {
		mut := ""
		if p.Reassigned && (p.Mode == "*" || ir.IsCopy(p.Type)) {
			mut = "mut "
		}
		ps = append(ps, mut+ident(p.Name)+": "+e.paramType(p))
	}
	prefix := ""
	if a.Own {
		prefix = "move "
	}
	// Una arrow es una frontera para return, labels y checked.
	oldChecked, oldReceiver, oldAsync, oldReturning := e.checked, e.receiver, e.async, e.returning
	waits := !condition && ir.Waits(a.Func.Body)
	e.async, e.returning = waits, nil
	if a.T.ReturnBorrow != nil || a.T.MemoryBorrow != nil {
		e.returning = a.Func
	}
	oldCatches, oldLoops := e.catches, e.loopLabels
	e.catches, e.loopLabels = nil, nil

	priorDeferred := e.deferredOrigin
	e.deferredOrigin = ""
	defer func() { e.deferredOrigin = priorDeferred }()
	e.checked = ""
	arrowOrigin := ""
	if e.usesChecked {
		arrowOrigin = e.fresh("arrow_origin")
		e.deferredOrigin = arrowOrigin
	}
	sendFuture := a.Awaitable && a.AwaitableSend
	if sendFuture && e.inFiber {
		e.inFiber = false
		defer func() { e.inFiber = true }()
	}
	var sendValues []string
	if sendFuture {
		for _, capture := range a.Captures {
			name := e.fresh("arrow_capture")
			value := e.expr(capture.Value, owned)
			sendValues = append(sendValues, "let "+name+" = "+e.clonePlace(value, capture.Value.Type())+";")
			e.captureNames[capture.Var] = name
			e.captureOwned[capture.Var] = true
		}
		for _, param := range a.Func.Params {
			name := e.fresh("arrow_arg")
			value := e.expr(&ir.VarRef{Var: param}, owned)
			sendValues = append(sendValues, "let "+name+" = "+value+";")
			e.captureNames[param] = name
			e.captureOwned[param] = true
		}
	}
	// El this capturado sigue siendo el receptor de la función exterior.
	defer func() {
		e.checked = oldChecked
		e.async, e.returning = oldAsync, oldReturning
		e.receiver = oldReceiver
		e.catches, e.loopLabels = oldCatches, oldLoops
	}()
	emitBody := func() string {
		if a.Func.Body.Rescue == nil && len(a.Func.Body.Stmts) == 1 {
			if ret, ok := a.Func.Body.Stmts[0].(*ir.Return); ok && ret.Label == "" && ret.Value != nil {
				return e.viewReturn(ret.Value, a.T.ReturnBorrow)
			}
		}
		return strings.TrimSpace(e.buffered(func() { e.line("{"); e.stmts(a.Func.Body); e.line("}") }))
	}
	body := emitBody()
	if e.checkedInvoke && !condition && needsCheckedVariant(a.Func.Body) {
		param := e.fresh("origin")
		e.checked = param
		checked := emitBody()
		e.checked = ""
		body = "match " + arrowOrigin + " { ::std::option::Option::Some(" + param + ") => " + checked + ", _ => " + body + " }"
	}
	if waits && !a.Awaitable {
		body = e.blockOnCallback("async { " + body + " }")
	}
	if e.usesChecked && a.Awaitable {
		body = "{ let " + arrowOrigin + " = crate::zr_rt::current_origin(); " + body + " }"
	} else if e.usesChecked {
		body = "{ let " + arrowOrigin + " = crate::zr_rt::arrow_origin(); let " + e.fresh("origin") + " = crate::zr_rt::Origin::enter(" + arrowOrigin + "); " + body + " }"
	}
	if condition {
		return body
	}
	code := "::std::boxed::Box::new(" + prefix + "|" + strings.Join(ps, ", ") + "| " + body + ")"
	if lend != nil {
		code = lend(ps, body)
	} else if a.Awaitable {
		if sendFuture {
			code = "(::std::boxed::Box::new(" + prefix + "|" + e.awaitableParameters(a.Func.Params, ps) + "| -> crate::zr_rt::ArrowFuture<'static, " + e.rustType(a.T.Ret, false) + "> { " + strings.Join(sendValues, " ") + " ::std::boxed::Box::pin(async move { " + body + " }) }) as " + e.awaitableBox(a.T, a.T.Mode, true, true) + ")"
		} else {
			code = "(::std::boxed::Box::new(async " + prefix + "|" + e.awaitableParameters(a.Func.Params, ps) + "| { " + body + " }) as " + e.awaitableBox(a.T, a.T.Mode, false, true) + ")"
		}
	} else if a.CloneCallback && (callbackBorrow(a.T) != nil || a.Own && oldAsync) {
		code = coerceBorrowedCallback(code, e.cloneCallbackType(a.T))
	} else if callbackBorrow(a.T) != nil || a.T.MemoryBorrow != nil {
		objectType := strings.TrimSuffix(e.functionObjectType(a.T, a.ThreadSafe), ">") + " + '_>"
		code = coerceBorrowedCallback(code, objectType)
	} else if a.Own && oldAsync {
		code = "(" + code + " as " + e.functionObjectType(a.T, a.ThreadSafe) + ")"
	}
	if len(copies) > 0 {
		code = "{ " + strings.Join(copies, " ") + " " + code + " }"
	}
	if c == view {
		return "&(" + code + ")"
	}
	return code
}

// Los parámetros genéricos conservan su vista aun al instanciarse con un primitivo.
func (e *emitter) callbackArgument(x ir.Expr, p *ir.Var) string {
	expected := p.Type.(*ir.Function)
	actual := x.Type().(*ir.Function)
	if !p.NeedsCallbackAdapter() {
		q := *p
		q.CallbackPattern = nil
		return e.argument(x, &q)
	}
	name := e.fresh("callback")
	var ps, args, names, types []string
	for i, v := range expected.Params {
		n := e.fresh("arg")
		q := &ir.Var{Name: n, Type: v.Type, Param: true, Mode: v.Mode, Variadic: v.Variadic, VariadicMode: v.VariadicMode}
		_, q.Generic = v.Type.(*ir.TypeParam)
		typ := e.paramType(q)
		if _, ok := p.CallbackPattern.Params[i].Type.(*ir.TypeParam); ok && v.Type.Kind() != ir.KTypeParam && v.Mode != "*" {
			mark := "&"
			if v.Mode == "&" {
				mark = "&mut "
			}
			typ = mark + e.rustType(v.Type, false)
			q.Borrowed = true
			q.Generic = true
		}
		ps = append(ps, n+": "+typ)
		names = append(names, n)
		types = append(types, typ)
		arg := e.argument(&ir.VarRef{Var: q}, actual.Params[i])
		if q.Generic && v.Type == ir.UTF && actual.Params[i].Mode == "" {
			arg = n + ".as_utf()"
		} else if q.Generic && v.Type.Kind() == ir.KInterface && v.Type != ir.UTF {
			arg = n + ".as_ref()"
			if v.Mode == "&" {
				arg = n + ".as_mut()"
			}
		}
		args = append(args, arg)
	}
	prefix := "&"
	if p.Mode == "&" {
		prefix = "&mut "
	}
	if p.Mode == "*" {
		prefix = ""
	}
	mut := ""
	if actual.Mode == "&" {
		mut = "mut "
	}
	// El adaptador toma la misma clase de préstamo que el parámetro original.
	var value string
	if _, ok := x.(*ir.Arrow); ok {
		value = e.expr(x, owned)
	} else if _, ok := x.(*ir.FuncRef); ok {
		value = e.expr(x, owned)
	} else if p.Mode == "*" {
		value = e.expr(x, owned)
	} else {
		q := *p
		q.CallbackPattern = nil
		value = e.argument(x, &q)
	}
	pattern := p.CallbackPattern
	call := "(" + name + ")(" + strings.Join(args, ", ") + ")"
	body := e.callbackAdapterResult(x, pattern, actual, call, names)
	closure := "move |" + strings.Join(ps, ", ") + "| " + body
	if b := pattern.ReturnBorrow; b != nil {
		// Coerce the closure where Rust can relate its result to this input.
		const life = "'zr_cb"
		i := b.Sources[0]
		types[i] = callbackLifetime(types[i], life)
		ret := e.viewType(actual.Ret, life, true)
		if pattern.Ret.Kind() == ir.KTypeParam && !ir.IsText(pattern.Ret) {
			owned := e.rustType(actual.Ret, false)
			ret = "::std::result::Result<&" + life + " " + owned + ", " + owned + ">"
		}
		mode := map[string]string{"&": "FnMut", "*": "FnOnce"}[actual.Mode]
		if mode == "" {
			mode = "Fn"
		}
		bound := "dyn for<" + life + "> " + mode + "(" + strings.Join(types, ", ") + ") -> " + ret + " + '_"
		if e.usesTasks {
			bound += " + Send + Sync"
		}
		closure = coerceBorrowedCallback("::std::boxed::Box::new("+closure+")", "::std::boxed::Box<"+bound+">")
	}
	if p.Mode == "*" && pattern.ReturnBorrow != nil {
		return "{ let " + mut + name + " = " + value + "; " + closure + " }"
	}
	return prefix + "({ let " + mut + name + " = " + value + "; " + closure + " })"
}

// Adapt a concrete callback to the result expected by its generic declaration.
func (e *emitter) callbackAdapterResult(x ir.Expr, pattern, actual *ir.Function, call string, inputs []string) string {
	have, want := actual.ReturnBorrow, pattern.ReturnBorrow
	if want == nil && have != nil {
		// El verificador solo admite salidas propias en este adaptador.
		return "(" + call + ").err().unwrap()"
	}
	if have == nil {
		return e.adaptBorrowedResult(call, actual.Ret, have, want)
	}
	if !ir.CallbackViewProjection(pattern, actual.Ret) {
		return e.adaptBorrowedResult(call, actual.Ret, have, want)
	}
	// checkCallbackView solo permite el préstamo del argumento entero.
	source := want.Sources[0]
	if pattern.Params[source].Type == pattern.Ret && ir.IsWholeCallbackView(x, source) {
		return "(" + call + ").map(|_| " + inputs[source] + ")"
	}
	return "::std::result::Result::Err((" + call + ").err().unwrap())"
}

func (e *emitter) callbackProjection(code string, t ir.Type) string {
	if t.Kind() == ir.KTypeParam && ir.IsText(t) {
		return e.textSourceMethod("text_slice") + "(" + code + ", 0, " + e.none + ")"
	}
	switch t {
	case ir.String:
		return code + ".as_str()"
	case ir.Utf16, ir.Utf32:
		return code + ".0.as_slice()"
	case ir.UTF:
		return code + ".as_utf()"
	}
	if ir.IsFixedArray(t) {
		return code
	}
	if t.Kind() == ir.KArray {
		return code + ".as_slice()"
	}
	return code + ".as_ref()"
}

func (e *emitter) functionParamType(v *ir.Var, generic bool) string {
	f := v.Type.(*ir.Function)
	mode := v.Mode
	if mode == "" {
		mode = f.Mode
	}
	if v.Awaitable {
		if mode == "*" {
			return e.awaitableBox(f, mode, v.AwaitableSend, false)
		}
		prefix := "&"
		if mode == "&" {
			prefix = "&mut "
		}
		bound := e.awaitableObjectBound(f, mode, v.AwaitableSend)
		return prefix + "(dyn " + bound + ")"
	}
	bound := e.functionBound(f, mode)
	if e.usesTasks {
		bound += " + Send + Sync"
	}
	if generic {
		bound = "impl " + bound
		if mode == "*" {
			return bound + " + 'static"
		}
	} else {
		if mode == "*" {
			return "::std::boxed::Box<dyn " + bound + ">"
		}
		bound = "dyn " + bound
	}
	if e.usesTasks && mode != "*" {
		bound = "(" + bound + ")"
	}
	if mode == "&" {
		return "&mut " + bound
	}
	return "&" + bound
}

func (e *emitter) storedFunction(x ir.Expr, field *ir.Field) string {
	f, ok := field.Type.(*ir.Function)
	if !ok || field.CallbackPattern == nil {
		return e.expr(x, owned)
	}
	p := &ir.Var{Type: f, Mode: "*", CallbackPattern: field.CallbackPattern}
	code := e.callbackArgument(x, p)
	// El adaptador devuelve un callable concreto que se borra en el almacenamiento.
	if strings.HasPrefix(code, "({ let ") {
		return "::std::boxed::Box::new(" + code + ")"
	}
	return code
}

// A cloned function value keeps a type-erased clone operation alongside Fn,
// FnMut or FnOnce. Emit the trait only for signatures cloned in this function.
func (e *emitter) declareCloneCallbacks(f *ir.Func) {
	e.cloneCallbacks = map[*ir.Function]string{}
	for _, t := range e.cloneSignatures[f.Body] {
		name := e.fresh("CloneCallback")
		e.cloneCallbacks[t] = name
		ps := implementationParams(t)
		generics := e.genericParams(ps)
		typeArgs := []string{"'env"}
		for _, p := range ps {
			typeArgs = append(typeArgs, ident(p.Name))
		}
		trait := name + "<" + strings.Join(typeArgs, ", ") + ">"
		bound := e.functionBound(t, t.Mode)
		if e.usesTasks {
			bound += " + Send + Sync"
		}
		owned := "::std::boxed::Box<dyn " + trait + " + 'env>"
		closure := e.fresh("Callable")
		e.ind++
		e.line("trait %s%s: %s { fn duplicate(&self) -> %s; }", name, prependLifetimes(generics, []string{"'env"}), bound, owned)
		e.line("impl%s %s for %s where %s: %s + ::std::clone::Clone + 'env {", prependLifetimes(generics, []string{"'env", closure}), trait, closure, closure, bound)
		e.line("    fn duplicate(&self) -> %s { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }", owned)
		e.line("}")
		e.line("impl%s ::std::clone::Clone for %s {", prependLifetimes(generics, []string{"'env"}), owned)
		e.line("    fn clone(&self) -> Self { %s::duplicate(&**self) }", name)
		e.line("}")
		e.ind--
	}
}
func (e *emitter) cloneCallbackType(f *ir.Function) string {
	args := []string{"'_"}
	for _, p := range implementationParams(f) {
		args = append(args, ident(p.Name))
	}
	return "::std::boxed::Box<dyn " + e.cloneCallbacks[f] + "<" + strings.Join(args, ", ") + "> + '_>"
}

func (e *emitter) funcRef(x *ir.FuncRef) string {
	if x.Awaitable {
		return e.awaitableReference(x)
	}
	code := "::std::boxed::Box::new(" + e.functionReference(x) + ")"
	if x.CloneCallback {
		return coerceBorrowedCallback(code, e.cloneCallbackType(x.T))
	}
	if callbackBorrow(x.T) != nil {
		return coerceBorrowedCallback(code, e.functionObjectType(x.T, x.ThreadSafe))
	}
	if e.async {
		code = "(" + code + " as " + e.functionObjectType(x.T, x.ThreadSafe) + ")"
	}
	return code
}

func (e *emitter) invoke(x *ir.Invoke, c ctx) string {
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
		if iface, ok := p.Type.(*ir.Interface); ok && iface != ir.UTF && !ir.IsMemoryInterface(iface) && p.Mode != "*" && !p.Generic {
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
	if x.T.LendsCapture {
		code = "(" + fun + ").call(" + callbackTuple(args) + ")"
	}
	if x.Waits {
		code = e.awaitableInvoke(fun, args, x.Mode, x.Checked, e.suspendInvoke(x))
	} else if x.Checked {
		code = "crate::zr_rt::checked_arrow(" + e.expr(e.checkedCallOrigin(), natural) + ", || " + code + ")"
	}
	if len(prepared) > 0 {
		code = "{ " + strings.Join(prepared, " ") + " " + code + " }"
	}
	if x.T.LendsCapture {
		return e.lendingResult(code, x.Type(), c)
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
}

func (e *scanState) scanArrow(x *ir.Arrow) {
	if x.CloneCallback {
		e.cloneCallback(x.T)
	}
	e.usesAwaitable = e.usesAwaitable || x.Awaitable
	for _, p := range x.Func.Params {
		e.scanVariable(p)
	}
	e.nestedBody(x.Func.Body)
}

func (e *scanState) scanFuncRef(x *ir.FuncRef) {
	e.truth.recordCall(x.Func)
	e.references = append(e.references, x.Func)
	if x.CloneCallback {
		e.cloneCallback(x.T)
	}
	e.usesAwaitable = e.usesAwaitable || x.Awaitable
	e.scanType(x.Func.Owner)
	for _, arg := range x.Func.TypeArgs {
		e.scanType(arg)
	}
	e.usesGenericUTF = e.usesGenericUTF || usesErasedUTFInstantiation(x.Func)
	e.scanType(x.T)
}

func (e *scanState) scanInvoke(x *ir.Invoke) {
	if e.waiting != nil && x.Waits {
		e.local = append(e.local, e.waiting)
	}
	if x.Checked {
		e.checkedInvoke, e.usesChecked, e.usesRuntime = true, true, true
	}
	e.scanExpr(x.Fun)
	for _, a := range x.Args {
		e.scanExpr(a)
	}
}
