package check

import (
	"maps"
	"slices"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

type affinityError struct {
	name, wait, reason string
}

type liveValues map[*ir.Var]bool

// Recorre hacia atrás: una definición mata el valor anterior y un uso lo
// mantiene vivo. Los operandos ya evaluados también viven mientras se
// calculan los que faltan, aunque no tengan nombre en el programa.
func (s *threadBoundSources) affinityWitness(body *ir.Block) *affinityError {
	a := &affinityScan{sources: s, active: map[*ir.Func]bool{}}
	a.scan(body, liveValues{}, nil, nil)
	return a.found
}

type affinityScan struct {
	sources *threadBoundSources
	active  map[*ir.Func]bool
	found   *affinityError
	waits   int
}

func (a *affinityScan) check(x ir.Expr, wait string, frame *threadBoundCall) {
	if x == nil || a.found != nil {
		return
	}
	reason := ""
	if bound := a.sources.value(x, nil, nil, frame); bound != nil {
		reason = bound.String()
	} else if bound := a.loan(x, frame, nil); bound != nil {
		reason = "préstamo de un valor ligado al hilo: " + bound.String()
	} else if a.sources.unknownAffinity(x, frame) {
		reason = "no se puede descartar que contenga un valor #[sglthrd]"
	} else {
		return
	}
	name := "el temporal de tipo " + x.Type().String()
	if transfer, ok := x.(*ir.Transfer); ok {
		x = transfer.X
	}
	if v := root(x); v != nil {
		name = v.Name
	}
	a.found = &affinityError{name, wait, reason}
}

// El tipo de una vista (p. ej. text) no identifica al dueño que mantiene
// vivo. También hay préstamos temporales sin una variable intermedia.
func (a *affinityScan) loan(x ir.Expr, frame *threadBoundCall, seen []*ir.Var) *threadBound {
	source := func(owner ir.Expr) *threadBound {
		if found := a.sources.value(owner, nil, nil, frame); found != nil {
			return found
		}
		return a.loan(owner, frame, seen)
	}
	var borrow *ir.BorrowResult
	var receiver ir.Expr
	var args []ir.Expr
	switch x := x.(type) {
	case *ir.Transfer:
		if !x.Clone {
			return a.loan(x.X, frame, seen)
		}
	case *ir.VarRef:
		if slices.Contains(seen, x.Var) {
			return nil
		}
		seen = append(seen, x.Var)
		for _, v := range x.Var.ViewOwners {
			if found := source(&ir.VarRef{Var: v}); found != nil {
				return found
			}
		}
	case *ir.ViewValue:
		return source(x.X)
	case *ir.FieldRef:
		if !x.Take && !ir.IsCopy(x.Type()) {
			return source(x.X)
		}
	case *ir.Slice:
		return source(x.X)
	case *ir.StringCall:
		if x.View {
			return source(x.X)
		}
	case *ir.Call:
		borrow, receiver, args = x.Func.ReturnBorrow, x.Receiver, x.Args
	case *ir.Invoke:
		borrow, receiver, args = x.T.ReturnBorrow, x.Fun, x.Args
	}
	if borrow != nil && !borrow.Static {
		for _, i := range borrow.Sources {
			owner := receiver
			if i >= 0 && i < len(args) {
				owner = args[i]
			}
			if found := source(owner); found != nil {
				return found
			}
		}
	}
	return nil
}

// La firma de una función o interfaz no revela su contenido. Solo se
// acepta si se conoce la procedencia concreta. En los genéricos primero
// se aplica la sustitución de la llamada, incluida la cadena de reenvíos.
func (s *threadBoundSources) unknownAffinity(x ir.Expr, frame *threadBoundCall) bool {
	t := x.Type()
	for f := frame; f != nil; f = f.argumentContext {
		if site, ok := f.site.(*ir.Call); ok && site.Func.Origin != nil {
			t = ir.Substitute(t, specializationArguments(site.Func))
		}
	}
	abstract := false
	if threadBoundType(t, func(*ir.TypeParam, []string) { abstract = true }) != nil || abstract {
		return true
	}
	switch t.(type) {
	case *ir.Function, *ir.Interface:
		// Los fallos del runtime (p. ej. raise de un texto) no tienen
		// InterfaceValue. Los raise del usuario ya se siguieron en value.
		if ir.IsError(t) && s.rescues[root(x)] != nil {
			return false
		}
		known := false
		s.trace(x, nil, nil, frame, func(ir.Expr, *threadBoundCall) *threadBound {
			known = true
			return nil
		})
		return !known
	}
	return false
}

func (a *affinityScan) suspend(site any, wait string, live liveValues, held []ir.Expr, frame *threadBoundCall) {
	a.waits++
	for _, x := range held {
		a.check(x, wait, frame)
	}
	for _, v := range slices.SortedFunc(maps.Keys(live), func(a, b *ir.Var) int { return strings.Compare(a.Name, b.Name) }) {
		if a.found != nil {
			return
		}
		// Las asignaciones que importan son las anteriores a la espera,
		// no las anteriores a la siguiente lectura.
		ref := &ir.VarRef{Var: v}
		a.sources.sites[ref] = a.sources.sites[site]
		a.check(ref, wait, frame)
		delete(a.sources.sites, ref)
	}
}

func (a *affinityScan) scan(node any, live liveValues, held []ir.Expr, frame *threadBoundCall) {
	if node == nil || a.found != nil {
		return
	}
	scan := func(x any) { a.scan(x, live, held, frame) }
	branch := func(x, y any) {
		other := maps.Clone(live)
		scan(x)
		a.scan(y, other, held, frame)
		maps.Copy(live, other)
	}
	switch x := node.(type) {
	case *ir.Block:
		if x == nil {
			return
		}
		if x.Rescue != nil {
			scan(x.Rescue.Body)
			delete(live, x.Rescue.Error)
		}
		for _, site := range a.sources.cleanups[x] {
			if site.exitVar != nil {
				live[site.exitVar] = true
			}
		}
		// Los defer se ejecutan al salir, en orden inverso al registro.
		for _, body := range a.sources.deferred[x] {
			scan(body)
		}
		for _, st := range slices.Backward(x.Stmts) {
			scan(st)
		}
		return
	case *ir.Lock:
		scan(x.Body)
		delete(live, x.Token)
		delete(live, x.Key)
		for _, target := range ir.Destinations(x.Targets) {
			delete(live, target.Value)
		}
		if u := x.Options.Until; u != nil {
			scan(u.Condition)
		}
		for _, opt := range []ir.Expr{x.Options.Token, x.Options.PoisonedError, x.Options.Immediate} {
			if opt != nil {
				scan(opt)
			}
		}
		inputs := held
		for _, target := range x.Targets {
			inputs = append(inputs, target.Expr())
		}
		if x.Suspend {
			a.suspend(x, "lock", live, inputs, frame)
		}
		if u := x.Options.Until; u != nil {
			first, last := u.Timeout, u.Cancel
			if u.CancelFirst {
				first, last = last, first
			}
			a.scan(last, live, inputs, frame)
			a.scan(first, live, inputs, frame)
		}
		for i, target := range slices.Backward(x.Targets) {
			a.scan(target.Expr(), live, inputs[:len(held)+i], frame)
		}
		return
	case *ir.Defer:
		return
	case *ir.Sequence:
		for _, st := range slices.Backward(x.Stmts) {
			scan(st)
		}
		return
	case *ir.If:
		branch(x.Then, x.Else)
		scan(x.Cond)
		return
	case *ir.Cond:
		branch(x.A, x.B)
		scan(x.C)
		return
	case *ir.Switch:
		if x.Rescue != nil {
			scan(x.Rescue.Body)
			delete(live, x.Rescue.Error)
		}
		after := maps.Clone(live)
		scan(x.Fallback)
		for _, b := range x.Branches {
			arm := maps.Clone(after)
			a.scan(b.Body, arm, append(held, x.Subject), frame)
			delete(arm, b.Binding)
			for _, key := range b.Keys {
				a.scan(key, arm, held, frame)
			}
			maps.Copy(live, arm)
		}
		scan(x.Subject)
		return
	case *ir.Loop:
		// Incluye lecturas de la siguiente vuelta y conserva el cursor.
		if x.Iter != nil && (ir.LazyCursorElem(x.Iter.Type()) != nil || ir.FuncWaits(x.Next)) {
			a.suspend(x, "la espera del iterador", live, append(held, x.Iter), frame)
		}
		for {
			before := len(live)
			inside := maps.Clone(live)
			a.scan(x.Body, inside, append(held, x.Iter), frame)
			delete(inside, x.Var)
			delete(inside, x.Key)
			a.scan(x.Cond, inside, held, frame)
			maps.Copy(live, inside)
			if len(live) == before || a.found != nil {
				break
			}
		}
		scan(x.Iter)
		scan(x.Hi)
		scan(x.Lo)
		return
	case *ir.VarRef:
		if x.Var.Global == nil {
			live[x.Var] = true
		}
		return
	case *ir.Let:
		delete(live, x.Var)
		scan(x.Value)
		return
	case *ir.Destructure:
		for _, v := range x.Vars {
			delete(live, v)
		}
		scan(x.Value)
		return
	case *ir.Assign:
		if x.Op == "=" {
			delete(live, x.Var)
		} else {
			live[x.Var] = true
			if ir.FuncWaits(x.Protocol) {
				a.suspend(x, x.Protocol.Name+"()", live, append(held, x.Value), frame)
			}
		}
		scan(x.Value)
		return
	case *ir.Task:
		for _, v := range x.Captures {
			live[v] = true
		}
		return
	case *ir.Arrow:
		for _, cap := range x.Captures {
			live[cap.Var] = true
		}
		return
	case *ir.Generator:
		for _, v := range x.Captures {
			live[v] = true
		}
		return
	}

	var operands []any
	ir.Walk(node, func(n any) bool {
		if n == node {
			return true
		}
		operands = append(operands, n)
		return false
	})
	wait := ""
	ir.ProtocolCalls(node, func(f *ir.Func) {
		if ir.FuncWaits(f) {
			wait = f.Name + "()"
		}
	})
	switch x := node.(type) {
	case *ir.TaskJoin:
		if x.CancelFirst {
			operands = []any{x.X, x.Cancel, x.Timeout}
		}
		wait = "wait()"
	case *ir.TaskUntil:
		if x.CancelFirst {
			operands = []any{x.Condition, x.Cancel, x.Timeout}
		}
	case *ir.AtomicCall:
		if x.Name == "waitWhileEq" && !x.Blocking {
			wait = "waitWhileEq()"
		}
	case *ir.Call:
		if ir.FuncWaits(x.Func) {
			wait = x.Func.Name + "()"
		}
	case *ir.Invoke:
		if x.Waits {
			wait = "la llamada a la función guardada"
		}
	case *ir.IterableCall:
		if ir.LazyCursorElem(x.X.Type()) != nil {
			wait = "la espera del iterador"
		}
	}

	// Antes de entrar a la llamada todos los argumentos evaluados siguen
	// vivos. Dentro de ella el cuerpo decide la vida de los que recibió por
	// valor. El llamador sigue conservando los que prestó.
	outer := len(held)
	for _, op := range operands {
		if expr, ok := op.(ir.Expr); ok {
			held = append(held, expr)
		}
	}
	during := held
	if call, ok := node.(*ir.Call); ok && methodOrigin(call.Func).Body != nil && !a.active[methodOrigin(call.Func)] {
		during = slices.Clone(held[:outer])
		if call.Receiver != nil && (call.Func.Receiver == nil || call.Func.Receiver.Mode != "*") {
			during = append(during, call.Receiver)
		}
		for i, arg := range call.Args {
			if i >= len(call.Func.Params) || call.Func.Params[i].Mode != "*" {
				during = append(during, arg)
			}
		}
	}
	if wait != "" {
		a.suspend(node, wait, live, during, frame)
		if a.found != nil {
			return
		}
	}
	// Una flecha almacenada en un campo puede tener una firma síncrona
	// aunque su cuerpo espere. El efecto del IR por sí solo no basta.
	before := a.waits
	if call := a.called(node, frame); wait == "" && call != "" && a.waits != before && a.found == nil {
		a.suspend(node, call, live, during, frame)
	}
	for _, op := range slices.Backward(operands) {
		if _, ok := op.(ir.Expr); ok {
			held = held[:len(held)-1]
		}
		a.scan(op, live, held, frame)
	}
}

// Las tareas y flechas son fronteras al crearse; solo la invocación
// hereda el riesgo de migrar del async que la ejecuta.
func (a *affinityScan) called(node any, frame *threadBoundCall) string {
	// Primero termina de resolver los orígenes para que el control de
	// recursión de trace no oculte los argumentos al entrar en el cuerpo.
	type target struct {
		fn   *ir.Func
		call *threadBoundCall
	}
	var targets []target
	add := func(fn *ir.Func, call *threadBoundCall) *threadBound {
		targets = append(targets, target{fn, call})
		return nil
	}
	name := ""
	switch x := node.(type) {
	case *ir.Call:
		name = x.Func.Name + "()"
		a.sources.dispatchTargets(x, frame, add)
	case *ir.Invoke:
		name = "la llamada a la función guardada"
		a.sources.invokeTargets(x, frame, add)
	case *ir.IterableCall:
		if x.Name != "map" && x.Name != "filter" {
			return ""
		}
		name = x.Name + "()"
		a.sources.invokeTargets(&ir.Invoke{Fun: x.Arg}, frame, add)
	case *ir.MemAlloc:
		if x.Map == nil {
			return ""
		}
		name = "mem.alloc()"
		a.sources.invokeTargets(&ir.Invoke{Fun: x.Map}, frame, add)
	case *ir.Stringify:
		if x.Method == nil {
			return ""
		}
		name = x.Method.Name + "()"
		if ir.FuncWaits(x.Method) {
			return a.called(&ir.Call{Func: x.Method, Receiver: x.X}, frame)
		}
		add(methodOrigin(x.Method), frame)
	default:
		return ""
	}
	if len(targets) == 0 && !threadBoundCallOnStack(node, frame) {
		a.waits++ // destino indirecto desconocido: puede esperar
	}
	for _, target := range targets {
		fn := target.fn
		if fn.Body != nil && !a.active[fn] {
			a.active[fn] = true
			a.scan(fn.Body, liveValues{}, nil, target.call)
			delete(a.active, fn)
		}
	}
	return name
}
