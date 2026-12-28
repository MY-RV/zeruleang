package rust

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

func (e *emitter) arrayNew(x *ir.ArrayNew, c ctx) string {
	var code string
	if x.Cap != nil {
		code = "::std::vec::Vec::<" + e.rustType(x.T.Elem, false) + ">::with_capacity(" + e.expr(x.Cap, natural) + ")"
	} else {
		// Evaluate configuration fields before constructing independently cloned values.
		n, v := e.temp(), e.temp()
		code = "{ let " + n + " = " + e.expr(x.Len, natural) + "; let " + v + " = " + e.expr(x.Fill, owned) + "; "
		if needsPointerClone(x.T.Elem) {
			dst := e.temp()
			code += "let mut " + dst + " = ::std::vec::Vec::with_capacity(" + n + "); " + e.pushFill(dst, n, v, x.T.Elem) + dst
		} else {
			code += "vec![" + v + "; " + n + "]"
		}
		code += " }"
	}
	return e.valueAdapt(code, x.Type(), c)
}
func (e *emitter) arrayCall(x *ir.ArrayCall, c ctx) string {
	switch x.Name {
	case "toArray":
		if needsPointerClone(x.T) {
			return arrayAdapt(e.clonePlace(e.expr(x.X, view), x.T), c)
		}
		return arrayAdapt("("+e.expr(x.X, view)+").to_vec()", c)
	case "as":
		return e.fixedArrayCast(x, c)
	case "join":
		parts, sep := e.temp(), e.temp()
		separator := e.arraySlice(x.Args[0])
		if x.T == ir.String {
			separator = "&(" + e.textView(x.Args[0]) + ")[..]"
		}
		result := parts + ".join(" + sep + ")"
		if needsPointerClone(x.T) {
			out, part, i := e.temp(), e.temp(), e.temp()
			result = "let mut " + out + " = ::std::vec::Vec::new(); for (" + i + ", " + part + ") in " + parts + ".iter().enumerate() { if " + i + " > 0 { " +
				out + ".extend(" + e.clonePlace(sep, x.T) + "); } " + out + ".extend(" + e.clonePlace(part, x.T) + "); } " + out
		}
		elem := e.rustType(x.X.Type().(*ir.Array).Elem, false)
		code := "{ let " + parts + ": &[" + elem + "] = " + e.arraySlice(x.X) + "; let " + sep + " = " + separator + "; " + result + " }"
		return e.valueAdapt(code, x.T, c)
	}
	if x.Name == "cap" {
		if code, ok := e.enumTablePlace(x.X); ok {
			// Constant array literals have no spare capacity in the static table.
			return "(" + code + ").len()"
		}
		return "(" + e.expr(x.X, natural) + ").capacity()"
	}
	indices, receiver := e.collectionReceiverPlace(x.X, x.Name)

	var b strings.Builder
	b.WriteString("{ " + indices)
	var args []stagedArrayArg
	var fixed string
	var second string
	switch x.Name {
	case "push", "pushStart":
		args = e.stageArrayArgs(&b, x.X, x.Args)
	case "sort":
		if len(x.Args) == 1 {
			fixed = e.temp()
			b.WriteString("let " + fixed + " = " + e.iterableCallback(x.Args[0]) + "; ")
		}
	case "pushAt":
		fixed = e.stageArrayFixedArg(&b, x.Args[0])
		args = e.stageArrayArgs(&b, x.X, x.Args[1:])
	case "popAt", "reserve":
		fixed = e.stageArrayFixedArg(&b, x.Args[0])
	case "swap":
		fixed = e.stageArrayFixedArg(&b, x.Args[0])
		second = e.stageArrayFixedArg(&b, x.Args[1])
	case "fill", "copyFrom":
		fixed = e.temp()
		value := ""
		if x.Name == "copyFrom" {
			// Evaluate and copy the source before exclusively borrowing the destination.
			value = e.copyFromValue(x.X.Type().(*ir.Array), x.Args[0])
		} else {
			value = e.expr(x.Args[0], owned)
		}
		b.WriteString("let " + fixed + " = " + value + "; ")
	}
	recv := e.temp()
	b.WriteString("let " + recv + " = &mut (" + receiver + "); ")
	resize := e.lockResize(x, recv, fixed)
	b.WriteString(resize)
	switch x.Name {
	case "push":
		e.appendArrayArgs(&b, recv, args)
	case "pushStart", "pushAt":
		at := "0usize"
		if x.Name == "pushAt" {
			at = fixed
		}
		b.WriteString("if " + at + " > " + recv + ".len() { panic!(\"index out of bounds\"); } ")
		e.insertArrayArgs(&b, recv, at, args)
	case "pop", "tryPop":
		b.WriteString(e.popValue(recv+".pop()", x.Name, "arreglo vacío"))
	case "popStart", "tryPopStart":
		value := "(if " + recv + ".is_empty() { " + e.none + " } else { " + e.some + "(" + recv + ".remove(0)) })"
		b.WriteString(e.popValue(value, x.Name, "arreglo vacío"))
	case "popAt":
		b.WriteString("if " + fixed + " >= " + recv + ".len() { panic!(\"index out of bounds\"); } " + recv + ".remove(" + fixed + ")")
	case "reserve":
		// Like Vec::reserve, n reserves room for n additional elements.
		b.WriteString(recv + ".reserve(" + fixed + "); ")
	case "clear":
		b.WriteString(recv + ".clear(); ")
	case "sort":
		if len(x.Args) == 1 {
			b.WriteString(e.sortWith(recv, fixed, x.Args[0], x.X.Type().(*ir.Array).Elem))
		} else {
			b.WriteString(e.sortArray(recv, x.Order))
		}
	case "swap":
		b.WriteString(recv + ".swap(" + fixed + ", " + second + "); ")
	case "fill":
		b.WriteString(e.fixedFill(recv, fixed, x.X.Type().(*ir.Array).Elem))
	case "copyFrom":
		b.WriteString("*" + recv + " = " + fixed + "; ")
	}
	if resize != "" {
		b.WriteString(" })")
	}
	b.WriteString(" }")
	return e.valueAdapt(b.String(), x.Type(), c)
}

