// Emisión de expresiones IR (recorrido principal).
package rust

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/internal/adapter"
	"github.com/my-rv/zeruleang/internal/ir"
)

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
	if containerView(x) {
		return e.containerRead(x, c)
	}
	if len(e.lockLoans) != 0 && (c == natural || c == owned) && ir.IsPrimitive(x.Type()) && ir.IsCopy(x.Type()) && e.inlineLockPlace(x) {
		// Copiar antes de evaluar el siguiente operando o de entrar a la llamada.
		tmp := e.temp()
		return "{ let " + tmp + " = " + e.readPlace(x) + "; " + tmp + " }"
	}
	switch x := x.(type) {
	case *ir.AsmExec:
		return e.asmExec(x, c)
	case *ir.AsmArch:
		return e.asmArch(x)
	case *ir.AsmHas:
		return asmHas(x)
	case *ir.RawMem:
		return e.rawMem(x, c)
	case *ir.PointerCall:
		return e.pointerCall(x, c)
	case *ir.Address:
		return e.valueAdapt(e.address(x), x.Type(), c)
	case *ir.Deref:
		return e.valueAdapt(e.pointerPlace(x, false), x.Type(), c)
	case *ir.Slice:
		if ir.IsText(x.Type()) {
			return e.textSlice(x, c)
		}
		lo, hi := "", ""
		if x.Lo != nil {
			lo = e.sliceBound(x.Lo, x.Incl, false)
		}
		if x.Hi != nil {
			hi = e.sliceBound(x.Hi, x.Incl, true)
		}
		code := "&(" + e.expr(x.X, view) + ")[" + lo + ".." + hi + "]"
		if c == owned {
			return "(" + code + ").to_owned()"
		}
		return code
	case *ir.StringCall:
		return e.textCall(x, c)
	case *ir.HandleNew:
		return e.handleNew(x)
	case *ir.LockKeys:
		return e.keysExpr(x, "", x.Type(), c)
	case *ir.ManualLock:
		return e.manualLock(x)
	case *ir.ActiveField:
		recv := e.readPlace(x.X)
		if x.Name == "release" {
			recv = e.place(x.X)
		}
		return e.valueAdapt("("+recv+").__zr_"+x.Name+"()", x.Type(), c)
	case *ir.Poison:
		method := "__zr_any_poisoned"
		if x.Clear {
			method = "__zr_clear_poison"
		}
		if keys, ok := x.X.(*ir.LockKeys); ok {
			return e.keysExpr(keys, "."+method+"()", x.Type(), c)
		}
		return "(" + e.expr(x.X, natural) + ")." + method + "()"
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
		if x.InContainer || c == view || c == viewStorage && !x.Mixed {
			return e.borrowedValue(x.X)
		}
		return e.expr(x.X, c)
	case *ir.Task:
		return e.taskExpr(x)
	case *ir.CancelCall:
		return e.cancelCall(x, c)
	case *ir.TaskJoin:
		if x.SharedResult != nil {
			return e.sharedTaskJoin(x, c)
		}
		if x.Interruptible() {
			return e.interruptibleTaskJoin(x, c)
		}
		method := "wait"
		mode := owned
		if x.Repeat {
			method, mode = "wait_copy", natural
		} else if x.Borrowed {
			method, mode = "wait_borrowed", view
		}
		code := "(" + e.expr(x.X, mode) + ")." + method + "().await"
		return e.valueAdapt(code, x.Type(), c)
	case *ir.AtomicCall:
		return e.atomicCall(x, c)
	case *ir.TimeCall:
		return e.timeCall(x, c)
	case *ir.TaskSleep:
		return e.taskSleep(x, c)
	case *ir.TaskUntil:
		return e.taskUntil(x, c)
	case *ir.TaskCombine:
		elem := x.X.Type().(*ir.Array).Elem.(*ir.Async).Elem
		extract := "::std::option::Option::take"
		if ir.RepeatableTaskResult(elem) {
			extract = "|value| *value"
		}
		name := x.Name
		if e.usesFibers && x.ThreadBound {
			name = "local_" + name
		}
		return "crate::zr_rt::" + name + "(" + e.expr(x.X, owned) + ", " + extract + ")"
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
		if callbackBorrow(x.T) != nil {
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
	case *ir.CompositeText:
		return adapt(e.compositeText(x.X, x.Format.Waits(), x.Views), c, false)
	case *ir.Stringify:
		if e.formatGenerics && stringableMethod(x.Method) {
			return adapt(e.compositeText(x.X, ir.FuncWaits(x.Method), nil), c, false)
		}
		kind := x.Method.Owner.Kind()
		waits := ir.FuncWaits(x.Method)
		if !waits && (ir.IsError(x.Method.Owner) || stringableMethod(x.Method) || kind != ir.KInterface && kind != ir.KTypeParam) {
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
		pattern := e.unionPattern(x.X.Type().(*ir.Union), x.Index, x.Value, false, ir.ProjectedViews(x.X))
		code := "matches!(&(" + e.expr(x.X, natural) + "), " + pattern + ")"
		if x.Neg {
			return "!" + code
		}
		return code
	case *ir.UnionValue:
		code := e.unionName(x.Union, x.ViewStorage) + "::" + unionCase(x.Index)
		if x.X != nil {
			code += "(" + e.expr(x.X, owned) + ")"
		}
		return code
	case *ir.NumberWiden:
		return e.rustType(x.T, false) + "::from(" + e.expr(x.X, natural) + ")"
	case *ir.ResultOpen:
		return e.openResult(x, c)
	case *ir.ResultValue:
		return e.resultValue(x, c)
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
			return "crate::" + e.runtime + "::raise(" + e.expr(x.X, owned) + ")"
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
			if !ir.IsCopy(x.Enum) {
				return code + ".iter().map(|v| " + e.enumCaseCopy("v", x.Enum) + ").collect::<::std::vec::Vec<_>>()"
			}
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
	case *ir.MemCreate:
		method := "create"
		if x.Try {
			method = "try_create"
		}
		code := e.memoryReceiver(x.Receiver) + "." + method + "(" + e.expr(x.Value, owned) + ")"
		return e.valueAdapt(code, x.Type(), c)
	case *ir.MemAlloc:
		return e.memAlloc(x, c)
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
		if v, ok := x.X.(*ir.VarRef); ok && ir.BorrowedVariadic(v.Var) {
			code := e.varName(v.Var) + "[(" + e.expr(x.At, natural) + ") as usize]"
			if c == owned {
				return e.variadicOwnedElement(code, x.Type())
			}
			return code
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
		if x.Var.OptionalReadView {
			return e.varName(x.Var)
		}
		if x.Var.OptionalMutableView {
			return e.optionalLoanValue(x, c)
		}
		if g := x.Var.Global; g != nil && ir.IsCopy(x.Type()) && ir.IsPrimitive(x.Type()) {
			return e.qualified(g) + ".__zr_copy()"
		}
		if x.Var.ViewElement {
			code := e.varName(x.Var)
			if c == owned {
				if x.Type() == ir.Utf16 || x.Type() == ir.Utf32 {
					return e.textOwned(code, x.Type())
				}
				return e.variadicOwnedElement(code, x.Type())
			}
			return code
		}
		if x.Var.Variadic {
			if c == owned && ir.BorrowedVariadic(x.Var) {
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
		if utfMutableParam(x.Var) && c == owned {
			return e.textOwned(e.utfView(x), x.Type())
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
					code = e.textSourceMethod("text_slice") + "(&" + code + ", 0, " + e.none + ")"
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
		if x.Type().Kind() == ir.KFunction && x.Var.Param && x.Var.Mode == "*" && c == owned && !x.Var.Awaitable && !x.Var.Generic {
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
			if x.Var.Borrowed || x.Var.Param && x.Var.Mode == "&" {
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
		base := e.postfixBase(x.X)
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
		if ir.IsSystemMem(x.Struct) {
			return "::zrrt::System"
		}
		var fields []string
		for _, f := range x.Fields {
			fields = append(fields, ident(f.Field.Name)+": "+e.fieldValue(x.Struct, f.Field, e.storedFunction(f.Value, f.Field)))
		}
		return e.structLiteral(x.Struct, strings.Join(fields, ", "))
	case *ir.Coalesce:
		if x.Borrowed {
			code := "(" + e.expr(x.X, natural) + ").unwrap_or(" + e.expr(x.Y, view) + ")"
			if c == owned {
				return code + ".to_owned()"
			}
			return code
		}
		if _, nilLeft := x.X.(*ir.Nil); nilLeft {
			return e.expr(x.Y, c)
		}
		name := e.fresh()
		present := name
		if ir.OptionalReadLoan(x.X) {
			present = "*" + name
		}
		if x.T.Kind() == ir.KOptional && x.X.Type().(*ir.Optional).Elem != x.T {
			present = e.some + "(" + present + ")"
		}
		buffer := e.usesBuffers && bufferExpr(x)
		code := "match " + e.storageValue(x.X, owned, buffer) + " { " + e.some + "(" + name + ") => " + present + ", " + e.none + " => " + e.storageValue(x.Y, owned, buffer) + " }"
		return e.valueAdapt("("+code+")", x.T, c)
	case *ir.Call:
		if x.Func.IsNumberMethod() {
			return e.numberCall(x)
		}
		if x.Func.Name == "[dispose]" {
			value := e.expr(x.Receiver, owned)
			if !baseFunc(x.Func).ExplicitCleanupOnly {
				if local := e.lockArray(x.Receiver); local != "" {
					return local + ".__zr_drop(" + value + ")"
				}
				return "::std::mem::drop(" + value + ")"
			}
			n := e.fresh("disposing")
			call := n + "." + e.funcName(x.Func) + "()"
			if ir.FuncWaits(x.Func) {
				call = "::std::boxed::Box::pin(" + call + ").await"
			}
			return "{ let " + n + " = " + value + "; " + call + " }"
		}
		if _, ok := x.Func.Bridge.(*adapter.CFunction); ok {
			return e.cCall(x, c)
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
				if iface, ok := x.Func.Params[i].Type.(*ir.Interface); ok && iface != ir.UTF && !ir.IsMemoryInterface(iface) && x.Func.Params[i].Mode != "*" {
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
		if checked := e.checkedListAbs[baseFunc(x.Func)]; e.checked != "" && checked != "" {
			callee = checked
		}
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
				callee = rustCtor(e.interfaceType(iface)) + "::" + callee
				mode := x.Func.Receiver.Mode
				recv := e.argument(x.Receiver, &ir.Var{Type: x.Receiver.Type(), Mode: mode, Generic: true})
				if mode == "*" {
					recv = "::std::boxed::Box::new(" + recv + ")"
				}
				args = append([]string{recv}, args...)
			} else if iface, ok := x.Func.Owner.(*ir.Interface); ok {
				callee = rustCtor(e.interfaceType(iface)) + "::" + callee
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
		if x.Func.Extension {
			callee = e.extensionPath(x.Func) + "::" + e.funcName(x.Func)
			recv := e.argument(x.Receiver, &ir.Var{Type: x.Receiver.Type(), Mode: x.Func.Receiver.Mode, Generic: true})
			if iface, ok := x.Func.Owner.(*ir.Interface); ok && x.Receiver.Type() == iface && !(e.usesGenericUTF && iface == ir.UTF) {
				recv = e.interfaceArgument(x.Receiver, &ir.Var{Type: iface, Mode: x.Func.Receiver.Mode})
			}
			args = append([]string{recv}, args...)
		}
		callee += e.callTypeArgs(x.Func)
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
			code = e.awaitCall(x.Func, code)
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
			if borrow.Mutable && c != owned && !(c == natural && ir.IsCopy(x.Type())) {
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
			return e.identity(x)
		}
		if x.HandleComparison() {
			return e.handleComparison(x)
		}
		if x.Protocol != nil {
			return e.protocolBinary(x, c)
		}
		if ir.IsTime(x.X.Type()) || ir.IsTime(x.Y.Type()) {
			return e.timeBinary(x, c)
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
				if x.X.Type() == ir.String && x.Y.Type() == ir.String {
					return "(&(" + e.textView(x.X) + ")[..] " + x.Op + " &(" + e.textView(x.Y) + ")[..])"
				}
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
		return e.intBinary(x.T, x.Op, e.operand(x.X, p, false), e.operand(x.Y, p, true))
	case *ir.Unary:
		inner := e.expr(x.X, natural)
		if e.checked != "" && x.Op == "-" && ir.IsInt(x.Type()) {
			return e.checkedInt(x.Type(), "neg", inner)
		}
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
		buffer := e.usesBuffers && bufferExpr(x)
		code := fmt.Sprintf("if %s { %s } else { %s }", e.expr(x.C, natural), e.storageValue(x.A, bc, buffer), e.storageValue(x.B, bc, buffer))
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
	case *ir.Clone:
		if call, ok := x.X.(*ir.OptionalCall); ok && call.Borrowed && !call.ReadView {
			return e.optionalCall(call, c)
		}
		if x.CaseOnly {
			return e.valueAdapt(e.enumCaseCopy(e.expr(x.X, natural), x.Type().(*ir.Enum)), x.Type(), c)
		}
		if ref, ok := x.X.(*ir.VarRef); ok && ir.BorrowedVariadic(ref.Var) {
			return arrayAdapt(e.variadicOwned(ref.Var), c)
		}
		if ir.OptionalReadLoan(x.X) {
			if elem := x.Type().(*ir.Optional).Elem; needsPointerClone(elem) {
				item := e.temp()
				return e.valueAdapt("("+e.expr(x.X, natural)+").map(|"+item+"| "+e.clonePlace("*"+item, elem)+")", x.Type(), c)
			}
			if x.Type().(*ir.Optional).Elem == ir.String {
				return e.valueAdapt("("+e.expr(x.X, natural)+").map(|s| s.to_owned())", x.Type(), c)
			}
			return e.valueAdapt("("+e.expr(x.X, natural)+").cloned()", x.Type(), c)
		}
		if ir.OptionalMutableLoan(x.X) {
			return e.valueAdapt(e.optionalLoanValue(x.X, owned), x.Type(), c)
		}
		if containerView(x.X) {
			return e.valueAdapt(e.containerRead(x.X, owned), x.Type(), c)
		}
		if ir.IsHandleType(x.Type()) {
			return e.handleClone(x, c)
		}
		if needsPointerClone(x.Type()) {
			return e.valueAdapt(e.clonePlace(e.expr(x.X, natural), x.Type()), x.Type(), c)
		}
		if _, ok := x.X.(*ir.Deref); ok && !ir.IsCopy(x.Type()) {
			return e.valueAdapt(e.clonePlace(e.readPlace(x.X), x.Type()), x.Type(), c)
		}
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
			// Incluso una expresión temporal puede contener un [clone] observable.
			if ir.ContainsCloned(x.Type(), func(t ir.Type) bool {
				return ir.CloneProtocol(t) != nil || t.Kind() == ir.KTypeParam
			}) {
				return e.valueAdapt("("+e.expr(x.X, natural)+").clone()", x.Type(), c)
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
		if u, ok := x.X.(*ir.Unwrap); c == view && ok && u.X.Type() == x.Type() {
			return e.expr(u.X, view)
		}
		payload := e.expr(x.X, owned)
		code := e.some + "(" + payload + ")"
		if c == view && !ir.IsCopy(x.Type()) {
			return "&" + code
		}
		return code
	case *ir.OptionalTruth:
		if ir.OptionalReadLoan(x.X) {
			return "(" + e.expr(x.X, natural) + ").copied().unwrap_or(false)"
		}
		if ir.OptionalMutableLoan(x.X) {
			return e.optionalLoanRead(x.X) + ".copied().unwrap_or(false)"
		}
		return "(" + e.expr(x.X, natural) + ").unwrap_or(false)"
	case *ir.AlwaysTrue:
		return "{ let _ = " + e.expr(x.X, natural) + "; true }"
	case *ir.ChoiceTruth:
		return e.choiceTruth(x.X.Type(), "&("+e.expr(x.X, natural)+")", ir.ProjectedViews(x.X))
	case *ir.HasValue:
		return "(" + e.expr(x.X, natural) + ").is_some()"
	case *ir.Unwrap:
		if ir.OptionalReadLoan(x.X) {
			value := "(" + e.expr(x.X, natural) + ").unwrap()"
			if ir.IsCopy(x.Type()) {
				return "(*" + value + ")"
			}
			if c == owned {
				return e.ownView(value, x.Type())
			}
			return value
		}
		if ir.OptionalMutableLoan(x.X) {
			return e.optionalLoanUnwrap(x, c)
		}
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
			elems = append(elems, e.expr(elem, owned))
		}
		code := "(" + strings.Join(elems, ", ") + ")"
		if c == view && !ir.IsCopy(x.Type()) {
			return "&" + code
		}
		return code
	}
	panic(fmt.Sprintf("expr %T", x))
}
