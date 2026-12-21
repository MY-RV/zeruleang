package rust

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

// An action owns only values evaluated at registration. Live captures stay in
// their enclosing scope and are borrowed after the protected body has finished.
type deferAction struct {
	statement                  *ir.Defer
	origin                     *ir.Var
	payload                    []*ir.Var
	names                      []string
	stack, enum, variant, slot string
}

func directLocals(stmts []ir.Stmt) []*ir.Var {
	var vars []*ir.Var
	var walk func(ir.Stmt)
	walk = func(s ir.Stmt) {
		switch s := s.(type) {
		case *ir.Sequence:
			for _, child := range s.Stmts {
				walk(child)
			}
		case *ir.Let:
			if s.Var.Name != "_" {
				vars = append(vars, s.Var)
			}
		case *ir.Destructure:
			if s.Declare {
				for _, v := range s.Vars {
					if v.Name != "_" {
						vars = append(vars, v)
					}
				}
			}
		}
	}
	for _, s := range stmts {
		walk(s)
	}
	return vars
}

func (e *emitter) blockContents(b *ir.Block) {
	var delayed []*ir.Var
	if e.usesDelayed {
		for _, v := range directLocals(b.Stmts) {
			if v.Delayed && e.storageNames[v] == "" {
				if e.storageNames == nil {
					e.storageNames = map[*ir.Var]string{}
				}
				e.storageNames[v] = e.fresh("live")
				delayed = append(delayed, v)
			}
		}
		defer func() {
			for _, v := range delayed {
				delete(e.storageNames, v)
			}
		}()
	}
	targets := []string{b.Label}
	target := e.deferTargets[b.Label]
	for from, to := range e.deferAlias {
		if to == b.Label {
			targets = append(targets, from)
			target = target || e.deferTargets[from]
		}
	}
	body := func() {
		for _, s := range b.Stmts {
			e.stmt(s)
		}
	}
	if !target {
		// An inner defer may take a variable bound in this outer scope.
		for _, v := range directLocals(b.Stmts) {
			if !v.DeferredTake || e.storageNames[v] != "" {
				continue
			}
			if e.storageNames == nil {
				e.storageNames = map[*ir.Var]string{}
			}
			n := e.fresh("live")
			e.storageNames[v], e.hoisted[v] = n, true
			e.line("let mut %s: crate::zr_rt::Live<%s> = crate::zr_rt::Live(::std::option::Option::None);", n, e.localStorage(v))
			defer delete(e.storageNames, v)
			defer delete(e.hoisted, v)
		}
	}
	if target {
		if e.plainDefers(b, targets) {
			return
		}
		e.deferredScope(b.Stmts, targets, directLocals(b.Stmts), ir.Void, b.Diverges, body)
	} else {
		body()
	}
}