func (e *emitter) arraySlice(x ir.Expr) string {
	return "&(" + e.expr(x, view) + ")[..]"
}

func (e *emitter) fixedArrayRef(target *ir.Array, source string) string {
	slice := "&[" + e.rustType(target.Elem, false) + "]"
	return "<&" + e.rustType(target, false) + " as ::std::convert::TryFrom<" + slice + ">>::try_from(" + source + ")"
}

func (e *emitter) stageArrayFixedArg(b *strings.Builder, arg ir.Expr) string {
	name := e.temp()
	b.WriteString("let " + name + " = " + e.expr(arg, natural) + "; ")
	return name
}

type stagedArrayArg struct {
	code   string
	spread bool
	owned  bool
}

// stageArrayArgs evaluates every input before taking the mutable receiver,
// preserving zerulean's evaluation order without allocating a Vec per argument.
func (e *emitter) stageArrayArgs(b *strings.Builder, receiver ir.Expr, args []ir.Expr) []stagedArrayArg {
	staged := make([]stagedArrayArg, 0, len(args))
	for _, arg := range args {
		if literal, ok := arg.(*ir.ArrayLit); ok && literal.SingleArg {
			name := e.temp()
			b.WriteString("let " + name + " = " + e.expr(literal.Elems[0], owned) + "; ")
			staged = append(staged, stagedArrayArg{code: name})
			continue
		}
		name := e.temp()
		if !ir.IsCopy(arg.Type().(*ir.Array).Elem) || sameArrayPlace(receiver, arg) {
			value := e.expr(arg, owned)
			if ir.IsCopy(arg.Type().(*ir.Array).Elem) && sameArrayPlace(receiver, arg) {
				value = "(" + e.expr(arg, view) + ").to_vec()"
			}
			b.WriteString("let " + name + " = " + value + "; ")
			staged = append(staged, stagedArrayArg{code: name, spread: true, owned: true})
			continue
		}
		if literal, ok := arg.(*ir.ArrayLit); ok {
			values := make([]string, 0, len(literal.Elems))
			for _, elem := range literal.Elems {
				values = append(values, e.expr(elem, owned))
			}
			b.WriteString("let " + name + " = [" + strings.Join(values, ", ") + "]; ")
			staged = append(staged, stagedArrayArg{code: name, spread: true, owned: true})
			continue
		}
		b.WriteString("let " + name + " = " + e.expr(arg, view) + "; ")
		staged = append(staged, stagedArrayArg{code: name, spread: true})
	}
	return staged
}

