// Argumentos de llamada, copias y adaptación de resultados.
package rust

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/adapter"
	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// postfixBase mantiene juntas las expresiones que reciben un campo o método.
func (e *emitter) postfixBase(x ir.Expr) string {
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
	if x.Type() == ir.Never {
		return e.expr(x, natural)
	}
	x = e.captureExpr(x)
	if utfMutableParam(p) {
		return e.utfMutable(x)
	}
	if p.Generic && p.Type == ir.UTF && p.Mode == "&" {
		if ref, ok := x.(*ir.VarRef); ok && utfMutableParam(ref.Var) {
			return "&mut crate::" + e.textModule + "::UtfWriteback::new(&mut *" + e.varName(ref.Var) + ").value"
		}
	}
	if ir.OptionalMutableLoan(x) {
		if p.Mode == "*" {
			return e.optionalLoanValue(x, owned)
		}
		return "&(" + e.optionalLoanValue(x, owned) + ")"
	}
	if unwrap, ok := x.(*ir.Unwrap); ok && p.Type == x.Type() && p.Mode == "&" && ir.OptionalMutableLoan(unwrap.X) {
		return e.place(unwrap)
	}
	if p.Mode != "*" && p.Type == x.Type() && (ir.BorrowedInput(p) || p.AddressParam) {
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
		code := e.declarationName(u.Union) + "::" + unionCase(u.Index) + "(" + e.expr(u.X, owned) + ")"
		if ir.IsCopy(p.Type) {
			return code
		}
		return "&(" + code + ")"
	}
	if temp, ok := x.(*ir.MutableTemp); ok {
		return "&mut (" + e.expr(temp.X, owned) + ")"
	}
	if (p.Generic || p.AddressParam) && p.Mode != "*" {
		if p.Mode == "&" && globalBase(x) != nil {
			return "&mut " + e.place(x)
		}
		if call, ok := x.(*ir.Invoke); ok && call.T.LendsCapture {
			return e.expr(call, viewStorage)
		}
		if _, ok := x.(*ir.Deref); ok {
			if p.Mode == "&" {
				return "&mut " + e.place(x)
			}
			return "&" + e.readPlace(x)
		}
		if ref, ok := x.(*ir.VarRef); ok && ref.Var.Param && ref.Var.Mode == "&" && ref.Type().Kind() != ir.KInterface {
			return e.varName(ref.Var)
		}
		if call, ok := x.(*ir.Call); ok && call.Func.ReturnBorrow != nil && !ir.IsCopy(x.Type()) &&
			!ir.IsText(x.Type()) && x.Type().Kind() != ir.KArray && x.Type().Kind() != ir.KInterface {
			return e.expr(call, view)
		}
		if ref, ok := x.(*ir.VarRef); ok && ref.Var.IsView && ir.IsText(x.Type()) {
			return "&(" + e.copyExpr(x) + ")"
		}
		if some, ok := x.(*ir.Unwrap); ok && p.Mode == "" && !ir.IsCopy(x.Type()) && !ir.OptionalReadLoan(some.X) && !ir.OptionalMutableLoan(some.X) {
			// Prestar el contenido no saca el valor del opcional.
			return "(" + e.expr(some.X, natural) + ").as_ref().unwrap()"
		}
		prefix := "&"
		if p.Mode == "&" {
			prefix = "&mut "
		}
		if ref, ok := x.(*ir.VarRef); ok && (ref.Var.IsView || ref.Var.Borrowed || ref.Var.Param && ref.Var.Mode != "*") {
			if ref.Var.Borrowed || ref.Var.Generic || ref.Var.AddressParam || ref.Var.Type.Kind() == ir.KStruct || ir.IsFixedArray(ref.Type()) || ir.IsOwned(ref.Type()) && !ir.IsText(ref.Type()) && ref.Type().Kind() != ir.KArray && ref.Type().Kind() != ir.KInterface {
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
		return prefix + "(" + e.expr(x, owned) + ")"
	}
	if p.Type.Kind() == ir.KInterface && p.Type != ir.UTF {
		return e.interfaceArgument(x, p)
	}
	if p.Mode != "&" && ir.IsCopy(p.Type) && p.Type.Kind() != ir.KStruct {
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
	if call, ok := x.(*ir.Invoke); ok && p.Mode == "" && call.T.ReturnBorrow != nil && !call.T.LendsCapture {
		return e.expr(x, view) // ya es una vista: otro & no compila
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
	if ir.OptionalMutableLoan(x) {
		return e.optionalLoanValue(x, owned)
	}
	if needsPointerClone(x.Type()) {
		return e.clonePlace(e.expr(x, natural), x.Type())
	}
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
	case *ir.FieldRef, *ir.Index, *ir.Deref:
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

func (e *emitter) call(x *ir.Call, c ctx) string {
	if x.Func.IsNumberMethod() {
		return e.valueAdapt(e.numberCall(x), x.Type(), c)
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
	if ir.IsCollection(x.Func.Owner) && !x.Func.Extension {
		return e.collectionCall(x, c)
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
	x, args, prepared := e.callArguments(x, checkedDispatch)
	code := e.callTarget(x, args)
	return e.callResult(x, c, code, prepared, checkedDispatch)
}

func (e *emitter) callArguments(x *ir.Call, checkedDispatch bool) (*ir.Call, []string, []string) {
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
	return x, args, prepared
}

func (e *emitter) callTarget(x *ir.Call, args []string) string {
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
			// Un solo camino por modo: escribir el receptor dos veces duplicaría
			// el trabajo en cada eslabón de a.f().g().h().
			var receiver string
			switch x.Func.Receiver.Mode {
			case "&":
				receiver = e.place(x.Receiver)
			case "*":
				receiver = e.expr(x.Receiver, owned)
				if _, ok := x.Receiver.(*ir.VarRef); !ok {
					receiver = "(" + receiver + ")"
				}
			default:
				receiver = e.postfixBase(x.Receiver)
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
	return callee + "(" + strings.Join(args, ", ") + ")"
}

func (e *emitter) callResult(x *ir.Call, c ctx, code string, prepared []string, checkedDispatch bool) string {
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
}

func (e *scanState) scanCall(x *ir.Call) {
	e.recordCall(x.Func)
	e.scanMathMethod(x.Func)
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
		e.scanVariable(input.Binding.Var)
		e.scanExpr(input.Binding.Value)
	}
	e.scanType(x.Func.Owner)
	for _, arg := range x.Func.TypeArgs {
		e.scanType(arg)
		e.scanCloneType(arg)
	}
	e.usesGenericUTF = e.usesGenericUTF || usesErasedUTFInstantiation(x.Func)
	if ir.FuncWaits(x.Func) {
		e.usesTasks, e.usesRuntime, e.usesRaise, e.usesError = true, true, true, true
	}
	if x.Checked {
		e.checkedTarget(x.Func)
	}
	e.scanExpr(x.Receiver)
	for _, arg := range x.Args {
		e.scanExpr(arg)
	}
}