func (e *emitter) deferredScope(root any, targets []string, locals []*ir.Var, typ ir.Type, diverges bool, body func()) {
	priorAsync := e.async
	waits := ir.Waits(root)
	ir.Walk(root, func(node any) bool {
		switch node.(type) {
		case *ir.Arrow, *ir.Task, *ir.Generator, *ir.Defer:
			return false
		case *ir.YieldStmt:
			waits = true
		}
		return true
	})
	e.async = e.async && waits
	defer func() { e.async = priorAsync }()
	target := map[string]bool{}
	oldActive := e.activeDefers
	e.activeDefers = map[string]bool{}
	for k, v := range oldActive {
		e.activeDefers[k] = v
	}
	for _, label := range targets {
		target[label] = true
		e.activeDefers[label] = true
	}
	defer func() { e.activeDefers = oldActive }()
	var actions []*deferAction
	ir.Walk(root, func(node any) bool {
		switch n := node.(type) {
		case *ir.Arrow, *ir.Task:
			return false
		case *ir.Defer:
			if target[n.Target] {
				a := &deferAction{statement: n}
				seen := map[*ir.Var]bool{}
				add := func(v *ir.Var) {
					if !seen[v] {
						seen[v] = true
						a.payload = append(a.payload, v)
						a.names = append(a.names, e.fresh("deferred"))
					}
				}
				if e.usesChecked {
					a.origin = &ir.Var{Name: e.fresh("defer_origin"), Type: ir.OptionalOf(ir.U64)}
					add(a.origin)
				}
				for _, input := range n.Inputs {
					add(input.Var)
				}
				for _, v := range n.Moves {
					add(v)
				}
				for _, v := range n.Captures {
					if _, key := v.Type.(*ir.Ref); key {
						add(v)
					}
				}
				actions = append(actions, a)
			}
			return false
		}
		return true
	})
	if len(actions) == 0 {
		body()
		return
	}
	direct := map[*ir.Defer]bool{}
	var mark func(ir.Stmt)
	mark = func(s ir.Stmt) {
		switch s := s.(type) {
		case *ir.Sequence:
			for _, child := range s.Stmts {
				mark(child)
			}
		case *ir.Defer:
			direct[s] = true
		}
	}
	if statements, ok := root.([]ir.Stmt); ok {
		for _, s := range statements {
			mark(s)
		}
	}
	static := true
	for _, a := range actions {
		static = static && direct[a.statement]
	}
	// Borrowed views have no destructor and normally stay inside the
	// body. Only views needed by cleanup require a borrowed live slot.
	captured := map[*ir.Var]bool{}
	for _, a := range actions {
		for _, v := range a.statement.Captures {
			captured[v] = true
		}
	}
	kept := make([]*ir.Var, 0, len(locals))
	for _, v := range locals {
		if !v.IsView || captured[v] {
			kept = append(kept, v)
		}
	}
	locals = kept
	oldImmutable := e.immutableSlots
	e.immutableSlots = map[*ir.Var]bool{}
	for v, on := range oldImmutable {
		e.immutableSlots[v] = on
	}
	defer func() { e.immutableSlots = oldImmutable }()
	// A shared, single-initialization slot lets a cursor and read-only cleanup
	// borrow the same owner independently. Reassigned includes mutable calls.
	// Direct declarations can initialize once; assignments retain mutable Live.
	hasCursor := false
	for _, v := range locals {
		hasCursor = hasCursor || ir.LazyCursorElem(v.Type) != nil
	}
	if hasCursor {
		var immutable func(ir.Stmt)
		immutable = func(stmt ir.Stmt) {
			switch stmt := stmt.(type) {
			case *ir.Sequence:
				for _, child := range stmt.Stmts {
					immutable(child)
				}
			case *ir.Let:
				v := stmt.Var
				if !v.Reassigned && !v.IsView && captured[v] {
					e.immutableSlots[v] = true
				}
			}
		}
		if statements, ok := root.([]ir.Stmt); ok {
			for _, stmt := range statements {
				immutable(stmt)
			}
		}
	}
	oldViews := e.deferOwnedViews
	e.deferOwnedViews = map[*ir.Var]bool{}
	for v, on := range oldViews {
		e.deferOwnedViews[v] = on
	}
	defer func() { e.deferOwnedViews = oldViews }()
	oldStorage, oldHoisted := e.storageNames, e.hoisted
	e.storageNames = map[*ir.Var]string{}
	e.hoisted = map[*ir.Var]bool{}
	for k, v := range oldStorage {
		e.storageNames[k] = v
	}
	for k, v := range oldHoisted {
		e.hoisted[k] = v
	}
	defer func() { e.storageNames, e.hoisted = oldStorage, oldHoisted }()
	for _, v := range locals {
		n := e.fresh("live")
		e.storageNames[v], e.hoisted[v] = n, true
		// A borrowed string can be rebound and release its old owner.
		// Retain its immutable contents, so the cleanup slot does not prolong
		// that owner's loan; reads still expose the original string view.
		if v.IsView && !v.MixedView && ir.IsText(v.Type) {
			e.deferOwnedViews[v] = true
		}
		t := e.localStorage(v)
		if v.MixedView {
			t = e.viewType(v.Type, "'_", true)
		} else if v.IsView && !e.deferOwnedViews[v] {
			t = e.rustType(v.Type, true)
		}
		if f, ok := v.Type.(*ir.Function); ok {
			t = e.localFunctionType(v, f)
		}
		if e.immutableSlots[v] {
			cell := "::std::cell::OnceCell"
			if e.usesTasks {
				cell = "::std::sync::OnceLock"
			}
			e.line("let mut %s: %s<%s> = %s::new();", n, cell, t, cell)
		} else {
			e.line("let mut %s: crate::zr_rt::Live<%s> = crate::zr_rt::Live(::std::option::Option::None);", n, t)
		}
	}
	oldActions := e.deferActions
	e.deferActions = map[*ir.Defer]*deferAction{}
	for k, v := range oldActions {
		e.deferActions[k] = v
	}
	defer func() { e.deferActions = oldActions }()
	enum, stack := e.fresh("actions"), e.fresh("pending")
	var params, types []string
	for i, a := range actions {
		e.deferActions[a.statement] = a
		var ts []string
		for _, v := range a.payload {
			t := e.localStorage(v)
			if f, ok := v.Type.(*ir.Function); ok {
				t = e.localFunctionType(v, f)
			}
			ts = append(ts, t)
		}
		payload := "(" + tupleItems(ts) + ")"
		if static {
			a.slot = e.fresh("pending")
			e.line("let mut %s: ::std::option::Option<%s> = ::std::option::Option::None;", a.slot, payload)
		} else {
			a.enum, a.stack, a.variant = enum, stack, fmt.Sprintf("Action%d", i)
			params = append(params, fmt.Sprintf("P%d", i))
			types = append(types, payload)
		}
	}
	if !static {
		e.line("enum %s<%s> {", enum, strings.Join(params, ", "))
		for i, a := range actions {
			e.line("    %s(%s),", a.variant, params[i])
		}
		e.line("}")
		e.line("let mut %s: ::std::vec::Vec<%s<%s>> = ::std::vec::Vec::new();", stack, enum, strings.Join(types, ", "))
	}
	waitingCleanup := false
	for _, a := range actions {
		waitingCleanup = waitingCleanup || ir.Waits(a.statement.Body)
	}
	drain := func(result, failed string) {
		emit := func(a *deferAction) {
			oldNames, oldOwned := e.captureNames, e.captureOwned
			e.captureNames = map[*ir.Var]string{}
			e.captureOwned = map[*ir.Var]bool{}
			for k, v := range oldNames {
				e.captureNames[k] = v
			}
			for k, v := range oldOwned {
				e.captureOwned[k] = v
			}
			for i, v := range a.payload {
				e.captureNames[v], e.captureOwned[v] = a.names[i], true
			}
			await := ir.Waits(a.statement.Body)
			if await {
				e.line("crate::zr_rt::cleanup_async(&mut %s, %s, async {", result, failed)
			} else {
				e.line("crate::zr_rt::cleanup(&mut %s, %s, || {", result, failed)
			}
			e.ind++
			for _, name := range a.names {
				e.line("let mut %s = %s;", name, name)
			}
			priorAsync, catches := e.async, e.catches
			e.async = await
			e.catches = nil
			priorChecked, priorDeferred := e.checked, e.deferredOrigin
			e.checked, e.deferredOrigin = "", ""
			if a.origin != nil {
				e.deferredOrigin = e.captureNames[a.origin]
				e.line("let %s = crate::zr_rt::Origin::enter(%s);", e.fresh("origin"), e.deferredOrigin)
			}
			e.rescueValue(a.statement.Body, ir.Void, "")
			e.checked, e.deferredOrigin = priorChecked, priorDeferred
			e.async, e.catches = priorAsync, catches
			e.ind--
			if await {
				e.line("}).await;")
			} else {
				e.line("});")
			}
			e.captureNames, e.captureOwned = oldNames, oldOwned
		}
		pattern := func(a *deferAction) string {
			var ns []string
			for _, n := range a.names {
				ns = append(ns, "mut "+n)
			}
			return "(" + tupleItems(ns) + ")"
		}
		if static {
			for i := len(actions) - 1; i >= 0; i-- {
				a := actions[i]
				e.line("if let ::std::option::Option::Some(%s) = %s.take() {", pattern(a), a.slot)
				e.ind++
				emit(a)
				e.ind--
				e.line("}")
			}
		} else {
			action := e.fresh("action")
			e.line("while let ::std::option::Option::Some(%s) = %s.pop() {", action, stack)
			e.ind++
			e.line("match %s {", action)
			e.ind++
			for _, a := range actions {
				e.line("%s::%s(%s) => {", enum, a.variant, pattern(a))
				e.ind++
				emit(a)
				e.ind--
				e.line("}")
			}
			e.ind--
			e.line("}")
			e.ind--
			e.line("}")
		}
	}
	run := func(cleanup func(string)) {
		e.protectedCleanup(typ, body, func(failure string) { e.line("::std::panic::resume_unwind(%s)", failure) }, func(value string) {
			if diverges {
				e.line("unreachable!()")
			} else {
				e.line("%s", value)
			}
		}, cleanup)
	}
	if e.async && !waitingCleanup {
		e.deferredFrame(locals, actions, &stack, drain, run)
	} else {
		run(func(result string) {
			failed := e.fresh("failed")
			e.line("let %s = %s.is_err();", failed, result)
			cleanupResult := e.fresh("cleanup_result")
			e.line("let mut %s: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());", cleanupResult)
			drain(cleanupResult, failed)
			failure := e.fresh("cleanup_failure")
			e.line("if let ::std::result::Result::Err(%s) = %s { %s = ::std::result::Result::Err(%s); }", failure, cleanupResult, result, failure)
		})
	}
}