func (e *emitter) appendArrayArgs(b *strings.Builder, receiver string, args []stagedArrayArg) {
	for start := 0; start < len(args); {
		arg := args[start]
		if arg.spread {
			if arg.owned {
				b.WriteString(receiver + ".extend(" + arg.code + "); ")
			} else {
				b.WriteString(receiver + ".extend_from_slice(" + arg.code + "); ")
			}
			start++
			continue
		}
		end := start + 1
		for end < len(args) && !args[end].spread {
			end++
		}
		if end == start+1 {
			b.WriteString(receiver + ".push(" + arg.code + "); ")
		} else {
			b.WriteString(receiver + ".extend([" + joinStaged(args[start:end]) + "]); ")
		}
		start = end
	}
}

func (e *emitter) insertArrayArgs(b *strings.Builder, receiver, at string, args []stagedArrayArg) {
	if len(args) == 1 && !args[0].spread {
		b.WriteString(receiver + ".insert(" + at + ", " + args[0].code + "); ")
		return
	}
	position := e.temp()
	b.WriteString("let mut " + position + " = " + at + "; ")
	for start := 0; start < len(args); {
		arg := args[start]
		if arg.spread {
			if arg.owned {
				count := e.temp()
				b.WriteString("let " + count + " = " + arg.code + ".len(); ")
				b.WriteString(receiver + ".splice(" + position + ".." + position + ", " + arg.code + "); ")
				b.WriteString(position + " += " + count + "; ")
			} else {
				b.WriteString(receiver + ".splice(" + position + ".." + position + ", " + arg.code + ".iter().copied()); ")
				b.WriteString(position + " += " + arg.code + ".len(); ")
			}
			start++
			continue
		}
		end := start + 1
		for end < len(args) && !args[end].spread {
			end++
		}
		if end == start+1 {
			b.WriteString(receiver + ".insert(" + position + ", " + arg.code + "); ")
		} else {
			b.WriteString(receiver + ".splice(" + position + ".." + position + ", [" + joinStaged(args[start:end]) + "]); ")
		}
		b.WriteString(position + " += " + fmt.Sprint(end-start) + "; ")
		start = end
	}
}

func joinStaged(args []stagedArrayArg) string {
	parts := make([]string, 0, len(args))
	for _, arg := range args {
		parts = append(parts, arg.code)
	}
	return strings.Join(parts, ", ")
}

func sameArrayPlace(a, b ir.Expr) bool {
	switch a := a.(type) {
	case *ir.VarRef:
		b, ok := b.(*ir.VarRef)
		return ok && a.Var == b.Var
	case *ir.FieldRef:
		b, ok := b.(*ir.FieldRef)
		sameField := ok && a.Field == b.Field
		if _, tuple := a.X.Type().(*ir.Tuple); tuple && ok {
			sameField = a.Field.Name == b.Field.Name
		}
		return sameField && sameArrayPlace(a.X, b.X)
	case *ir.Index:
		b, ok := b.(*ir.Index)
		return ok && sameArrayPlace(a.X, b.X)
	case *ir.Unwrap:
		b, ok := b.(*ir.Unwrap)
		return ok && sameArrayPlace(a.X, b.X)
	}
	return false
}

