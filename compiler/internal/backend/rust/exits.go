package rust

import (
	"fmt"
	"github.com/my-rv/zeruleang/internal/ir"
	"strings"
)

type flowExit struct {
	kind, label, variant, rustType string
	typ                            ir.Type
}
type catchBoundary struct {
	name  string
	local map[string]bool
	exits []flowExit
}

// Los límites de catch transportan las salidas de control como datos, sin lanzarlas.
func (e *emitter) exit(kind, target string, value ir.Expr, borrow *ir.BorrowResult) {
	code := "()"
	typ := ir.Void
	rustType := ""
	if value != nil {
		code, rustType = e.returnValue(value, target, borrow)
		typ = value.Type()
		if typ == ir.Void {
			e.line("%s;", code)
			code = "()"
		}
		if typ == ir.Never {
			e.line("%s;", code)
			return
		}
	}
	e.exitCode(kind, target, code, typ, rustType)
}
func (e *emitter) returnValue(value ir.Expr, label string, borrow *ir.BorrowResult) (string, string) {
	if label == "" && e.returning != nil {
		if b := e.returning.MemoryBorrow; b != nil && !b.SystemMemory {
			return e.storageValue(value, owned, true), e.memoryType(e.returning.Ret, "'_")
		}
		borrow = e.returning.ReturnBorrow
		if f, ok := e.returning.Ret.(*ir.Function); ok && e.returning.ReturnsAwaitable {
			return e.expr(value, owned), e.awaitableBox(f, f.Mode, e.returning.ReturnsAwaitableSend, false)
		}
	}
	if borrow == nil {
		return e.expr(value, owned), ""
	}
	return e.viewReturn(value, borrow), e.viewReturnType(value.Type(), borrow, e.returning.ReturnBorrow)
}
func (e *emitter) exitCode(kind, target, code string, typ ir.Type, rustType string) {
	if len(e.catches) > 0 {
		b := e.catches[len(e.catches)-1]
		if target == "" || !b.local[target] {
			variant := ""
			for _, x := range b.exits {
				if x.kind == kind && x.label == target {
					variant = x.variant
					break
				}
			}
			if variant == "" {
				variant = fmt.Sprintf("Exit%d", len(b.exits))
				b.exits = append(b.exits, flowExit{kind: kind, label: target, variant: variant, typ: typ, rustType: rustType})
			}
			e.line("return %s::%s(%s);", b.name, variant, code)
			return
		}
	}
	if target != "" {
		if kind == "continue" {
			e.line("continue %s;", e.label(target))
		} else if typ == ir.Void {
			e.line("break %s;", e.label(target))
		} else {
			if strings.HasPrefix(code, "{") || strings.HasPrefix(code, "'") {
				code = "(" + code + ")"
			}
			e.line("break %s %s;", e.label(target), code)
		}
	} else if typ == ir.Void {
		e.line("return;")
	} else {
		e.line("return %s;", code)
	}
}
func (e *emitter) localLabel(l string) func() {
	if l == "" || len(e.catches) == 0 {
		return func() {}
	}
	b := e.catches[len(e.catches)-1]
	old := b.local[l]
	b.local[l] = true
	return func() {
		if !old {
			delete(b.local, l)
		}
	}
}
func (e *emitter) buffered(fn func()) string {
	old := e.sb
	e.sb = &strings.Builder{}
	fn()
	code := e.sb.String()
	e.sb = old
	return code
}
func (e *emitter) resultType(t ir.Type) string {
	if t == ir.Void || t == ir.Never {
		return "()"
	}
	return e.localType(t)
}
func (e *emitter) valueAdapt(code string, t ir.Type, c ctx) string {
	if t == ir.String {
		return adapt(code, c, false)
	}
	if ir.IsOwned(t) && c == view {
		return "&(" + code + ")"
	}
	return code
}

