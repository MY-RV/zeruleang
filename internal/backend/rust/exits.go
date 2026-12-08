package rust

import (
	"fmt"
	"github.com/my-rv/zeruleang/internal/ir"
	"strings"
)

type flowExit struct {
	kind, label, variant string
	typ                  ir.Type
}
type catchBoundary struct {
	name  string
	local map[string]bool
	exits []flowExit
}

// Los límites de catch transportan las salidas de control como datos, sin lanzarlas.
func (e *emitter) exit(kind, target string, value ir.Expr) {
	code := "()"
	typ := ir.Void
	if value != nil {
		code = e.expr(value, owned)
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
	e.exitCode(kind, target, code, typ)
}
func (e *emitter) exitCode(kind, target, code string, typ ir.Type) {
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
				b.exits = append(b.exits, flowExit{kind, target, variant, typ})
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
	return e.rustType(t, false)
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
	types := []string{e.resultType(t)}
	if len(boundary.exits) > 0 {
		for _, x := range boundary.exits {
			types = append(types, e.resultType(x.typ))
		}
		if e.async {
			e.line("match crate::zr_rt::catch_future(async {")
		} else {
			e.line("match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> %s<%s> {", boundary.name, strings.Join(types, ", "))
		}
	} else {
		if e.async {
			e.line("match crate::zr_rt::catch_future(async {")
		} else {
			e.line("match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {")
		}
	}
	e.ind++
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
	if e.async {
		e.line("}).await {")
	} else {
		e.line("})) {")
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
		e.exitCode(x.kind, x.label, value, x.typ)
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
	if b.Rescue == nil {
		e.labelledBody(b, t, scope)
		return
	}
	e.protectedResult(t, func() { e.labelledBody(b, t, scope) }, func(payload string) {
		e.line("let %s = %s { msg: crate::%s::message(%s.as_ref()) };", rescueBinding(b.Rescue.Error.Name), e.errorName(), e.runtime, payload)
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

// Las capturas vivas tienen almacenamiento antes de la pila de limpieza: al desenrollar,
// esa pila se destruye antes que las variables. El checker impide mover sus dueños.
// Cada callback presta el valor solo durante su ejecución; los callbacks corren en serie.
func (e *emitter) blockContents(b *ir.Block) {
	target := e.deferTargets[b.Label]
	for from, to := range e.deferAlias {
		if to == b.Label && e.deferTargets[from] {
			target = true
		}
	}
	if target {
		var mark func(ir.Stmt)
		mark = func(s ir.Stmt) {
			switch s := s.(type) {
			case *ir.Sequence:
				for _, s := range s.Stmts {
					mark(s)
				}
			case *ir.Let:
				if s.Var.Name != "_" {
					e.hoisted[s.Var] = true
				}
			case *ir.Destructure:
				if s.Declare {
					for _, v := range s.Vars {
						if v.Name != "_" {
							e.hoisted[v] = true
						}
					}
				}
			}
		}
		for _, s := range b.Stmts {
			mark(s)
		}
	}
	if e.storageNames == nil {
		e.storageNames = map[*ir.Var]string{}
	}
	var name func(*ir.Var)
	name = func(v *ir.Var) {
		if e.hoisted[v] && e.storageNames[v] == "" {
			e.storageNames[v] = e.fresh()
		}
	}
	var hoist func(ir.Stmt)
	hoist = func(s ir.Stmt) {
		switch s := s.(type) {
		case *ir.Sequence:
			for _, s := range s.Stmts {
				hoist(s)
			}
		case *ir.Let:
			name(s.Var)
			if e.hoisted[s.Var] {
				e.line("let mut %s: %s;", e.varName(s.Var), e.rustType(s.Var.Type, false))
			}
		case *ir.Destructure:
			if s.Declare {
				for _, v := range s.Vars {
					name(v)
					if e.hoisted[v] {
						e.line("let mut %s: %s;", e.varName(v), e.rustType(v.Type, false))
					}
				}
			}
		}
	}
	for _, s := range b.Stmts {
		hoist(s)
	}
	if target {
		name := e.fresh()
		e.deferStacks[b.Label] = name
		for from, to := range e.deferAlias {
			if to == b.Label {
				e.deferStacks[from] = name
			}
		}
		e.line("let mut %s = crate::%s::Defers(::std::vec::Vec::new());", name, e.runtime)
	}
	for _, s := range b.Stmts {
		e.stmt(s)
	}
}
func (e *emitter) emitDefer(s *ir.Defer) {
	for _, input := range s.Inputs {
		e.line("let mut %s = %s;", e.varName(input.Var), e.expr(input.Value, owned))
	}
	priorAsync := e.async
	e.async = false
	defer func() { e.async = priorAsync }()
	priorLocks := e.sharedLocks
	e.sharedLocks = append([]sharedGuard{}, priorLocks...)
	for i, guard := range priorLocks {
		pointer := e.fresh("defer_lock")
		e.line("let %s = &raw mut *%s;", pointer, guard.Name)
		e.sharedLocks[i].Name = pointer
	}
	defer func() { e.sharedLocks = priorLocks }()
	moved := map[*ir.Var]bool{}
	for _, v := range s.Moves {
		moved[v] = true
	}
	prior := e.captureNames
	e.captureNames = map[*ir.Var]string{}
	for v, n := range prior {
		e.captureNames[v] = n
	}
	priorOwned := e.captureOwned
	e.captureOwned = map[*ir.Var]bool{}
	for v, b := range priorOwned {
		e.captureOwned[v] = b
	}
	for _, v := range s.Captures {
		name := e.fresh()
		if moved[v] {
			e.line("let mut %s = %s;", name, e.expr(&ir.VarRef{Var: v}, owned))
			e.captureNames[v] = name
			e.captureOwned[v] = true
		} else {
			if _, key := v.Type.(*ir.Ref); key {
				e.line("let %s = (%s).clone();", name, e.expr(&ir.VarRef{Var: v}, natural))
				e.captureNames[v], e.captureOwned[v] = name, true
				continue
			}
			if !e.captureOwned[v] && v.Mode == "&" && (ir.IsOwned(v.Type) || v.Type.Kind() == ir.KStruct) {
				e.line("let %s = &raw mut *%s;", name, e.varName(v))
				e.captureNames[v] = "(&mut *" + name + ")"
			} else {
				mut := "mut"
				if !e.captureOwned[v] && (v.Param && v.Mode != "*" || v.Borrowed || e.loopVars[v] || v == e.receiver && v.Mode != "*") {
					mut = "const"
				}
				e.line("let %s = &raw %s %s;", name, mut, e.varName(v))
				e.captureNames[v] = "(*" + name + ")"
			}
		}
	}
	e.line("%s.0.push(::std::boxed::Box::new(move || unsafe {", e.deferStacks[s.Target])
	e.ind++
	// Un defer no puede transferir control al cuerpo que lo registró.
	catches := e.catches
	e.catches = nil
	if e.usesChecked {
		origin := "None"
		if e.checked != "" {
			origin = "Some(" + e.checked + ")"
		}
		e.line("let %s = crate::zr_rt::Origin::enter(%s);", e.fresh("origin"), origin)
	}
	e.rescueValue(s.Body, ir.Void, "")
	e.catches = catches
	e.ind--
	e.line("}));")
	e.captureNames = prior
	e.captureOwned = priorOwned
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
			e.line("if !crate::%s::is_origin(%s.as_ref(), %s) { ::std::panic::resume_unwind(%s); }", e.runtime, payload, origin, payload)
			e.line("(%s, %s(%s { msg: crate::%s::message(%s.as_ref()) }))", e.none, e.some, e.errorName(), e.runtime, payload)
		}, func(value string) {
			if x.T.Kind() == ir.KOptional {
				e.line("(%s, %s)", value, e.none)
			} else {
				e.line("(%s(%s), %s)", e.some, value, e.none)
			}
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
		access += "." + ident(x.Field.Name)
	}
	method := "map"
	if x.T.Kind() == ir.KOptional {
		method = "and_then"
	}
	if !x.Len && !ir.IsCopy(x.T) {
		access = "(" + access + ").clone()"
	}
	code := "(" + e.expr(x.X, natural) + ").as_ref()." + method + "(|" + value + "| " + access + ")"
	return e.valueAdapt(code, x.Type(), c)
}

func (e *emitter) runtimeSupport() {
	e.line("")
	e.line("mod zr_rt {")
	e.ind++
	if e.usesChecked {
		e.checkedSupport()
	}
	if e.usesRaise {
		e.line("pub(super) struct Failure { pub message: ::std::string::String, pub origin: Option<u64> }")
		e.line("pub(super) fn fail(message: &str, origin: Option<u64>) -> ! {")
		e.ind++
		e.line("::std::panic::panic_any(Failure { message: message.to_string(), origin })")
		e.ind--
		e.line("}")
	}
	e.line("pub(super) fn run(main: fn()) {")
	e.ind++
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
	if e.usesRaise {
		e.line("if let Some(e) = payload.downcast_ref::<Failure>() { return e.message.clone(); }")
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
	if e.usesRefs {
		e.refSupport()
	}
	if e.usesTasks {
		e.taskSupport()
	}
	if e.usesSync {
		e.syncSupport()
	}
	if e.usesDefer {
		e.deferSupport()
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
	e.line("pub(super) fn is_origin(payload: &(dyn ::std::any::Any + Send), origin: u64) -> bool {")
	e.ind++
	if e.usesRaise {
		e.line("if let Some(e) = payload.downcast_ref::<Failure>() { return e.origin == Some(origin); }")
	}
	e.line("PANIC_ORIGIN.with(|p| p.get()) == Some(origin)")
	e.ind--
	e.line("}")
}

func (e *emitter) deferSupport() {
	e.line("pub(super) struct Defers<'a>(pub ::std::vec::Vec<::std::boxed::Box<dyn FnOnce() + 'a>>);")
	e.line("impl Drop for Defers<'_> {")
	e.ind++
	e.line("fn drop(&mut self) {")
	e.ind++
	e.line("let unwinding = ::std::thread::panicking();")
	if e.usesChecked {
		e.line("let original_origin = PANIC_ORIGIN.with(|p| p.get());")
	}
	e.line("let mut failure = None;")
	e.line("while let Some(action) = self.0.pop() {")
	e.ind++
	e.line("if let Err(error) = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {")
	e.ind++
	if e.usesChecked {
		e.line("failure = Some((error, PANIC_ORIGIN.with(|p| p.get())));")
	} else {
		e.line("failure = Some(error);")
	}
	e.ind--
	e.line("}")
	e.ind--
	e.line("}")
	if e.usesChecked {
		e.line("if unwinding { PANIC_ORIGIN.with(|p| p.set(original_origin)); }")
		e.line("else if let Some((error, origin)) = failure {")
		e.ind++
		e.line("PANIC_ORIGIN.with(|p| p.set(origin));")
		e.line("::std::panic::resume_unwind(error);")
		e.ind--
		e.line("}")
	} else {
		e.line("if !unwinding { if let Some(error) = failure { ::std::panic::resume_unwind(error); } }")
	}
	e.ind--
	e.line("}")
	e.ind--
	e.line("}")
}

func (e *emitter) captureExpr(x ir.Expr) ir.Expr {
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
		case *ir.Task, *ir.TaskCall, *ir.Arrow, *ir.Generator:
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