func (e *emitter) iterableCall(x *ir.IterableCall, c ctx) string {
	if x.Name == "get" && (x.X.Type().Kind() == ir.KArray || ir.CollectionElement(x.X.Type()) != nil) {
		return e.collectionGet(x, c)
	}
	if x.Name == "map" && ir.IsFixedArray(x.T) {
		return e.fixedArrayMap(x, c)
	}
	var b strings.Builder
	b.WriteString("{ ")
	cursor, item := e.temp(), e.temp()
	array := x.X.Type().Kind() == ir.KArray
	collection := ir.CollectionElement(x.X.Type()) != nil
	text := ir.IsText(x.X.Type())
	waiting := ir.LazyCursorElem(x.X.Type()) != nil || ir.FuncWaits(x.Next)
	moveArray := array && x.Name == "filter" && !ir.CollectionCopies(x.Elem)
	var code string
	if text {
		source := e.temp()
		b.WriteString("let " + source + " = " + e.textView(x.X) + "; ")
		code = source
		if x.X.Type() == ir.String {
			code += ".as_bytes().iter().copied()"
		} else {
			code = e.textUnits(code)
		}
	} else if collection {
		source := e.temp()
		var base string
		if ir.IsCollection(x.X.Type()) {
			base = e.argument(x.X, &ir.Var{Type: x.X.Type()})
		} else {
			base = e.expr(x.X, view)
		}
		b.WriteString("let " + source + " = " + base + "; ")
		code = source + projection(x.X.Type())
		if ir.IsCopy(x.Elem) {
			code += ".copied()"
		}
	} else if moveArray {
		code = "::std::iter::IntoIterator::into_iter(" + e.moveArrayValues(x.X) + ")"
	} else if array {
		source := e.temp()
		b.WriteString("let " + source + " = " + e.iterableArrayView(x.X) + "; ")
		code = source + ".iter()"
		if ir.IsCopy(x.Elem) {
			code += ".copied()"
		}
	} else {
		code = e.expr(x.X, owned)
	}
	if it, ok := x.X.Type().(*ir.Iterator); ok && it.Iterable {
		code = "crate::" + e.iteratorRuntime + "IterableTrait::zr_iterator(&(" + code + "))"
	}
	if tp, ok := x.X.Type().(*ir.TypeParam); ok && tp.Has("Iterable") {
		code = "crate::" + e.iteratorRuntime + "IterableTrait::zr_iterator(&(" + code + "))"
	}
	// El match mantiene vivos los argumentos temporales del cursor prestado
	// mientras se recorre, igual que en un for.
	borrowed := false
	switch source := x.X.(type) {
	case *ir.Call:
		borrowed = source.Func.CursorBorrow != nil
	case *ir.Invoke:
		borrowed = source.T.CursorBorrow != nil
	}
	if borrowed {
		b.WriteString("match " + code + " { mut " + cursor + " => { ")
	} else {
		b.WriteString("let mut " + cursor + " = " + code + "; ")
	}
	arg := e.temp()
	switch x.Name {
	case "toSorted":
		if x.Arg != nil {
			b.WriteString("let " + arg + " = " + e.iterableCallback(x.Arg) + "; ")
		}
	case "get":
		b.WriteString("let " + arg + " = " + e.expr(x.Arg, natural) + "; ")
	case "contains", "indexOf":
		value := e.argument(x.Arg, &ir.Var{Type: x.Elem})
		b.WriteString("let " + arg + " = " + value + "; ")
	default:
		b.WriteString("let " + arg + " = " + e.iterableCallback(x.Arg) + "; ")
	}
	result := e.temp()
	index := e.temp()
	switch x.Name {
	case "get":
		b.WriteString("let mut " + result + " = None; let mut " + index + ": usize = 0; ")
	case "contains":
		b.WriteString("let mut " + result + " = false; ")
	case "indexOf":
		b.WriteString("let mut " + result + " = " + e.none + "; let mut " + index + ": usize = 0; ")
	default:
		b.WriteString("let mut " + result + " = ::std::vec::Vec::new(); ")
	}
	if waiting {
		b.WriteString("while let Some(" + item + ") = " + e.cursorStep(cursor, x.Next) + " { ")
	} else {
		b.WriteString("while let Some(" + item + ") = ::std::iter::Iterator::next(&mut " + cursor + ") { ")
	}
	v := &ir.Var{Name: item, Type: x.Elem, Borrowed: (array || collection) && !moveArray && !ir.IsCopy(x.Elem)}
	_, v.Generic = x.Elem.(*ir.TypeParam)
	if source, ok := x.X.(*ir.VarRef); ok && ir.BorrowedVariadic(source.Var) {
		v.ViewElement = true
	}
	ref := &ir.VarRef{Var: v}
	switch x.Name {
	case "get":
		found, mark := "Some("+item+")", ""
		if x.Found != nil {
			mark = e.varName(x.Found) + " = true; "
		}
		if x.Elem.Kind() == ir.KOptional {
			found = item
		}
		b.WriteString("if " + index + " == " + arg + " { " + result + " = " + found + "; " + mark + "break; } " + index + " += 1; ")
	case "contains", "indexOf":
		target := &ir.Var{Name: arg, Type: x.Elem, Param: true}
		_, target.Generic = x.Elem.(*ir.TypeParam)
		comparison := e.expr(&ir.Binary{Op: "==", X: ref, Y: &ir.VarRef{Var: target}, T: ir.Bool, Protocol: x.Equality}, natural)
		if x.Name == "indexOf" {
			b.WriteString("if " + comparison + " { " + result + " = " + e.some + "(" + index + "); break; } " + index + " += 1; ")
		} else {
			b.WriteString("if " + comparison + " { " + result + " = true; break; } ")
		}
	case "map", "filter":
		invoke := e.iterableInvoke(x.Arg, arg, e.inFiber && e.async && e.generatorSink == "", ref)
		if x.Name == "map" {
			b.WriteString(result + ".push(" + invoke + "); ")
		} else {
			value := item
			if v.Borrowed && x.Elem.Kind() == ir.KEnum {
				value = e.enumCaseCopy("*"+item, x.Elem.(*ir.Enum))
			}
			b.WriteString("if " + invoke + " { " + result + ".push(" + value + "); } ")
		}
	case "toSorted":
		value := item
		if v.Borrowed {
			value = "::std::clone::Clone::clone(" + item + ")"
			if needsPointerClone(x.Elem) {
				value = e.clonePlace("(*"+item+")", x.Elem)
			}
		}
		b.WriteString(result + ".push(" + value + "); ")
	}
	b.WriteString("} ")
	if x.Name == "toSorted" {
		if x.Arg != nil {
			b.WriteString(e.sortWith(result, arg, x.Arg, x.Elem))
		} else {
			b.WriteString(e.sortArray(result, x.Order))
		}
	}
	b.WriteString(result + " }")
	if borrowed {
		b.WriteString(" } }")
	}
	return e.valueAdapt(b.String(), x.Type(), c)
}