// protected produce un valor o ejecuta el manejador fuera del catch de su cuerpo.
func (e *emitter) protected(t ir.Type, body func(), handler func(string)) {
	e.protectedResult(t, body, handler, nil)
}
func (e *emitter) protectedResult(t ir.Type, body func(), handler func(string), success func(string)) {
	e.protectedCleanup(t, body, handler, success, nil)
}
func (e *emitter) protectedCleanup(t ir.Type, body func(), handler func(string), success func(string), cleanup func(string)) {
	boundary := &catchBoundary{name: e.fresh("flow"), local: map[string]bool{}}
	e.catches = append(e.catches, boundary)
	savedIndent := e.ind
	e.ind += 2
	code := e.buffered(body)
	e.ind = savedIndent
	e.catches = e.catches[:len(e.catches)-1]
	value := e.fresh()
	failure := e.fresh()
	if len(boundary.exits) > 0 {
		types := []string{"Value"}
		for i := range boundary.exits {
			types = append(types, fmt.Sprintf("Exit%d", i))
		}
		e.line("enum %s<%s> {", boundary.name, strings.Join(types, ", "))
		e.ind++
		e.line("Value(Value),")
		for _, x := range boundary.exits {
			e.line("%s(%s),", x.variant, x.variant)
		}
		e.ind--
		e.line("}")
	}
	once := ""
	if cleanup != nil && !e.async {
		// Force FnOnce so a borrowed arrow can be stored in an outer live slot.
		once = e.fresh("once")
		e.line("let %s = crate::zr_rt::Once;", once)
	}
	prefix := "match "
	result := ""
	if cleanup != nil {
		result = e.fresh("result")
		prefix = "let mut " + result + " = "
	}
	types := []string{e.resultType(t)}
	if len(boundary.exits) > 0 {
		for _, x := range boundary.exits {
			if x.rustType != "" {
				types = append(types, x.rustType)
			} else {
				types = append(types, e.resultType(x.typ))
			}
		}
		if e.async {
			e.line("%scrate::zr_rt::catch_future(async {", prefix)
		} else {
			e.line("%s::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> %s<%s> {", prefix, boundary.name, strings.Join(types, ", "))
		}
	} else {
		if e.async {
			e.line("%scrate::zr_rt::catch_future(async {", prefix)
		} else {
			e.line("%s::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {", prefix)
		}
	}
	e.ind++
	if once != "" {
		e.line("::std::mem::drop(%s);", once)
	}
	if len(boundary.exits) > 0 {
		if e.async {
			e.line("%s::<%s>::Value({", boundary.name, strings.Join(types, ", "))
		} else {
			e.line("%s::Value({", boundary.name)
		}
		e.ind++
	} else {
		code = unindent(code)
	}
	e.sb.WriteString(code)
	if len(boundary.exits) > 0 {
		e.ind--
		e.line("})")
	}
	e.ind--
	end := " {"
	if cleanup != nil {
		end = ";"
	}
	if e.async {
		e.line("}).await%s", end)
	} else {
		e.line("}))%s", end)
	}
	if cleanup != nil {
		cleanup(result)
		e.line("match %s {", result)
	}
	e.ind++
	pattern := "Ok(" + value + ")"
	if len(boundary.exits) > 0 {
		pattern = "Ok(" + boundary.name + "::Value(" + value + "))"
	}
	if success == nil {
		e.line("%s => %s,", pattern, value)
	} else {
		e.line("%s => {", pattern)
		e.ind++
		success(value)
		e.ind--
		e.line("},")
	}
	for _, x := range boundary.exits {
		e.line("Ok(%s::%s(%s)) => {", boundary.name, x.variant, value)
		e.ind++
		e.exitCode(x.kind, x.label, value, x.typ, x.rustType)
		e.ind--
		e.line("},")
	}
	e.line("Err(%s) => {", failure)
	e.ind++
	handler(failure)
	e.ind--
	e.line("},")
	e.ind--
	e.line("}")
}
func (e *emitter) rescueValue(b *ir.Block, t ir.Type, scope string) {
	if b.EnterSelection != "" {
		e.line("%s = true;", b.EnterSelection)
	}
	if b.Rescue == nil {
		e.labelledBody(b, t, scope)
		return
	}
	if b.Rescue.Selection != "" {
		e.line("let mut %s = false;", b.Rescue.Selection)
	}
	e.protectedResult(t, func() { e.labelledBody(b, t, scope) }, func(payload string) {
		if b.Rescue.Selection != "" {
			e.line("if !%s { ::std::panic::resume_unwind(%s); }", b.Rescue.Selection, payload)
		}
		e.line("let %s = crate::%s::caught_error(%s);", rescueBinding(b.Rescue.Error.Name), e.runtime, payload)
		prior := e.deferAlias[b.Label]
		e.deferAlias[b.Label] = b.Rescue.Body.Label
		e.labelledBody(b.Rescue.Body, t, scope)
		if prior == "" {
			delete(e.deferAlias, b.Label)
		} else {
			e.deferAlias[b.Label] = prior
		}
	}, func(value string) {
		if t == ir.Void && b.Diverges && (scope == "" || !returnsTo(b, scope)) {
			e.line("unreachable!()")
		} else {
			e.line("%s", value)
		}
	})
}
func (e *emitter) labelledBody(b *ir.Block, t ir.Type, scope string) {
	if scope != "" {
		e.line("%s: {", e.label(scope))
		e.ind++
	}
	done := e.localLabel(scope)
	old := e.deferAlias
	e.deferAlias = map[string]string{}
	for k, v := range old {
		e.deferAlias[k] = v
	}
	if scope != "" {
		e.deferAlias[scope] = b.Label
	}
	e.blockContents(b)
	e.deferAlias = old
	done()
	if scope != "" {
		e.ind--
		e.line("}")
	}
}