func (e *emitter) emitDefer(s *ir.Defer) {
	a := e.deferActions[s]
	if a == nil {
		panic("defer without target")
	}
	if a.origin != nil {
		e.line("let %s = %s;", a.origin.Name, e.checkedOrigin())
	}
	for _, input := range s.Inputs {
		e.line("let mut %s = %s;", e.varName(input.Var), e.expr(input.Value, owned))
	}
	var values []string
	for _, v := range a.payload {
		value := e.expr(&ir.VarRef{Var: v}, owned)
		if _, key := v.Type.(*ir.Ref); key {
			value = "(" + e.expr(&ir.VarRef{Var: v}, natural) + ").clone()"
		}
		values = append(values, value)
	}
	payload := "(" + tupleItems(values) + ")"
	if a.slot != "" {
		e.line("%s = ::std::option::Option::Some(%s);", a.slot, payload)
	} else {
		e.line("%s.push(%s::%s(%s));", a.stack, a.enum, a.variant, payload)
	}
}

// Straight-line, non-panicking scopes need no storage or unwind boundary. Keep
// their cleanup as ordinary statements, evaluating a return value before it.
func plainDeferExpr(x ir.Expr) bool {
	if x == nil {
		return true
	}
	switch x := x.(type) {
	case *ir.Const, *ir.Str:
		return true
	case *ir.VarRef:
		return ir.IsCopy(x.Type())
	case *ir.FieldRef:
		return ir.IsCopy(x.Type()) && plainDeferExpr(x.X)
	case *ir.StructLit:
		if !ir.IsCopy(x.Type()) {
			return false
		}
		for _, f := range x.Fields {
			if !plainDeferExpr(f.Value) {
				return false
			}
		}
		return true
	}
	return false
}