func (e *emitter) iterableArrayView(x ir.Expr) string {
	code := e.expr(x, view)
	if ref, ok := x.(*ir.VarRef); ok && !e.captureOwned[ref.Var] && (ref.Var.MutableView || ref.Var.Param && ref.Var.Mode == "&") {
		// A temporary binding would move a mutable reference without a reborrow.
		return "&*(" + code + ")"
	}
	return code
}

func (e *emitter) iterableCallback(arg ir.Expr) string {
	ft := arg.Type().(*ir.Function)
	mode := ""
	if ft.Mode == "&" {
		mode = "&"
		// Sin la caja, Rust deduce FnMut del cuerpo; Box lo fijaría antes como Fn.
		if arrow, ok := arg.(*ir.Arrow); ok && !ir.AwaitableValue(arg) {
			if closure, boxed := strings.CutPrefix(e.expr(arrow, owned), "::std::boxed::Box::new("); boxed {
				return "&mut (" + closure
			}
		}
	}
	return e.argument(arg, &ir.Var{Type: ft, Mode: mode})
}

func (e *emitter) iterableInvoke(callback ir.Expr, name string, suspend bool, elems ...ir.Expr) string {
	ft := callback.Type().(*ir.Function)
	args := make([]string, len(elems))
	for i, elem := range elems {
		args[i] = e.argument(elem, ft.Params[i])
	}
	if ir.AwaitableValue(callback) {
		return e.awaitableInvoke(name, args, ft.Mode, false, suspend)
	}
	return "(" + name + ")(" + strings.Join(args, ", ") + ")"
}