func (e *emitter) checkedOrigin() string {
	if e.checked != "" {
		return "Some(" + e.checked + ")"
	}
	if e.deferredOrigin != "" {
		return e.deferredOrigin
	}
	return "None"
}

func (e *emitter) checkedCallOrigin() ir.Expr {
	if e.checked != "" {
		return &ir.VarRef{Var: &ir.Var{Name: e.checked, Type: ir.U64}}
	}
	return &ir.Unwrap{X: &ir.VarRef{Var: &ir.Var{Name: e.deferredOrigin, Type: ir.OptionalOf(ir.U64)}}}
}

func checkedInterfaceDispatch(f *ir.Func) bool {
	base := baseFunc(f)
	_, dynamic := base.Owner.(*ir.Interface)
	return dynamic && !base.Extension || base.ListMethod && ir.FuncWaits(base)
}

func (e *emitter) checkedValue(x *ir.Checked, c ctx) string {
	code := e.buffered(func() {
		e.line("{")
		e.ind++
		prior := e.checked
		origin := e.fresh("origin")
		e.line("let %s = crate::%s::origin();", origin, e.runtime)
		e.checked = origin
		e.protectedResult(x.T, func() {
			e.line("let %s = crate::zr_rt::Origin::enter(Some(%s));", e.fresh("origin"), origin)
			e.rescueValue(x.Body, x.T, x.Label)
		}, func(payload string) {
			e.line("if !crate::%s::is_arithmetic_origin(%s.as_ref(), %s) { ::std::panic::resume_unwind(%s); }", e.runtime, payload, origin, payload)
			e.line("::std::result::Result::Err(crate::%s::caught_error(%s))", e.runtime, payload)
		}, func(value string) {
			e.line("::std::result::Result::Ok(%s)", value)
		})
		e.checked = prior
		e.ind--
		e.line("}")
	})
	return e.valueAdapt(strings.TrimSpace(code), x.Type(), c)
}
func (e *emitter) optionalField(x *ir.OptionalField, c ctx) string {
	value := e.fresh()
	access := value
	if x.Len {
		access = "(" + value + ".len() as i32)"
	} else {
		access = e.fieldPlace(value, x.X.Type().(*ir.Optional).Elem, x.Field, false)
	}
	method := "map"
	if x.T.Kind() == ir.KOptional {
		method = "and_then"
	}
	if ir.OptionalReadLoan(x) {
		if x.Type().(*ir.Optional).Elem == ir.String {
			if method == "and_then" {
				access = "(" + access + ").as_deref()"
			} else {
				access = "(" + access + ").as_str()"
			}
		} else if method == "and_then" {
			access = "(" + access + ").as_ref()"
		} else {
			access = "&(" + access + ")"
		}
	}
	base := "(" + e.expr(x.X, natural) + ")"
	if !ir.OptionalReadLoan(x.X) {
		base += ".as_ref()"
	}
	code := base + "." + method + "(|" + value + "| " + access + ")"
	return e.valueAdapt(code, x.Type(), c)
}

