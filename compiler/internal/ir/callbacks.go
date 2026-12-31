package ir

import "github.com/my-rv/zeruleang/compiler/internal/adapter"

// Function types are interned. Track representation on value flows instead:
// unrelated variables with the same signature need not suspend each other.
type callbackGroup struct {
	values   []any
	arrows   []*Arrow
	rust     bool
	refs     []*FuncRef
	syncOnly bool
	colored  bool
	send     bool
}
type callbackGroups []*callbackGroup

func (groups callbackGroups) propagate() bool {
	changed := false
	for _, group := range groups {
		if group.syncOnly || group.colored {
			continue
		}
		waits := false
		for _, arrow := range group.arrows {
			waits = waits || Waits(arrow.Func.Body)
		}
		for _, ref := range group.refs {
			// Direct references to Rust callbacks are adapted at the call site.
			waits = waits || !ref.RustCallback && FuncWaits(ref.Func)
		}
		if waits {
			group.colored, group.send, changed = true, true, true
			for _, other := range group.arrows {
				group.send = group.send && callbackCanSend(other)
			}
			for _, ref := range group.refs {
				group.send = group.send && callbackInputsCanSend(ref.T)
			}
			for _, value := range group.values {
				switch v := value.(type) {
				case *Field:
					v.Awaitable = true
					v.AwaitableSend = group.send
				case *Var:
					v.Awaitable = true
					v.AwaitableSend = group.send
				case *Func:
					v.ReturnsAwaitable = true
					v.ReturnsAwaitableSend = group.send
				case *Arrow:
					v.Awaitable = true
					v.AwaitableSend = group.send
				case *FuncRef:
					if group.rust {
						v.RustCallback = true
					}
					v.Awaitable = true
					v.AwaitableSend = group.send
				case *Invoke:
					v.Waits = true
					v.AwaitableSend = group.send
				}
			}
		}
	}
	return changed
}

func futureCopy(t Type) bool {
	return IsCopy(t) || IsHandleType(t) || t == CancelToken || t.Kind() == KAsync
}

// A normal closure can return a Send-erased future when every capture can be
// copied into that future. Borrowed mutable captures and callback parameters
// need the lending AsyncFn representation instead.
func callbackInputsCanSend(t *Function) bool {
	if t.ReturnBorrow != nil || t.MemoryBorrow != nil || t.CursorBorrow != nil {
		return false
	}
	for _, param := range t.Params {
		if param.Variadic || param.Mode == "&" || param.Mode != "*" && !futureCopy(param.Type) {
			return false
		}
	}
	return true
}

func callbackCanSend(a *Arrow) bool {
	if !callbackInputsCanSend(a.T) {
		return false
	}
	for _, capture := range a.Captures {
		if capture.Mode == "&" || !futureCopy(capture.Value.Type()) {
			return false
		}
	}
	return true
}

