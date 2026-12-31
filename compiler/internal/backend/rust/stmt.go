// Emisión de sentencias y bloques.
package rust

import (
	"fmt"
	"maps"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

func (e *emitter) stmts(b *ir.Block) {
	e.ind++
	e.rescueValue(b, ir.Void, "")
	e.ind--
}

func (e *emitter) stmt(s ir.Stmt) {
	if region := e.manual[s]; region != nil {
		if branch, ok := s.(*ir.If); ok {
			e.ifChain(branch, "")
			return
		}
		defer e.enterManual(region, s)()
	}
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
	case *ir.PointerAssign:
		e.pointerAssign(s)
	case *ir.Let:
		if e.deferDrops[s.Var] != nil {
			defer e.registerDrop(s.Var)
		}
		if s.Var.LockAddress && s.Value != nil {
			defer func() {
				if e.lockLocals == nil {
					e.lockLocals = make(map[*ir.Var]string)
				}
				name := e.generatedName("__zr_local")
				e.lockLocals[s.Var] = name
				e.line("let %s = ::zrrt::lock::__zr_local(&%s);", name, e.varName(s.Var))
			}()
		}
		if keys, ok := s.Value.(*ir.LockKeys); ok {
			value := e.lockKeys(keys)
			if n := e.storageNames[s.Var]; n != "" {
				e.line("%s.0 = ::std::option::Option::Some(%s);", n, value)
			} else {
				e.line("let %s = %s;", ident(s.Var.Name), value)
			}
			return
		}
		if s.Value == nil {
			if n := e.storageNames[s.Var]; n != "" && !e.hoisted[s.Var] {
				typ := e.localStorage(s.Var)
				if f, ok := s.Var.Type.(*ir.Function); ok {
					typ = e.localFunctionType(s.Var, f)
				}
				e.line("let mut %s: crate::zr_rt::Live<%s> = crate::zr_rt::Live(::std::option::Option::None);", n, typ)
			}
			return
		}
		if s.Var.Name == "_" && ir.LazyCursorElem(s.Var.Type) != nil {
			e.line("::std::mem::drop(%s);", e.storageValue(s.Value, owned, s.Var.MemoryBacked))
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
				e.line("assert!(%s.set(%s).is_ok());", n, e.storageValue(s.Value, owned, s.Var.MemoryBacked))
			} else {
				e.line("%s.0 = ::std::option::Option::Some(%s);", n, e.storageValue(s.Value, owned, s.Var.MemoryBacked))
			}
			return
		}
		mut := ""
		if s.Var.Reassigned {
			mut = "mut "
		}
		typ := e.localStorage(s.Var)
		if f, ok := s.Var.Type.(*ir.Function); ok {
			typ = e.localFunctionType(s.Var, f)
		}
		e.line("let %s%s: %s = %s;", mut, ident(s.Var.Name), typ, e.storageValue(s.Value, owned, s.Var.MemoryBacked))
	case *ir.Assign:
		if s.Var.IsView && (!s.Var.MutableView || s.Op == "=") {
			value := e.localView(s.Var, s.Value)
			if s.Var.Type != ir.String && !s.Var.OptionalReadView && !s.Var.MixedView && !s.Var.MutableView {
				value = e.argument(s.Value, &ir.Var{Type: s.Var.Type})
			}
			if n := e.storageNames[s.Var]; n != "" && e.captureNames[s.Var] == "" {
				if e.deferOwnedViews[s.Var] {
					value = e.textOwned(value, s.Var.Type)
				}
				e.line("%s.0 = ::std::option::Option::Some(%s);", n, value)
			} else {
				e.assign(e.varName(s.Var), s.Var.Type, s.Op, value)
			}
			return
		}
		if s.Protocol != nil {
			e.protocolAssign(&ir.VarRef{Var: s.Var}, s.Protocol, s.Value)
			return
		}
		if n := e.storageNames[s.Var]; n != "" && e.captureNames[s.Var] == "" && s.Op == "=" {
			e.line("%s.0 = ::std::option::Option::Some(%s);", n, e.storageValue(s.Value, owned, s.Var.MemoryBacked))
			return
		}
		c := owned
		if s.Op == "+=" && s.Var.Type == ir.String {
			c = view
		}
		if s.Var.Global != nil {
			// Termina los préstamos de la derecha antes de escribir (n = n + 1).
			e.indexedAssign(&ir.VarRef{Var: s.Var}, s.Op, s.Value)
			return
		}
		target := e.varName(s.Var)
		if s.Var.MutableView || s.Var.Param && s.Var.Mode == "&" {
			target = "(*" + target + ")"
		}
		value := e.assignmentValue(s.Var.Type, s.Op, s.Value, c, s.Var.MemoryBacked)
		if method := checkedMethod(s.Op); e.checked != "" && method != "" && ir.IsInt(s.Var.Type) {
			switch s.Value.(type) {
			case *ir.Const, *ir.VarRef:
				e.line("%s = %s;", target, e.checkedInt(s.Var.Type, method, target, value))
				return
			}
		}
		e.assign(target, s.Var.Type, s.Op, value)
	case *ir.Destructure:
		e.destructure(s)
		if s.Declare && len(e.deferDrops) > 0 {
			for _, v := range s.Vars {
				e.registerDrop(v)
			}
		}
	case *ir.IndexAssign:
		if s.Protocol != nil {
			e.protocolAssign(s.Target, s.Protocol, s.Value)
			return
		}
		e.indexedAssign(s.Target, s.Op, s.Value)
	case *ir.FieldAssign:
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
		if indexedPlace(s.Target) || globalBase(s.Target) != nil {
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
			e.assign(e.place(s.Target), s.Target.Type(), s.Op, e.assignmentValue(s.Target.Type(), s.Op, s.Value, c, false))
		}
	case *ir.ExprStmt:
		if call, ok := s.X.(*ir.Call); ok && call.Func.ReturnBorrow != nil && call.Func.ReturnBorrow.Mutable || ir.OptionalMutableLoan(s.X) {
			e.line("%s;", e.expr(s.X, discarded))
		} else if s.Discard || s.X.Type().Kind() == ir.KResult {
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
			e.deferredScope(s, []string{s.Label}, ir.Void, false, func() { e.stmt(s) })
			e.ind--
			e.line("}")
			return
		}
		lbl := ""
		loopLabel := s.Label
		if loopLabel == "" && (e.usesSwitch || e.usesRescue || e.usesChecked || e.usesDefer) {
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
			if ir.LazyCursorElem(s.Iter.Type()) != nil || ir.FuncWaits(s.Next) {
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
				e.line("%sfor %s in %s {", lbl, loopBinding(s.Var), code)
			} else {
				e.line("%sfor (%s, %s) in (%s).enumerate() {", lbl, loopBinding(s.Key), loopBinding(s.Var), code)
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
			iterator := "(" + iter + ")" + projection(t)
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
				e.line("%sfor (%s, %s) in %s.enumerate() {", lbl, loopBinding(s.Key), bind, iterator)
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
			code := e.operand(s.Lo, 1, false) + op + hi
			if s.Key == nil {
				e.line("%sfor %s in %s {", lbl, loopBinding(s.Var), code)
			} else {
				e.line("%sfor (%s, %s) in (%s).enumerate() {", lbl, loopBinding(s.Key), loopBinding(s.Var), code)
			}
		}
		e.loopBody(s)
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

func (e *emitter) loopBody(loop *ir.Loop) {
	e.ind++
	for _, part := range loop.Parts {
		value := e.readPlace(part.Value)
		if part.Var.Borrowed && !part.Var.ViewElement {
			value = "&" + value
		}
		e.line("let %s = %s;", loopBinding(part.Var), value)
	}
	e.ind--
	e.stmts(loop.Body)
}

func loopBinding(v *ir.Var) string {
	if v.Reassigned {
		return "mut " + ident(v.Name)
	}
	return ident(v.Name)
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
		if !s.Declare && v.Param && v.Mode == "&" {
			name = "(*" + name + ")"
		}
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
		if v.Name != "_" && (v.Global != nil || v.Type != types[i] || e.storageNames[v] != "" && e.captureNames[v] == "") {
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
			target := e.place(&ir.VarRef{Var: v})
			if v.Param && v.Mode == "&" {
				target = "(*" + target + ")"
			}
			e.line("%s = %s;", target, value)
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
	condition := ""
	if region := e.manual[s]; region != nil {
		condition = strings.TrimSpace(e.buffered(func() {
			e.line("{")
			e.ind++
			close := e.enterManual(region, &ir.ExprStmt{X: s.Cond})
			test := e.fresh("test")
			e.line("let %s = %s;", test, e.expr(s.Cond, natural))
			close()
			e.line("%s", test)
			e.ind--
			e.line("}")
		}))
	} else {
		condition = e.expr(s.Cond, natural)
	}
	e.line("%sif %s {", prefix, condition)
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
		if !ir.OptionalMutableLoan(x) {
			code = "(" + code + ").as_ref()"
		}
		elem := optional.Elem
		if inner, ok := elem.(*ir.Optional); ok {
			code += ".and_then(|v| v.as_ref())"
			elem = inner.Elem
		}
		if elem == ir.UTF {
			return code + ".map(|v| v.as_utf().text()).unwrap_or_else(|| " + e.stringType + "::from(\"nil\"))"
		}
		if ir.IsText(elem) && elem != ir.String {
			if ir.ProjectedViews(x).Field(0).Leaf() {
				code += ".copied()"
			}
			return code + ".map(|v| " + e.textSourceMethod("text") + "(v)).unwrap_or_else(|| " + e.stringType + "::from(\"nil\"))"
		}
		return code + ".map(|v| v.to_string()).unwrap_or_else(|| " + e.stringType + "::from(\"nil\"))"
	}
	return code
}

func (e *scanState) scanBlock(s *ir.Block) {
	if len(s.Manual) > 0 {
		if e.manual == nil {
			e.manual = map[ir.Stmt]*ir.ManualRegion{}
		}
		maps.Copy(e.manual, s.Manual)
	}
	for _, action := range plainDeferActions(s, []string{s.Label}) {
		e.plainDeferSites[action] = true
	}
	if s.Rescue != nil {
		e.usesRuntime = true
		e.usesRescue = true
		e.usesError = true
		e.scanVariable(s.Rescue.Error)
		e.scanStmt(s.Rescue.Body)
	}
	for _, child := range s.Stmts {
		e.scanStmt(child)
	}
}

func (e *scanState) scanLoop(s *ir.Loop) {
	e.loopVars[s.Var] = true
	if s.Key != nil {
		e.loopVars[s.Key] = true
	}
	e.reserved.names[s.Label] = true
	e.scanVariable(s.Var)
	e.scanVariable(s.Key)
	for _, part := range s.Parts {
		e.loopVars[part.Var] = true
		e.scanStmt(part)
	}
	// Las firmas seguían el orden de ir.Walk (Iter después de Body).
	// El escaneo de tipos mantiene Iter antes de Body.
	prior := e.clones
	e.clones = nil
	e.scanExpr(s.Iter)
	iter := e.clones
	e.clones = prior
	e.scanExpr(s.Cond)
	e.scanExpr(s.Lo)
	e.scanExpr(s.Hi)
	e.scanStmt(s.Body)
	e.clones = append(e.clones, iter...)
}