func (e *emitter) optionalCall(x *ir.OptionalCall, c ctx) string {
	if x.Exclusive {
		if c == discarded {
			return e.optionalCallCode(x)
		}
		return e.optionalLoanValue(x, c)
	}
	return e.valueAdapt(e.optionalCallCode(x), x.Type(), c)
}

func (e *emitter) optionalCallCode(x *ir.OptionalCall) string {
	var subject string
	switch x.Mode {
	case "*":
		subject = e.expr(x.X, owned)
	case "&":
		if ir.OptionalMutableLoan(x.X) {
			subject = e.optionalLoan(x.X, true)
		} else {
			subject = "(" + e.place(x.X) + ").as_mut()"
		}
	default:
		subject = "(" + e.expr(x.X, natural) + ")"
		if !ir.OptionalReadLoan(x.X) {
			subject += ".as_ref()"
		}
	}
	bodyContext := owned
	if ir.OptionalReadLoan(x.Body) {
		bodyContext = natural
	} else if x.Exclusive || x.ReadView {
		bodyContext = view
	}
	value, absent := e.expr(x.Body, bodyContext), e.none
	switch x.Body.Type().Kind() {
	case ir.KVoid:
		absent = "()"
	case ir.KOptional:
		if x.Exclusive {
			value = "(" + value + ").as_mut()"
		}
	case ir.KNever:
	default:
		value = e.some + "(" + value + ")"
	}
	bind := e.varName(x.Bind)
	return "match " + subject + " { " + e.some + "(" + bind + ") => " + value + ", " + e.none + " => " + absent + " }"
}