// A field assignment only needs an addressable base. It neither reads nor
// copies the complete struct, so a non-Copy owner is still straight-line.
func plainDeferPlace(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.VarRef:
		return true
	case *ir.FieldRef:
		return plainDeferPlace(x.X)
	}
	return false
}

func plainDeferStmt(s ir.Stmt) bool {
	switch s := s.(type) {
	case *ir.Let:
		return ir.IsCopy(s.Var.Type) && plainDeferExpr(s.Value)
	case *ir.Assign:
		return s.Op == "=" && ir.IsCopy(s.Var.Type) && plainDeferExpr(s.Value)
	case *ir.FieldAssign:
		return s.Op == "=" && plainDeferPlace(s.Target) && plainDeferExpr(s.Value)
	}
	return false
}
func plainDeferActions(b *ir.Block, targets []string) []*ir.Defer {
	target := map[string]bool{}
	for _, t := range targets {
		target[t] = true
	}
	var actions []*ir.Defer
	for i, s := range b.Stmts {
		switch s := s.(type) {
		case *ir.Defer:
			if !target[s.Target] || s.Body.Rescue != nil || len(s.Inputs) > 0 || len(s.Moves) > 0 {
				return nil
			}
			for _, child := range s.Body.Stmts {
				if !plainDeferStmt(child) {
					return nil
				}
			}
			actions = append(actions, s)
		case *ir.Return:
			if i != len(b.Stmts)-1 || !plainDeferExpr(s.Value) {
				return nil
			}
		default:
			if !plainDeferStmt(s) {
				return nil
			}
		}
	}
	return actions
}
func (e *emitter) plainDefers(b *ir.Block, targets []string) bool {
	actions := plainDeferActions(b, targets)
	if len(actions) == 0 {
		return false
	}
	cleanup := func() {
		for i := len(actions) - 1; i >= 0; i-- {
			for _, s := range actions[i].Body.Stmts {
				e.stmt(s)
			}
		}
	}
	for _, s := range b.Stmts {
		switch s := s.(type) {
		case *ir.Defer:
		case *ir.Return:
			code := "()"
			typ := ir.Void
			rustType := ""
			if s.Value != nil {
				code = e.fresh("return")
				typ = s.Value.Type()
				var value string
				value, rustType = e.returnValue(s.Value, s.Label, s.Borrow)
				e.line("let %s = %s;", code, value)
			}
			cleanup()
			e.exitCode("return", s.Label, code, typ, rustType)
			return true
		default:
			e.stmt(s)
		}
	}
	cleanup()
	return true
}

