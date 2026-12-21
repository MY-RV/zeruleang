package rust

import (
	"fmt"
	"github.com/my-rv/zeruleang/internal/ir"
	"strings"
)

func (e *emitter) arrayNew(x *ir.ArrayNew, c ctx) string {
	var code string
	if x.Cap != nil {
		code = "::std::vec::Vec::<" + e.rustType(x.T.Elem, false) + ">::with_capacity(" + e.expr(x.Cap, natural) + ")"
	} else {
		// Evaluate configuration fields before constructing independently cloned values.
		n, v := e.temp(), e.temp()
		code = "{ let " + n + " = " + e.expr(x.Len, natural) + "; let " + v + " = " + e.expr(x.Fill, owned) + "; vec![" + v + "; " + n + "] }"
	}
	return e.valueAdapt(code, x.Type(), c)
}
func (e *emitter) arrayCall(x *ir.ArrayCall, c ctx) string {
	if x.Name == "cap" {
		if code, ok := e.enumTablePlace(x.X); ok {
			// Constant array literals have no spare capacity in the static table.
			return "(" + code + ").len()"
		}
		if a := sharedBase(x.X); a != nil {
			if _, held := e.sharedHeld(a); !held {
				return e.sharedRead(x, a, c)
			}
			return "(" + e.readPlace(x.X) + ").capacity()"
		}
		return "(" + e.expr(x.X, natural) + ").capacity()"
	}
	indices, receiver := e.collectionReceiverPlace(x.X, x.Name)

	var b strings.Builder
	b.WriteString("{ " + indices)
	var args []stagedArrayArg
	var fixed string
	switch x.Name {
	case "push", "pushStart":
		args = e.stageArrayArgs(&b, x.X, x.Args)
	case "pushAt":
		fixed = e.stageArrayFixedArg(&b, x.Args[0])
		args = e.stageArrayArgs(&b, x.X, x.Args[1:])
	case "popAt", "reserve":
		fixed = e.stageArrayFixedArg(&b, x.Args[0])
	}
	recv := e.temp()
	b.WriteString("let " + recv + " = &mut (" + receiver + "); ")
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
		b.WriteString(e.sortArray(recv, x.Order))
	}
	b.WriteString(" }")
	return e.valueAdapt(b.String(), x.Type(), c)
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
		if literal, ok := arg.(*ir.ArrayLit); ok && len(literal.Elems) == 1 {
			name := e.temp()
			b.WriteString("let " + name + " = " + e.expr(literal.Elems[0], owned) + "; ")
			staged = append(staged, stagedArrayArg{code: name})
			continue
		}
		clone, ok := arg.(*ir.Clone)
		if !ok {
			panic("array variadic argument is neither scalar nor spread")
		}
		name := e.temp()
		if sameArrayPlace(receiver, clone.X) {
			// A self-spread needs a snapshot before the mutable borrow begins.
			b.WriteString("let " + name + " = " + e.expr(arg, owned) + "; ")
			staged = append(staged, stagedArrayArg{code: name, spread: true, owned: true})
			continue
		}
		if literal, ok := clone.X.(*ir.ArrayLit); ok {
			values := make([]string, 0, len(literal.Elems))
			for _, elem := range literal.Elems {
				values = append(values, e.expr(elem, owned))
			}
			b.WriteString("let " + name + " = [" + strings.Join(values, ", ") + "]; ")
			staged = append(staged, stagedArrayArg{code: name, spread: true})
			continue
		}
		b.WriteString("let " + name + " = " + e.expr(clone.X, view) + "; ")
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
				b.WriteString(receiver + ".splice(" + position + ".." + position + ", " + arg.code + ".iter().cloned()); ")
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
	var b strings.Builder
	b.WriteString("{ ")
	cursor, item := e.temp(), e.temp()
	array := x.X.Type().Kind() == ir.KArray
	text := ir.IsText(x.X.Type())
	waiting := ir.LazyCursorElem(x.X.Type()) != nil
	code := e.expr(x.X, owned)
	if text {
		source := e.temp()
		b.WriteString("let " + source + " = " + e.textView(x.X) + "; ")
		code = source
		if x.X.Type() == ir.String {
			code += ".as_bytes().iter().copied()"
		} else {
			code = e.textUnits(code)
		}
	} else if array {
		source := e.temp()
		b.WriteString("let " + source + " = " + e.expr(x.X, view) + "; ")
		code = source + ".iter().cloned()"
	}
	if it, ok := x.X.Type().(*ir.Iterator); ok && it.Iterable {
		code = "crate::" + e.iteratorRuntime + "IterableTrait::zr_iterator(&(" + code + "))"
	}
	if tp, ok := x.X.Type().(*ir.TypeParam); ok && tp.Has("Iterable") {
		code = "crate::" + e.iteratorRuntime + "IterableTrait::zr_iterator(&(" + code + "))"
	}
	b.WriteString("let mut " + cursor + " = " + code + "; ")
	arg := e.temp()
	switch x.Name {
	case "sort":
	case "get":
		b.WriteString("let " + arg + " = " + e.expr(x.Arg, natural) + "; ")
	case "contains":
		b.WriteString("let " + arg + " = " + e.copyExpr(x.Arg) + "; ")
	default:
		ft := x.Arg.Type().(*ir.Function)
		mode := ""
		if ft.Mode == "&" {
			mode = "&"
		}
		b.WriteString("let " + arg + " = " + e.argument(x.Arg, &ir.Var{Type: ft, Mode: mode}) + "; ")
	}
	result := e.temp()
	index := e.temp()
	switch x.Name {
	case "get":
		b.WriteString("let mut " + result + " = None; let mut " + index + ": usize = 0; ")
	case "contains":
		b.WriteString("let mut " + result + " = false; ")
	default:
		b.WriteString("let mut " + result + " = ::std::vec::Vec::new(); ")
	}
	if waiting {
		b.WriteString("while let Some(" + item + ") = " + cursor + ".next().await { ")
	} else {
		b.WriteString("while let Some(" + item + ") = ::std::iter::Iterator::next(&mut " + cursor + ") { ")
	}
	v := &ir.Var{Name: item, Type: x.Elem}
	_, v.Generic = x.Elem.(*ir.TypeParam)
	ref := &ir.VarRef{Var: v}
	switch x.Name {
	case "get":
		b.WriteString("if " + index + " == " + arg + " { " + result + " = Some(" + item + "); break; } " + index + " += 1; ")
	case "contains":
		target := &ir.Var{Name: arg, Type: x.Elem}
		_, target.Generic = x.Elem.(*ir.TypeParam)
		comparison := e.expr(&ir.Binary{Op: "==", X: ref, Y: &ir.VarRef{Var: target}, T: ir.Bool, Protocol: x.Equality}, natural)
		b.WriteString("if " + comparison + " { " + result + " = true; break; } ")
	case "map", "filter":
		ft := x.Arg.Type().(*ir.Function)
		invoke := "(" + arg + ")(" + e.argument(ref, ft.Params[0]) + ")"
		if ir.AwaitableValue(x.Arg) {
			invoke = e.awaitableInvoke(arg, []string{e.argument(ref, ft.Params[0])}, ft.Mode, false, false)
		}
		if x.Name == "map" {
			b.WriteString(result + ".push(" + invoke + "); ")
		} else {
			b.WriteString("if " + invoke + " { " + result + ".push(" + item + "); } ")
		}
	case "sort":
		b.WriteString(result + ".push(" + item + "); ")
	}
	b.WriteString("} ")
	if x.Name == "sort" {
		b.WriteString(e.sortArray(result, x.Order))
	}
	b.WriteString(result + " }")
	return e.valueAdapt(b.String(), x.Type(), c)
}

func (e *emitter) sortArray(array string, order *ir.Func) string {
	if order == nil {
		return array + ".sort(); "
	}
	a, b := e.temp(), e.temp()
	less := func(left, right string) string {
		if ir.IsCopy(order.Params[0].Type) && order.Params[0].Type.Kind() != ir.KStruct && !order.Params[0].Generic {
			right = "*" + right
		}
		if order.Extension {
			return e.extensionPath(order) + "::" + e.funcName(order) + "(" + left + ", " + right + ")"
		}
		return left + "." + e.funcName(order) + "(" + right + ")"
	}
	cmp := "::std::cmp::Ordering::"
	return array + ".sort_by(|" + a + ", " + b + "| if " + less(a, b) + " { " + cmp + "Less } else if " + less(b, a) + " { " + cmp + "Greater } else { " + cmp + "Equal }); "
}