func (e *emitter) runtimeSupport() {
	e.line("")
	e.line("mod zr_rt {")
	e.ind++
	if e.usesMathLimitation {
		e.line("pub(super) struct MathLimitation(pub(super) &'static str);")
	}
	if e.usesChecked {
		e.checkedSupport()
	}
	if e.usesRaise {
		e.line("pub(super) struct Failure { pub message: ::std::string::String }")
		e.line("pub(super) fn fail(message: &str) -> ! {")
		e.ind++
		e.line("::std::panic::panic_any(Failure { message: message.to_string() })")
		e.ind--
		e.line("}")
	}
	if e.usesErrorRaise || e.usesTasks {
		e.line("pub(super) fn raise(error: super::%s) -> ! { ::std::panic::panic_any(error) }", e.errorType)
	}
	if e.usesError {
		if e.usesDefer {
			e.chainedErrorSupport()
		}
		e.line("pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::%s {", e.errorType)
		e.ind++
		if e.usesDefer {
			e.line("let payload = match payload.downcast::<FailureChain>() {")
			e.line("    Ok(chain) => return Box::new(ChainedError(caught_error(chain.latest), caught_error(chain.previous))),")
			e.line("    Err(payload) => payload,")
			e.line("};")
		}
		if e.usesErrorRaise || e.usesTasks {
			e.line("let payload = match payload.downcast::<super::%s>() { Ok(error) => return *error, Err(payload) => payload };", e.errorType)
		}
		e.line("super::%s::from(message(payload.as_ref()))", e.errorType)
		e.ind--
		e.line("}")
	}
	if e.usesProcess {
		e.runtimeLines(processRuntime)
	}
	if e.usesStdi {
		e.line("pub(super) fn read_line() -> Option<::std::string::String> {")
		e.ind++
		e.line("let mut line = ::std::string::String::new();")
		e.line("match ::std::io::stdin().read_line(&mut line) {")
		e.ind++
		e.line("Ok(0) => None,")
		e.line("Ok(_) => { if line.ends_with('\\n') { line.pop(); if line.ends_with('\\r') { line.pop(); } } Some(line) },")
		e.line("Err(error) => fail(&error.to_string()),")
		e.ind--
		e.line("}")
		e.ind--
		e.line("}")
	}
	e.line("pub(super) fn run(main: fn()) {")
	e.ind++
	if e.usesMonotonic {
		e.line("monotonic_nanos();")
	}
	if e.usesChecked {
		e.line("::std::panic::set_hook(::std::boxed::Box::new(|_| PANIC_ORIGIN.with(|p| p.set(CURRENT_ORIGIN.with(|c| c.get())))));")
	} else {
		e.line("::std::panic::set_hook(::std::boxed::Box::new(|_| {}));")
	}
	e.line("if let Err(error) = ::std::panic::catch_unwind(main) {")
	e.ind++
	e.line("eprintln!(\"limitación: {}\", message(error.as_ref()));")
	e.line("::std::process::exit(1);")
	e.ind--
	e.line("}")
	e.ind--
	e.line("}")
	e.line("pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {")
	e.ind++
	if e.usesDefer {
		e.line(`if let Some(chain) = payload.downcast_ref::<FailureChain>() { return format!("{}\nfallo anterior: {}", message(chain.latest.as_ref()), message(chain.previous.as_ref())); }`)
	}
	if e.usesRaise {
		e.line("if let Some(e) = payload.downcast_ref::<Failure>() { return e.message.clone(); }")
	}
	if e.usesErrorRaise || e.usesTasks {
		if e.usesDefer {
			e.line("if let Some(e) = payload.downcast_ref::<super::%s>() { return e.as_ref().__zr_report(); }", e.errorType)
		} else {
			e.line("if let Some(e) = payload.downcast_ref::<super::%s>() { return e.to_string(); }", e.errorType)
		}
	}
	if e.usesMathLimitation {
		e.line("if let Some(e) = payload.downcast_ref::<MathLimitation>() { return e.0.to_string(); }")
	}
	e.line("let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())")
	e.line("    .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or(\"fallo de la máquina\");")
	e.line("if message.contains(\"overflow\") { \"overflow entero\".to_string() }")
	e.line("else if message.contains(\"divide by zero\") || message.contains(\"divisor of zero\") { \"división entera por cero\".to_string() }")
	e.line("else if message.contains(\"index out of bounds\") { \"índice fuera de rango\".to_string() }")
	e.line("else if message.contains(\"Option::unwrap()\") { \"valor vacío: revisa si es nil\".to_string() }")
	e.line("else { message.to_string() }")
	e.ind--
	e.line("}")
	e.timeSupport()
	if e.usesTasks {
		e.taskSupport()
		if e.usesAwaitable {
			e.runtimeLines(awaitableRuntime)
			if e.usesChecked {
				e.runtimeLines(awaitableOriginRuntime)
			}
		}
	}
	if e.usesYield {
		e.yieldSupport()
	}
	if e.usesDefer {
		e.deferSupport()
	}
	if e.usesDelayed && !e.usesDefer {
		for _, line := range strings.Split(strings.TrimSpace(liveRuntime), "\n") {
			e.line("%s", line)
		}
	}
	e.ind--
	e.line("}")
}