func (e *emitter) deferredFrame(locals []*ir.Var, actions []*deferAction, stack *string, drain func(string, string), run func(func(string))) {
	oldNames, oldOwned, oldLocks := e.captureNames, e.captureOwned, e.sharedLocks
	e.captureNames = map[*ir.Var]string{}
	e.captureOwned = map[*ir.Var]bool{}
	for k, v := range oldNames {
		e.captureNames[k] = v
	}
	for k, v := range oldOwned {
		e.captureOwned[k] = v
	}
	e.sharedLocks = append([]sharedGuard{}, oldLocks...)
	defer func() { e.captureNames, e.captureOwned, e.sharedLocks = oldNames, oldOwned, oldLocks }()
	var values []string
	var setters []func(string)
	add := func(value string, set func(string)) {
		index := len(values)
		values = append(values, value)
		setters = append(setters, func(base string) { set(fmt.Sprintf("%s.%d", base, index)) })
	}
	if actions[0].slot != "" {
		for _, a := range actions {
			a := a
			add(a.slot, func(n string) { a.slot = n })
		}
	} else {
		add(*stack, func(n string) {
			*stack = n
			for _, a := range actions {
				a.stack = n
			}
		})
	}
	local := map[*ir.Var]bool{}
	// Live slots stay outside the guard, in declaration order. This lets a
	// borrowed cursor reference another local without making the guard's state
	// self-referential; the guard drops first and locals then drop in reverse.
	for _, v := range locals {
		local[v] = true
	}
	seen := map[*ir.Var]bool{}
	for _, a := range actions {
		payload := map[*ir.Var]bool{}
		for _, v := range a.payload {
			payload[v] = true
		}
		for _, v := range a.statement.Captures {
			if payload[v] || seen[v] {
				continue
			}
			seen[v] = true
			if e.immutableSlots[v] && e.storageNames[v] != "" {
				// The callback borrows this slot directly and immutably, so
				// cursor loans never borrow the guard itself.
				continue
			}
			if local[v] || v.DeferredTake && e.storageNames[v] != "" {
				add("&mut "+e.storageNames[v], func(n string) { e.storageNames[v] = "(*" + n + ")" })
				continue
			}
			name := e.varName(v)
			// Parameters retain their existing borrow mode; owned captures and locals
			// lend their actual storage to the frame for the duration of this scope.
			if !v.LockValue && !e.captureOwned[v] && v.Mode == "&" && (ir.IsOwned(v.Type) || v.Type.Kind() == ir.KStruct) {
				add("&mut *"+name, func(n string) { e.captureNames[v] = n })
			} else {
				borrow := "&mut "
				if !e.captureOwned[v] && (v.LockValue && v.Mode == "" || v.Param && v.Mode != "*" || v.Borrowed || e.loopVars[v] || v == e.receiver && v.Mode != "*") {
					borrow = "&"
				}
				add(borrow+name, func(n string) { e.captureNames[v] = "(*" + n + ")" })
			}
		}
	}
	for i, g := range oldLocks {
		i := i
		add("&mut *"+g.Name, func(n string) { e.sharedLocks[i].Name = n })
	}
	guard, state, original := e.fresh("scope"), e.fresh("state"), e.fresh("original_failure")
	e.line("let mut %s = crate::zr_rt::Scope::new((%s), |%s, %s| {", guard, tupleItems(values), state, original)
	e.ind++
	for _, set := range setters {
		set(state)
	}
	result := e.fresh("cleanup_result")
	e.line("let mut %s: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());", result)
	drain(result, original)
	e.line("%s.err()", result)
	e.ind--
	e.line("});")
	for _, set := range setters {
		set(guard + ".state")
	}
	run(func(result string) {
		failed := e.fresh("failed")
		e.line("let %s = %s.is_err();", failed, result)
		failure := e.fresh("cleanup_failure")
		e.line("if let ::std::option::Option::Some(%s) = %s.finish(%s) { %s = ::std::result::Result::Err(%s); }", failure, guard, failed, result, failure)
	})
}