func callbackFlows(p *Program) callbackGroups {
	links := map[any][]any{}
	link := func(a, b any) {
		links[a] = append(links[a], b)
		links[b] = append(links[b], a)
	}
	used := map[Expr]bool{}
	native := map[Expr]bool{}
	fixed := map[any]bool{}
	// El método común y sus implementaciones devuelven el mismo tipo de callback.
	for method, implementations := range p.Dispatch {
		if method.ListMethod && method.Ret.Kind() == KFunction {
			for impl := range implementations {
				link(method, impl)
				if impl.Ret.Kind() != KFunction {
					fixed[impl] = true
				}
			}
		}
	}
	var values []Expr
	var invokes []*Invoke
	isFunction := func(x Expr) bool { return x != nil && x.Type() != nil && x.Type().Kind() == KFunction }
	bind := func(slot any, x Expr) {
		if isFunction(x) {
			used[x] = true
			link(slot, x)
		}
	}
	// One field declaration has a single representation across instances.
	fieldSlot := func(owner Type, field *Field) *Field {
		if st, ok := owner.(*Struct); ok && st.Base != nil {
			pattern := st.Base.FieldByName(field.Name)
			if pattern != nil {
				link(field, pattern)
				param := &Var{Type: field.Type, CallbackPattern: field.CallbackPattern}
				if pattern.Type.Kind() != KFunction || param.NeedsCallbackAdapter() {
					fixed[pattern] = true
				}
			}
		}
		return field
	}
	var scan func(*Block, *Func)
	scan = func(body *Block, fn *Func) {
		Walk(body, func(node any) bool {
			if x, ok := node.(Expr); ok && isFunction(x) {
				values = append(values, x)
				switch x := x.(type) {
				case *VarRef:
					link(x, x.Var)
				case *FieldRef:
					link(x, fieldSlot(x.X.Type(), x.Field))
				case *Clone:
					// The Clone adapter uses the synchronous callable ABI. A
					// suspending body drives its future through the usual bridge.
					fixed[x] = true
					bind(x, x.X)
				case *Cond:
					bind(x, x.A)
					bind(x, x.B)
				case *Call:
					f := FuncOrigin(x.Func)
					link(x, f)
					if f.Ret.Kind() != KFunction {
						fixed[f] = true
					}
				case *Arrow, *FuncRef:
				default:
					fixed[x] = true // Storage with an existing synchronous ABI.
				}
			}
			switch n := node.(type) {
			case *Let:
				bind(n.Var, n.Value)
			case *Assign:
				bind(n.Var, n.Value)
			case *StructLit:
				for _, fv := range n.Fields {
					if isFunction(fv.Value) {
						bind(fieldSlot(n.Struct, fv.Field), fv.Value)
					}
				}
			case *FieldAssign:
				if isFunction(n.Value) {
					used[n.Target] = true
					bind(fieldSlot(n.Target.X.Type(), n.Target.Field), n.Value)
				}
			case *Arrow:
				scan(n.Func.Body, nil)
				return false
			case *Task:
				scan(n.Body, nil)
				return false
			case *Return:
				if fn != nil && fn.Ret.Kind() == KFunction && n.Label == "" {
					bind(fn, n.Value)
				}
			case *Call:
				f := FuncOrigin(n.Func)
				for i, arg := range n.Args {
					if i >= len(f.Params) || !isFunction(arg) {
						continue
					}
					if _, ok := f.Bridge.(*adapter.Call); ok {
						used[arg], native[arg] = true, true
						continue
					}
					param := f.Params[i]
					if param.Type.Kind() != KFunction {
						continue
					}
					bind(param, arg)
					if i < len(n.Func.Params) {
						actual := n.Func.Params[i]
						link(param, actual)
						// A specialized callback adapter changes the Rust argument types.
						if actual.NeedsCallbackAdapter() {
							fixed[param] = true
						}
					}
					if f.Body == nil {
						fixed[param] = true
					}
				}
			case *FuncRef:
				f := FuncOrigin(n.Func)
				for _, v := range f.Params {
					fixed[v] = true
				}
				fixed[f] = true
			case *MemAlloc:
				if n.Map != nil {
					used[n.Map] = true
				}
			case *ArrayCall:
				if n.Name == "sort" && len(n.Args) == 1 {
					used[n.Args[0]] = true
				}
			case *IterableCall:
				// The builtin drives this callback through the blocking bridge.
				if isFunction(n.Arg) {
					used[n.Arg] = true
				}
			case *Invoke:
				used[n.Fun] = true
				invokes = append(invokes, n)
			}
			return true
		})
	}
	for _, f := range p.Funcs {
		scan(f.Body, f)
	}
	for _, value := range values {
		if !used[value] {
			fixed[value] = true
		}
	}

	seen := map[any]*callbackGroup{}
	var groups callbackGroups
	for _, value := range values {
		if seen[value] != nil {
			continue
		}
		group := &callbackGroup{}
		groups = append(groups, group)
		work := []any{value}
		for len(work) > 0 {
			i := len(work) - 1
			v := work[i]
			work = work[:i]
			if seen[v] != nil {
				continue
			}
			seen[v] = group
			group.values = append(group.values, v)
			group.syncOnly = group.syncOnly || fixed[v]
			if expr, ok := v.(Expr); ok && native[expr] {
				group.rust = true
			}
			if ref, ok := v.(*FuncRef); ok {
				group.refs = append(group.refs, ref)
			}
			if a, ok := v.(*Arrow); ok {
				group.syncOnly = group.syncOnly || a.T.LendsCapture
				group.arrows = append(group.arrows, a)
			}
			work = append(work, links[v]...)
		}
	}
	// An invocation can itself return a function. Keep the representation of
	// that result independent of whether the invocation suspends.
	for _, call := range invokes {
		if group := seen[call.Fun]; group != nil {
			group.values = append(group.values, call)
		}
	}
	return groups
}

// AwaitableValue reports the ABI at a builtin callback boundary.
func AwaitableValue(x Expr) bool {
	switch x := x.(type) {
	case *Arrow:
		return x.Awaitable
	case *FuncRef:
		return x.Awaitable
	case *VarRef:
		return x.Var.Awaitable
	case *FieldRef:
		return x.Field.Awaitable
	case *Cond:
		return AwaitableValue(x.A) || AwaitableValue(x.B)
	case *Call:
		return FuncOrigin(x.Func).ReturnsAwaitable
	}
	return false
}

// NeedsCallbackAdapter reports whether specializing a generic callback changes
// a borrowed type parameter into a concrete by-value Rust argument.
func (v *Var) NeedsCallbackAdapter() bool {
	if v.CallbackPattern == nil {
		return false
	}
	actual := v.Type.(*Function)
	if actual.LendsCapture {
		return false
	}
	if (actual.ReturnBorrow == nil) != (v.CallbackPattern.ReturnBorrow == nil) || CallbackViewProjection(v.CallbackPattern, actual.Ret) {
		return true
	}
	for i, p := range v.CallbackPattern.Params {
		if p.Type.Kind() == KTypeParam && actual.Params[i].Type.Kind() != KTypeParam && p.Mode != "*" {
			return true
		}
	}
	return false
}

// A bare type parameter is represented by &T. Some concrete callback views
// instead refer to the payload of T (a slice, string or trait object).
func CallbackViewProjection(pattern *Function, result Type) bool {
	if pattern == nil || pattern.ReturnBorrow == nil || pattern.Ret.Kind() != KTypeParam || IsText(pattern.Ret) {
		return false
	}
	return IsText(result) || result.Kind() == KArray || result.Kind() == KInterface
}

// IsWholeCallbackView is true when every borrowed exit returns the input itself.
// Owned exits can always pass through the adapter unchanged.
func IsWholeCallbackView(x Expr, source int) bool {
	var fn *Func
	switch x := x.(type) {
	case *Arrow:
		fn = x.Func
	case *FuncRef:
		fn = x.Func
		if fn.ReturnBorrow == nil {
			return true // the function adapter only delivers owned values
		}
		if b := fn.ReturnBorrow; b.Static || len(b.Sources) != 1 || b.Sources[0] != source {
			return false
		}
	default:
		return false
	}
	if fn.Body == nil || source >= len(fn.Params) {
		return false
	}
	whole := true
	Walk(fn.Body, func(n any) bool {
		switch n := n.(type) {
		case *Arrow, *Task, *Generator:
			return false
		case *ViewValue:
			ref, ok := n.X.(*VarRef)
			whole = whole && ok && ref.Var == fn.Params[source] && !n.Mixed
		case *ViewBlock:
			whole = false
		}
		return whole
	})
	return whole
}