func (e *emitter) checkedSupport() {
	e.line("::std::thread_local! {")
	e.ind++
	e.line("static CURRENT_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) };")
	e.line("static PANIC_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) };")
	e.ind--
	e.line("}")
	e.line("static NEXT_ORIGIN: ::std::sync::atomic::AtomicU64 = ::std::sync::atomic::AtomicU64::new(1);")
	e.line("pub(super) fn origin() -> u64 { NEXT_ORIGIN.fetch_add(1, ::std::sync::atomic::Ordering::Relaxed) }")
	e.line("::std::thread_local! { static ARROW_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) }; }")
	e.line("pub(super) fn arrow_origin() -> Option<u64> { ARROW_ORIGIN.with(|c| c.take()) }")
	e.line("pub(super) fn checked_arrow<T>(origin: u64, call: impl FnOnce() -> T) -> T {")
	e.line("    struct Restore(Option<u64>); impl Drop for Restore { fn drop(&mut self) { ARROW_ORIGIN.with(|c| c.set(self.0)); } }")
	e.line("    let _restore = Restore(ARROW_ORIGIN.with(|c| c.replace(Some(origin)))); call()")
	e.line("}")
	e.line("pub(super) struct Origin(Option<u64>);")
	e.line("impl Origin {")
	e.ind++
	e.line("pub(super) fn enter(origin: Option<u64>) -> Self { Self(CURRENT_ORIGIN.with(|c| c.replace(origin))) }")
	e.ind--
	e.line("}")
	e.line("impl Drop for Origin {")
	e.ind++
	e.line("fn drop(&mut self) { CURRENT_ORIGIN.with(|c| c.set(self.0)); }")
	e.ind--
	e.line("}")
	e.line("pub(super) fn is_arithmetic_origin(payload: &(dyn ::std::any::Any + Send), origin: u64) -> bool {")
	e.ind++
	if e.usesDefer {
		e.line("if let Some(chain) = payload.downcast_ref::<FailureChain>() { return is_arithmetic_origin(chain.latest.as_ref(), origin); }")
	}
	if e.usesMathLimitation {
		e.line("if payload.is::<MathLimitation>() { return PANIC_ORIGIN.with(|p| p.get()) == Some(origin); }")
	}
	e.line("let native = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())")
	e.line("    .or_else(|| payload.downcast_ref::<&str>().copied());")
	e.line("PANIC_ORIGIN.with(|p| p.get()) == Some(origin) && native.is_some_and(|message| {")
	if e.usesShifts {
		e.line(`    message.starts_with("corrimiento de ") ||`)
	}
	e.line("    message.starts_with(\"attempt to \") && (message.ends_with(\"with overflow\") || message.ends_with(\"by zero\") || message.ends_with(\"divisor of zero\"))")
	e.line("})")
	e.ind--
	e.line("}")
}

func (e *emitter) deferSupport() {
	e.runtimeLines(failureChainRuntime)
	for _, line := range strings.Split(strings.TrimSpace(deferRuntime), "\n") {
		e.line("%s", line)
	}
	for _, line := range strings.Split(strings.TrimSpace(liveRuntime), "\n") {
		e.line("%s", line)
	}
	e.cleanupSupport(false)
	if e.usesTasks {
		e.cleanupSupport(true)
	}
}

func (e *emitter) cleanupSupport(wait bool) {
	if wait {
		e.line("pub(super) async fn cleanup_async<T>(result: &mut Result<T, Box<dyn ::std::any::Any + Send>>, original_failure: bool, action: impl Future<Output = ()>) {")
	} else {
		e.line("pub(super) fn cleanup<T>(result: &mut Result<T, Box<dyn ::std::any::Any + Send>>, original_failure: bool, action: impl FnOnce()) {")
	}
	e.ind++
	if e.usesChecked {
		e.line("let origin = PANIC_ORIGIN.with(|p| p.get());")
	}
	if wait {
		e.line("match catch_future(action).await {")
	} else {
		e.line("match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {")
	}
	e.line("    Err(error) => cleanup_failed(result, error),")
	if e.usesChecked {
		e.line("    _ => { if original_failure || result.is_err() { PANIC_ORIGIN.with(|p| p.set(origin)); } }")
	} else {
		e.line("    _ => {}")
	}
	e.line("}")
	e.ind--
	e.line("}")
}