func (e *emitter) fixedArrayMap(x *ir.IterableCall, c ctx) string {
	source, arg, index, item := e.temp(), e.temp(), e.temp(), e.temp()
	target := x.T.(*ir.Array)
	v := &ir.Var{Name: item, Type: x.Elem, Borrowed: true}
	_, v.Generic = x.Elem.(*ir.TypeParam)
	receiver, callback := e.iterableArrayView(x.X), e.iterableCallback(x.Arg)
	invoke := e.iterableInvoke(x.Arg, arg, false, &ir.VarRef{Var: v})
	ft := x.Arg.Type().(*ir.Function)
	invoke = e.adaptBorrowedResult(invoke, target.Elem, ft.ReturnBorrow, nil)
	code := "{ let " + source + " = " + receiver + "; " +
		"let " + arg + " = " + callback + "; " +
		"::std::array::from_fn::<_, " + e.rustType(target.Len, false) + ", _>(|" + index +
		"| { let " + item + " = &" + source + "[" + index + "]; " + invoke + " }) }"
	return arrayAdapt(code, c)
}

func (e *emitter) sortArray(array string, order *ir.Func) string {
	if order == nil {
		return array + ".sort(); "
	}
	waits := ir.FuncWaits(order)
	return e.sortBy(array, waits, func(left, right string) string {
		if ir.IsCopy(order.Params[0].Type) && order.Params[0].Type.Kind() != ir.KStruct && !order.Params[0].Generic {
			right = "*" + right
		}
		code := left + "." + e.funcName(order) + "(" + right + ")"
		if order.Extension {
			code = e.extensionPath(order) + "::" + e.funcName(order) + "(" + left + ", " + right + ")"
		}
		if waits {
			code = e.awaitCall(order, code)
		}
		return code
	})
}

// sortWith ordena con la comparación que llegó como argumento.
func (e *emitter) sortWith(array, name string, callback ir.Expr, elem ir.Type) string {
	ref := func(name string) ir.Expr {
		v := &ir.Var{Name: name, Type: elem, Borrowed: true}
		_, v.Generic = elem.(*ir.TypeParam)
		return &ir.VarRef{Var: v}
	}
	suspend := e.inFiber && e.async && e.generatorSink == ""
	return e.sortBy(array, ir.AwaitableValue(callback), func(left, right string) string {
		return e.iterableInvoke(callback, name, suspend, ref(left), ref(right))
	})
}

func (e *emitter) sortBy(array string, waits bool, less func(left, right string) string) string {
	a, b := e.temp(), e.temp()
	if waits {
		// sort_by no acepta un comparador que se suspenda. La inserción
		// estable conserva el orden de los iguales y no copia elementos.
		i, j := e.temp(), e.temp()
		return "for " + i + " in 1.." + array + ".len() { let mut " + j + " = " + i +
			"; while " + j + " > 0 && { let " + a + " = &" + array + "[" + j +
			"]; let " + b + " = &" + array + "[" + j + " - 1]; " + less(a, b) +
			" } { " + array + ".swap(" + j + ", " + j + " - 1); " + j + " -= 1; } } "
	}
	cmp := "::std::cmp::Ordering::"
	return array + ".sort_by(|" + a + ", " + b + "| if " + less(a, b) + " { " + cmp + "Less } else if " + less(b, a) + " { " + cmp + "Greater } else { " + cmp + "Equal }); "
}

func (e *emitter) arrayLit(x *ir.ArrayLit, c ctx) string {
	var elems []string
	for _, el := range x.Elems {
		elems = append(elems, e.expr(el, owned))
	}
	literal := "[" + strings.Join(elems, ", ") + "]"
	if x.T.Len == nil {
		literal = "vec!" + literal
	}
	return arrayAdapt(literal, c)
}

func (e *scanState) scanArrayCall(x *ir.ArrayCall) {
	e.scanType(x.T)
	e.scanExpr(x.X)
	switch x.Name {
	case "pushAt", "pop", "popStart", "popAt", "swap":
		e.usesRuntime = true
	case "copyFrom":
		if !ir.IsFixedArray(x.Args[0].Type()) {
			e.usesRuntime = true
		}
	}
	for _, arg := range x.Args {
		e.scanExpr(arg)
	}
}