const deferRuntime = `
pub(super) struct Once;
type CleanupFailure = Box<dyn ::std::any::Any + Send>;
// The future borrows state through this owner. Dropping a suspended future runs
// its registered actions before destroying the locals, without self references.
pub(super) struct Scope<S, F: FnMut(&mut S, bool) -> Option<CleanupFailure>> {
    pub state: S,
    action: Option<F>,
}
impl<S, F: FnMut(&mut S, bool) -> Option<CleanupFailure>> Scope<S, F> {
    pub(super) fn new(state: S, action: F) -> Self { Self { state, action: Some(action) } }
    pub(super) fn finish(&mut self, original_failure: bool) -> Option<CleanupFailure> {
        self.action.take().and_then(|mut action| action(&mut self.state, original_failure))
    }
}
impl<S, F: FnMut(&mut S, bool) -> Option<CleanupFailure>> Drop for Scope<S, F> {
    fn drop(&mut self) {
        let unwinding = ::std::thread::panicking();
        if let Some(error) = self.finish(unwinding) { if !unwinding { ::std::panic::resume_unwind(error); } }
    }
}
`

const liveRuntime = `
// Locals outlive the protected body so cleanup observes their final values.
pub(super) struct Live<T>(pub Option<T>);
impl<T> ::std::ops::Deref for Live<T> {
    type Target = T;
    fn deref(&self) -> &T { self.0.as_ref().unwrap() }
}
impl<T> ::std::ops::DerefMut for Live<T> {
    fn deref_mut(&mut self) -> &mut T { self.0.as_mut().unwrap() }
}
`

func (e *emitter) captureExpr(x ir.Expr) ir.Expr {
	if field := e.capturedField(x); field != nil {
		return field
	}
	if ref, ok := x.(*ir.VarRef); ok && e.captureOwned[ref.Var] {
		v := *ref.Var
		v.Name = e.captureNames[ref.Var]
		v.Param = false
		v.Borrowed = false
		v.Mode = ""
		return &ir.VarRef{Var: &v}
	}
	return x
}
func (e *emitter) compound(target string, typ ir.Type, op string, value ir.Expr) {
	c := owned
	if op == "+=" && typ == ir.String {
		c = view
	}
	e.line("%s %s %s;", target, op, e.expr(value, c))
}

func unindent(code string) string {
	var lines []string
	for _, line := range strings.Split(code, "\n") {
		lines = append(lines, strings.TrimPrefix(line, "    "))
	}
	return strings.Join(lines, "\n")
}

// A labelled block can diverge internally yet complete via its own return target.
func returnsTo(b *ir.Block, target string) bool {
	found := false
	ir.Walk(b, func(node any) bool {
		switch x := node.(type) {
		case *ir.Task, *ir.Arrow, *ir.Generator:
			return false
		case *ir.Return:
			found = found || x.Label == target
		case *ir.Break:
			found = found || x.Label == target
		}
		return true
	})
	return found
}

func rescueBinding(name string) string {
	if name == "_" {
		return "_"
	}
	return "mut " + ident(name)
}

// Un argumento o una variable que no es UTF-8 no se repara a escondidas.
const processRuntime = `pub(super) fn process_args() -> ::std::vec::Vec<::std::string::String> {
    ::std::env::args_os().skip(1).map(|arg| arg.into_string().unwrap_or_else(|_| panic!("un argumento no es texto UTF-8 válido"))).collect()
}
pub(super) fn process_env(name: &str) -> ::std::option::Option<::std::string::String> {
    ::std::env::var_os(name).map(|value| value.into_string().unwrap_or_else(|_| panic!("la variable {} no es texto UTF-8 válido", name)))
}
`
