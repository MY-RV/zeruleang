package check

import (
	"fmt"
	"slices"
	"sort"
	"strconv"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

type taskTypeParameter struct {
	fn    *ir.Func
	param *ir.TypeParam
}

type threadBound struct {
	typ    *ir.Struct
	path   []string
	hidden bool
}

func (r *threadBound) String() string {
	if len(r.path) == 0 {
		return fmt.Sprintf("el tipo %s está marcado #[sglthrd]", r.typ)
	}
	return fmt.Sprintf("%s llega al tipo %s marcado #[sglthrd]", strings.Join(r.path, " → "), r.typ)
}

// Only stored pieces count here. A callback signature names inputs and outputs,
// but only its saved captures live in the callback value itself.
func threadBoundType(typ ir.Type, parameter func(*ir.TypeParam, []string)) *threadBound {
	seen := map[ir.Type]bool{}
	var visit func(ir.Type, []string) *threadBound
	visit = func(typ ir.Type, path []string) *threadBound {
		if typ == nil || seen[typ] {
			return nil
		}
		seen[typ] = true
		step := func(t ir.Type, part string) *threadBound {
			return visit(t, append(path, part))
		}
		// @T (tanda 5) cruza como dirección aunque T sea #[sglthrd].
		// Seguir la dirección en la otra tarea requiere unsafe.
		switch t := typ.(type) {
		case *ir.TypeParam:
			if parameter != nil {
				parameter(t, path)
			}
		case *ir.Struct:
			if ir.IsCollection(t) {
				return step(ir.CollectionElement(t), "elemento de "+t.Name)
			}
			if ir.IsHandleType(t) && len(t.Args) == 1 {
				return step(ir.ProjectedType(t.Args[0]), "contenido de "+t.Name)
			}
			if t.Attrs.SingleThread {
				return &threadBound{typ: t, path: path}
			}
			for _, field := range t.Fields {
				if found := step(field.Type, "campo "+field.Name); found != nil {
					return found
				}
			}
		case *ir.Uninit:
			return step(t.Elem, "reserva de mem.uninit")
		case *ir.Owner:
			return step(t.Elem, "valor de mem.create")
		case *ir.Array:
			return step(t.Elem, "elemento del array")
		case *ir.Optional:
			return step(t.Elem, "valor opcional")
		case *ir.Async:
			return step(t.Elem, "resultado de Async")
		case *ir.Result:
			return step(t.Elem, "valor de Result")
		case *ir.Iterator:
			return step(t.Elem, "elemento del iterador")
		case *ir.Yield:
			return step(t.Elem, "elemento de Yield")
		case *ir.Tuple:
			for i, elem := range t.Elems {
				if found := step(elem, tupleTaskPart(i)); found != nil {
					return found
				}
			}
		case *ir.Group:
			for i, elem := range t.Types {
				if found := step(elem, "campo "+t.Names[i]); found != nil {
					return found
				}
			}
		case *ir.Union:
			for _, member := range t.Members {
				if found := step(member.Type, "caso "+member.Type.String()); found != nil {
					return found
				}
			}
		}
		return nil
	}
	return visit(typ, nil)
}

func tupleTaskPart(i int) string { return fmt.Sprintf("posición %d de la tupla", i+1) }

func (c *checker) taskParameter(fn *ir.Func, path string) func(*ir.TypeParam, []string) {
	return func(param *ir.TypeParam, parts []string) {
		if fn == nil || c.taskTypeParams == nil {
			return
		}
		key := taskTypeParameter{fn, param}
		if _, exists := c.taskTypeParams[key]; !exists {
			route := path
			if len(parts) > 0 {
				route += " → " + strings.Join(parts, " → ")
			}
			c.taskTypeParams[key] = route
		}
	}
}

// Signatures erase the implementation of an interface and the environment of
// a callback. Follow sources of those values through storage and return slots.
type threadBoundSources struct {
	deferred     map[*ir.Block][]*ir.Block
	cleanups     map[*ir.Block][]cleanupSite
	cleanupTypes map[ir.Type][]ir.Type
	rescues      map[*ir.Var]any
	bindings     map[*ir.Var][]threadBoundBinding
	boxWrites    map[*ir.HandleNew][]*ir.Var
	active       map[threadBoundVisit]bool
	sites        map[any]threadBoundSite
	ends         map[*ir.Func]threadBoundSite
	methods      map[ir.Type]map[string]*ir.Func
}

type threadBoundVisit struct {
	node any
	call *threadBoundCall
}

type threadBoundBinding struct {
	value        ir.Expr
	source, dest []string
	site         threadBoundSite
	mutation     *threadBoundMutation
	context      *threadBoundCall
	erased       bool
}

type threadBoundMutation struct {
	call  *ir.Call
	param *ir.Var
}

type threadBoundSite struct {
	fn          *ir.Func
	order       int
	conditional bool
	loop        *ir.Loop
}

func (s threadBoundSite) precedes(other threadBoundSite) bool {
	return s.fn == nil || s.fn != other.fn || s.order < other.order || s.loop != nil && s.loop == other.loop
}

type threadBoundCall struct {
	args            map[*ir.Var]ir.Expr
	parent          *threadBoundCall
	argumentContext *threadBoundCall
	receiver        *ir.Var
	receiverContext *threadBoundCall
	site            any
}

type threadBoundOrigin func(ir.Expr, *threadBoundCall) *threadBound

const taskYieldElement = "elemento producido por Yield"

func taskPathPrefix(path, prefix []string) bool {
	return len(path) >= len(prefix) && slices.Equal(path[:len(prefix)], prefix)
}

func taskArrayPop(name string) bool {
	switch name {
	case "pop", "popStart", "popAt", "tryPop", "tryPopStart":
		return true
	}
	return false
}

// A pop kills the old element only when the active straight-line assignment
// created a singleton and no intervening write can have changed its length.
func (s *threadBoundSources) oneArrayElement(v *ir.Var, site threadBoundSite, path []string) bool {
	for _, b := range slices.Backward(s.bindings[v]) {
		if !b.site.precedes(site) || !taskPathPrefix(b.dest, path) && !taskPathPrefix(path, b.dest) {
			continue
		}
		array, ok := b.value.(*ir.ArrayLit)
		return ok && len(array.Elems) == 1 && !b.site.conditional && b.site.fn == site.fn &&
			slices.Equal(b.dest, path) && len(b.source) == 0
	}
	return false
}

func threadBoundStorage(x ir.Expr) (*ir.Var, []string) {
	switch x := x.(type) {
	case *ir.VarRef:
		return x.Var, nil
	case *ir.FieldRef:
		v, path := threadBoundStorage(x.X)
		return v, append(path, "campo "+x.Field.Name)
	case *ir.Index:
		v, path := threadBoundStorage(x.X)
		return v, append(path, "elemento del array")
	case *ir.ViewValue:
		return threadBoundStorage(x.X)
	}
	return nil, nil
}

func newThreadBoundSources(prog *ir.Program, methods map[ir.Type]map[string]*ir.Func) *threadBoundSources {
	s := &threadBoundSources{
		deferred: map[*ir.Block][]*ir.Block{},
		rescues:  map[*ir.Var]any{},
		bindings: map[*ir.Var][]threadBoundBinding{},
		active:   map[threadBoundVisit]bool{},
		sites:    map[any]threadBoundSite{},
		ends:     map[*ir.Func]threadBoundSite{},
		methods:  methods,
	}
	order := 0
	type pendingDefer struct {
		body        *ir.Block
		conditional bool
		loop        *ir.Loop
	}
	defers := map[string][]pendingDefer{}
	var indirect []ir.Expr
	var writeLocks []*ir.LockTarget
	var scan func(any, *ir.Func, bool, *ir.Loop)
	scan = func(body any, f *ir.Func, conditional bool, loop *ir.Loop) {
		ir.Walk(body, func(node any) bool {
			order++
			site := threadBoundSite{fn: f, order: order, conditional: conditional, loop: loop}
			s.sites[node] = site
			bind := func(v *ir.Var, x ir.Expr, source, dest []string) {
				if v != nil && x != nil {
					s.bindings[v] = append(s.bindings[v], threadBoundBinding{value: x, source: source, dest: dest, site: site})
				}
			}
			switch x := node.(type) {
			case *ir.Block:
				if x.Rescue != nil {
					s.rescues[x.Rescue.Error] = x
				}
				prior, had := defers[x.Label]
				defers[x.Label] = nil
				for _, stmt := range x.Stmts {
					scan(stmt, f, conditional, loop)
				}
				for _, d := range defers[x.Label] {
					s.deferred[x] = append(s.deferred[x], d.body)
				}
				for _, d := range slices.Backward(defers[x.Label]) {
					scan(d.body, f, d.conditional, d.loop)
				}
				if had {
					defers[x.Label] = prior
				} else {
					delete(defers, x.Label)
				}
				scan(x.Rescue, f, true, loop)
				return false
			case *ir.Defer:
				if _, visible := defers[x.Target]; visible {
					defers[x.Target] = append(defers[x.Target], pendingDefer{x.Body, conditional, loop})
				} else {
					scan(x.Body, f, true, loop)
				}
				return false
			case *ir.Let:
				bind(x.Var, x.Value, nil, nil)
			case *ir.Lock:
				for _, target := range ir.Destinations(x.Targets) {
					if target.Port == nil {
						continue
					}
					bind(target.Value, target.Port, []string{"campo v"}, nil)
					if target.Write {
						writeLocks = append(writeLocks, target)
					}
				}
			case *ir.Assign:
				if x.Op == "=" {
					bind(x.Var, x.Value, nil, nil)
				}
			case *ir.FieldAssign:
				v, path := threadBoundStorage(x.Target)
				bind(v, x.Value, nil, path)
			case *ir.IndexAssign:
				v, path := threadBoundStorage(x.Target)
				bind(v, x.Value, nil, path)
			case *ir.Push:
				v, path := threadBoundStorage(x.X)
				bind(v, x.Value, nil, append(path, "elemento del array"))
			case *ir.ArrayCall:
				if (x.Name == "pushStart" || x.Name == "pushAt") && len(x.Args) > 0 {
					v, path := threadBoundStorage(x.X)
					start := 0
					if x.Name == "pushAt" {
						start = 1
					}
					for _, values := range x.Args[start:] {
						bind(v, values, []string{"elemento del array"}, append(path, "elemento del array"))
					}
				}
				if x.Name == "clear" || taskArrayPop(x.Name) {
					scan(x.X, f, conditional, loop)
					for _, arg := range x.Args {
						scan(arg, f, conditional, loop)
					}
					if v, path := threadBoundStorage(x.X); v != nil && (x.Name == "clear" || s.oneArrayElement(v, site, path)) {
						// Extraction reads the previous contents, then empties the slot.
						order++
						site.order = order
						s.bindings[v] = append(s.bindings[v], threadBoundBinding{site: site, dest: path})
					}
					return false
				}
			case *ir.OptionalCall:
				bind(x.Bind, x.X, []string{"valor opcional"}, nil)
				scan(x.X, f, conditional, loop)
				scan(x.Body, f, true, loop)
				return false
			case *ir.Destructure:
				for i, v := range x.Vars {
					part := tupleTaskPart(i)
					if group, ok := x.Value.Type().(*ir.Group); ok && i < len(group.Names) {
						part = "campo " + group.Names[i]
					}
					bind(v, x.Value, []string{part}, nil)
				}
			case *ir.If:
				scan(x.Cond, f, conditional, loop)
				scan(x.Then, f, true, loop)
				scan(x.Else, f, true, loop)
				return false
			case *ir.Switch:
				if x.Rescue != nil {
					s.rescues[x.Rescue.Error] = x
				}
				scan(x.Subject, f, conditional, loop)
				for _, branch := range x.Branches {
					scan(branch.Body, f, true, loop)
				}
				scan(x.Fallback, f, true, loop)
				scan(x.Rescue, f, true, loop)
				return false
			case *ir.Loop:
				if x.Kind == ir.LoopArray {
					bind(x.Var, x.Iter, []string{"elemento del array"}, nil)
				} else if x.Kind == ir.LoopIterator {
					if ir.LazyCursorElem(x.Iter.Type()) != nil {
						bind(x.Var, x.Iter, []string{taskYieldElement}, nil)
					} else if x.Next != nil {
						bind(x.Var, &ir.Call{Receiver: x.Iter, Func: x.Next}, []string{tupleTaskPart(0)}, nil)
					}
				}
				scan(x.Cond, f, true, x)
				scan(x.Lo, f, conditional, loop)
				scan(x.Hi, f, conditional, loop)
				scan(x.Iter, f, conditional, loop)
				for _, part := range x.Parts {
					scan(part, f, true, x)
				}
				scan(x.Body, f, true, x)
				return false
			case *ir.Arrow:
				scan(x.Func.Body, f, true, loop)
				for _, capture := range x.Captures {
					s.sites[capture.Value] = site
				}
				return false
			case *ir.Task:
				for _, capture := range x.CaptureValues {
					ir.Walk(capture, func(node any) bool {
						s.sites[node] = site
						return true
					})
				}
				scan(x.Body, f, true, loop)
				return false
			case *ir.Call:
				fn := methodOrigin(x.Func)
				if _, erased := fn.Owner.(*ir.Interface); erased && fn.Body == nil {
					indirect = append(indirect, x)
				}
				callSite := site
				// Parameters can be supplied from any point that calls this
				// function. A particular result query supplies its own arguments.
				site = threadBoundSite{}
				bind(fn.Receiver, x.Receiver, nil, nil)
				for i, arg := range x.Args {
					if i < len(fn.Params) {
						bind(fn.Params[i], arg, nil, nil)
					}
				}
				if fn.Body == nil {
					break
				}
				type target struct {
					v, param *ir.Var
					path     []string
				}
				var targets []target
				mutable := func(param *ir.Var, arg ir.Expr) {
					if param != nil && param.Mode == "&" {
						if v, path := threadBoundStorage(arg); v != nil {
							targets = append(targets, target{v: v, param: param, path: path})
						}
					}
				}
				mutable(fn.Receiver, x.Receiver)
				for i, arg := range x.Args {
					if i < len(fn.Params) {
						mutable(fn.Params[i], arg)
					}
				}
				if len(targets) == 0 {
					break
				}
				for _, prep := range x.Prepare {
					scan(prep.Binding, f, conditional, loop)
				}
				scan(x.Receiver, f, conditional, loop)
				for _, arg := range x.Args {
					scan(arg, f, conditional, loop)
				}
				order++
				callSite.order = order
				for _, t := range targets {
					s.bindings[t.v] = append(s.bindings[t.v], threadBoundBinding{
						dest: t.path, site: callSite, mutation: &threadBoundMutation{call: x, param: t.param},
					})
				}
				return false
			case *ir.Invoke:
				indirect = append(indirect, x)
			}
			return true
		})
	}
	for _, m := range prog.Modules {
		for _, g := range m.Globals {
			s.bindings[g.Var] = []threadBoundBinding{{value: g.Value}}
		}
	}
	for _, f := range prog.Funcs {
		scan(f.Body, f, false, nil)
		s.ends[f] = threadBoundSite{fn: f, order: order + 1}
	}
	s.bindIndirectCalls(indirect)
	s.bindBoxWrites(writeLocks)
	return s
}

// These inputs reach task bodies in the selected callable even when its
// concrete signature was erased at the invocation site.
func (s *threadBoundSources) bindIndirectCalls(calls []ir.Expr) {
	type input struct {
		call  ir.Expr
		param *ir.Var
		value ir.Expr
	}
	seen := map[input]bool{}
	for changed := true; changed; {
		changed = false
		for _, expr := range calls {
			bind := func(_ *ir.Func, frame *threadBoundCall) *threadBound {
				for param, value := range frame.args {
					key := input{expr, param, value}
					if param == nil || value == nil || seen[key] {
						continue
					}
					seen[key], changed = true, true
					receiver := param == frame.receiver
					context := frame.argumentContext
					if receiver {
						context = frame.receiverContext
					}
					s.bindings[param] = append(s.bindings[param], threadBoundBinding{value: value, context: context, erased: receiver})
				}
				return nil
			}
			switch x := expr.(type) {
			case *ir.Call:
				s.callTargets(x, nil, bind)
			case *ir.Invoke:
				s.invokeTargets(x, nil, bind)
			}
		}
	}
}

func (s *threadBoundSources) result(body *ir.Block, label string, find func(ir.Expr) *threadBound) *threadBound {
	var found *threadBound
	ir.Walk(body, func(node any) bool {
		switch x := node.(type) {
		case *ir.Task, *ir.Arrow, *ir.Generator:
			return false
		case *ir.Return:
			if x.Label == label && found == nil {
				found = find(x.Value)
			}
		}
		return found == nil
	})
	return found
}

func threadBoundFrame(fn *ir.Func, recv ir.Expr, args []ir.Expr, caller *threadBoundCall) *threadBoundCall {
	frame := &threadBoundCall{args: map[*ir.Var]ir.Expr{fn.Receiver: recv}, parent: caller, argumentContext: caller}
	for i, arg := range args {
		if i < len(fn.Params) {
			frame.args[fn.Params[i]] = arg
		}
	}
	return frame
}

func threadBoundCallOnStack(site any, call *threadBoundCall) bool {
	for ; call != nil; call = call.argumentContext {
		if call.site == site {
			return true
		}
	}
	return false
}

// A boxed receiver keeps its concrete implementation. Follow that receiver's
// sources so unrelated implementations do not affect the result of this call.
func (s *threadBoundSources) callTargets(x *ir.Call, call *threadBoundCall, find func(*ir.Func, *threadBoundCall) *threadBound) *threadBound {
	if threadBoundCallOnStack(x, call) {
		return nil
	}
	fn := ir.FuncOrigin(x.Func)
	if _, erased := fn.Owner.(*ir.Iterator); erased && fn.Body == nil && x.Receiver != nil {
		return s.trace(x.Receiver, nil, nil, call, func(expr ir.Expr, origin *threadBoundCall) *threadBound {
			boxed, ok := expr.(*ir.IteratorValue)
			if !ok {
				return nil
			}
			owner := boxed.X.Type()
			if st, ok := owner.(*ir.Struct); ok && st.Base != nil {
				owner = st.Base
			}
			target := s.methods[owner][fn.Name]
			if target == nil {
				return nil
			}
			target = methodOrigin(target)
			frame := threadBoundFrame(target, boxed.X, x.Args, call)
			frame.site, frame.receiver, frame.receiverContext = x, target.Receiver, origin
			return find(target, frame)
		})
	}
	iface, erased := fn.Owner.(*ir.Interface)
	if !erased || fn.Body != nil || x.Receiver == nil {
		frame := threadBoundFrame(fn, x.Receiver, x.Args, call)
		frame.site = x
		return find(fn, frame)
	}
	index := slices.Index(iface.Methods, fn)
	if index < 0 {
		return nil
	}
	return s.trace(x.Receiver, nil, nil, call, func(expr ir.Expr, origin *threadBoundCall) *threadBound {
		boxed, ok := expr.(*ir.InterfaceValue)
		if !ok {
			return nil
		}
		t := boxed.X.Type()
		methods := boxed.Interface.MethodSets[t]
		if st, ok := t.(*ir.Struct); ok && len(methods) == 0 && st.Base != nil {
			methods = boxed.Interface.MethodSets[st.Base]
			// Caja<i32> puede cumplir Fuente<i32> mediante el único
			// impl de Caja<T> para Fuente<T>.
			if len(methods) == 0 && iface.Base == nil {
				for _, instance := range iface.Instances {
					if methods = instance.MethodSets[st.Base]; len(methods) != 0 {
						break
					}
				}
			}
		}
		if index >= len(methods) || methods[index] == nil {
			return nil
		}
		target := methodOrigin(methods[index])
		frame := threadBoundFrame(target, boxed.X, x.Args, call)
		frame.site, frame.receiver, frame.receiverContext = x, target.Receiver, origin
		return find(target, frame)
	})
}

func (s *threadBoundSources) invokeTargets(x *ir.Invoke, call *threadBoundCall, find func(*ir.Func, *threadBoundCall) *threadBound) *threadBound {
	if threadBoundCallOnStack(x, call) {
		return nil
	}
	return s.trace(x.Fun, nil, nil, call, func(expr ir.Expr, origin *threadBoundCall) *threadBound {
		var fn *ir.Func
		switch expr := expr.(type) {
		case *ir.Arrow:
			fn = expr.Func
		case *ir.FuncRef:
			fn = methodOrigin(expr.Func)
		default:
			return nil
		}
		frame := threadBoundFrame(fn, nil, x.Args, call)
		// The arrow's captures belong to its creation site while the supplied
		// arguments use the bindings at the invocation.
		frame.site, frame.parent = x, origin
		return find(fn, frame)
	})
}

func (s *threadBoundSources) variable(v *ir.Var, site threadBoundSite, at, path []string, call *threadBoundCall, writesOnly bool, selectOrigin threadBoundOrigin) *threadBound {
	visit := threadBoundVisit{node: v, call: call}
	if s.active[visit] {
		return nil
	}
	s.active[visit] = true
	defer delete(s.active, visit)
	if protected := s.rescues[v]; protected != nil {
		return s.rescued(protected, call, s.errorOrigin(at, path, selectOrigin))
	}
	var argument ir.Expr
	var caller *threadBoundCall
	if !writesOnly {
		for frame := call; frame != nil; frame = frame.parent {
			if value := frame.args[v]; value != nil {
				argument, caller = value, frame.argumentContext
				if v == frame.receiver {
					caller = frame.receiverContext
				}
				break
			}
		}
	}
	bindings := s.bindings[v]
	for i := len(bindings) - 1; i >= 0; i-- {
		binding := bindings[i]
		if !binding.site.precedes(site) || binding.site.fn == nil && (writesOnly || argument != nil) {
			continue
		}
		var found *threadBound
		covers := taskPathPrefix(at, binding.dest)
		switch {
		case covers:
			found = s.bindingValue(binding, at[len(binding.dest):], path, call, selectOrigin)
		case taskPathPrefix(binding.dest, at):
			found = s.bindingValue(binding, nil, slices.Concat(path, binding.dest[len(at):]), call, selectOrigin)
		}
		if found != nil {
			return found
		}
		if covers && binding.site.fn != nil && binding.site.fn == site.fn && binding.replaces(at) {
			return nil
		}
	}
	return s.trace(argument, at, path, caller, selectOrigin)
}

func (b threadBoundBinding) replaces(at []string) bool {
	if b.site.conditional || slices.Contains(b.dest, "elemento del array") {
		return false
	}
	if b.mutation == nil {
		return true
	}
	m := b.mutation
	body := methodOrigin(m.call.Func).Body
	if body == nil || body.Rescue != nil {
		return false
	}
	// A straight-line write on the way to a normal return replaces the old
	// field. Keep both sources when an earlier exit can bypass that write.
	for _, stmt := range body.Stmts {
		if threadBoundReplacement(stmt, m.param, at[len(b.dest):], body.Label) {
			return true
		}
		exits := false
		ir.Walk(stmt, func(node any) bool {
			switch node.(type) {
			case *ir.Arrow, *ir.Task, *ir.Generator:
				return false
			case *ir.Return:
				exits = true
			}
			return !exits
		})
		if exits {
			return false
		}
	}
	return false
}

func threadBoundReplacement(stmt ir.Stmt, param *ir.Var, at []string, target string) bool {
	switch write := stmt.(type) {
	case *ir.FieldAssign:
		v, dest := threadBoundStorage(write.Target)
		return write.Op == "=" && v == param && !slices.Contains(dest, "elemento del array") && taskPathPrefix(at, dest)
	case *ir.Defer:
		if write.Target == target {
			for _, child := range write.Body.Stmts {
				if threadBoundReplacement(child, param, at, write.Body.Label) {
					return true
				}
			}
		}
	}
	return false
}

func (s *threadBoundSources) bindingValue(binding threadBoundBinding, at, path []string, call *threadBoundCall, selectOrigin threadBoundOrigin) *threadBound {
	if mutation := binding.mutation; mutation != nil {
		x := mutation.call
		if threadBoundCallOnStack(x, call) {
			return nil
		}
		fn := methodOrigin(x.Func)
		frame := threadBoundFrame(fn, x.Receiver, x.Args, call)
		frame.site = x
		return s.variable(mutation.param, s.ends[fn], at, path, frame, true, selectOrigin)
	}
	if binding.site.fn == nil {
		call = binding.context
	}
	found := s.trace(binding.value, slices.Concat(binding.source, at), path, call, selectOrigin)
	if found != nil && binding.erased {
		found.hidden = true
	}
	return found
}

func (s *threadBoundSources) value(expr ir.Expr, at, path []string, call *threadBoundCall) *threadBound {
	return s.trace(expr, at, path, call, nil)
}

func (s *threadBoundSources) trace(expr ir.Expr, at, path []string, call *threadBoundCall, selectOrigin threadBoundOrigin) *threadBound {
	visit := threadBoundVisit{node: expr, call: call}
	if expr == nil || s.active[visit] {
		return nil
	}
	if selectOrigin == nil && len(at) == 0 {
		if found := threadBoundType(expr.Type(), nil); found != nil {
			found.path = slices.Concat(path, found.path)
			return found
		}
		if st, ok := expr.Type().(*ir.Struct); ok {
			return s.structFields(expr, st, nil, path, call, map[*ir.Struct]bool{})
		}
	}
	s.active[visit] = true
	defer delete(s.active, visit)
	find := func(x ir.Expr) *threadBound { return s.trace(x, at, path, call, selectOrigin) }
	project := func(x ir.Expr, part string) *threadBound {
		return s.trace(x, append([]string{part}, at...), path, call, selectOrigin)
	}
	piece := func(part string, x ir.Expr) *threadBound {
		if len(at) == 0 && selectOrigin == nil {
			return s.trace(x, nil, append(path, part), call, nil)
		}
		if len(at) > 0 && at[0] == part {
			return s.trace(x, at[1:], path, call, selectOrigin)
		}
		return nil
	}
	hidden := func(part string, x ir.Expr) *threadBound {
		found := piece(part, x)
		if found != nil {
			found.hidden = true
		}
		return found
	}
	returned := func(fn *ir.Func, frame *threadBoundCall) *threadBound {
		return s.result(fn.Body, "", func(value ir.Expr) *threadBound {
			return s.trace(value, at, path, frame, selectOrigin)
		})
	}
	switch x := expr.(type) {
	case *ir.VarRef:
		return s.variable(x.Var, s.sites[x], at, path, call, false, selectOrigin)
	case *ir.Clone:
		return find(x.X)
	case *ir.MutableTemp:
		return find(x.X)
	case *ir.ViewValue:
		return find(x.X)
	case *ir.ViewBlock:
		return find(x.X)
	case *ir.Cond:
		if found := find(x.A); found != nil {
			return found
		}
		return find(x.B)
	case *ir.Some:
		return piece("valor opcional", x.X)
	case *ir.ResultValue:
		if x.Failed {
			return hidden(taskResultError, x.X)
		}
		return piece("valor de Result", x.X)
	case *ir.Unwrap:
		return project(x.X, "valor opcional")
	case *ir.Coalesce:
		if found := project(x.X, "valor opcional"); found != nil {
			return found
		}
		return find(x.Y)
	case *ir.OptionalField:
		return piece("valor opcional", &ir.FieldRef{X: &ir.Unwrap{X: x.X}, Field: x.Field})
	case *ir.OptionalCall:
		return piece("valor opcional", x.Body)
	case *ir.FieldRef:
		if _, ok := x.X.Type().(*ir.Tuple); ok {
			i, _ := strconv.Atoi(x.Field.Name)
			return project(x.X, tupleTaskPart(i))
		}
		return project(x.X, "campo "+x.Field.Name)
	case *ir.Index:
		return project(x.X, "elemento del array")
	case *ir.Slice:
		return find(x.X)
	case *ir.StructLit:
		for _, field := range x.Fields {
			if found := piece("campo "+field.Field.Name, field.Value); found != nil {
				return found
			}
		}
	case *ir.ArrayLit:
		for _, elem := range x.Elems {
			if found := piece("elemento del array", elem); found != nil {
				return found
			}
		}
	case *ir.MemCreate:
		return piece("valor de mem.create", x.Value)
	case *ir.MemAlloc:
		return piece("elemento del array", x.Fill)
	case *ir.ArrayNew:
		return piece("elemento del array", x.Fill)
	case *ir.ArrayCall:
		if taskArrayPop(x.Name) {
			if _, result := x.Type().(*ir.Result); result {
				if len(at) > 0 && at[0] == "valor de Result" {
					return s.trace(x.X, append([]string{"elemento del array"}, at[1:]...), path, call, selectOrigin)
				}
				if len(at) == 0 && selectOrigin == nil {
					return s.value(x.X, []string{"elemento del array"}, append(path, "valor de Result"), call)
				}
				return nil
			}
			return project(x.X, "elemento del array")
		}
	case *ir.TupleValue:
		for i, elem := range x.Elems {
			if found := piece(tupleTaskPart(i), elem); found != nil {
				return found
			}
		}
	case *ir.GroupValue:
		for i, elem := range x.Elems {
			if found := piece("campo "+x.T.Names[i], elem); found != nil {
				return found
			}
		}
	case *ir.UnionValue:
		return piece("caso "+x.Union.Members[x.Index].Type.String(), x.X)
	case *ir.UnionConvert:
		return find(x.X)
	case *ir.InterfaceValue:
		if selectOrigin != nil && len(at) == 0 {
			return selectOrigin(x, call)
		}
		return hidden("implementación de "+x.Interface.Name, x.X)
	case *ir.HandleNew:
		if x.T.Name == "VRef" {
			return find(x.X)
		}
		// read.v, write.v y el v de IRef tienen un solo origen.
		if len(at) > 0 && (at[0] == "campo read" || at[0] == "campo write") {
			at = at[1:]
		}
		if selectOrigin != nil && len(at) == 0 {
			return selectOrigin(x, call)
		}
		if found := s.boxWrite(x, at, path, selectOrigin); found != nil {
			return found
		}
		return piece("campo v", x.X)
	case *ir.IteratorValue:
		if selectOrigin != nil && len(at) == 0 {
			return selectOrigin(x, call)
		}
		return hidden("origen del iterador", x.X)
	case *ir.Arrow:
		if selectOrigin != nil && len(at) == 0 {
			return selectOrigin(x, call)
		}
		for _, capture := range x.Captures {
			// Una flecha que presta un campo conserva el préstamo del dueño.
			if !x.Own && capture.Path != "" && len(at) == 0 && selectOrigin == nil {
				if found := hidden("captura "+capture.Var.Name, &ir.VarRef{Var: capture.Var}); found != nil {
					return found
				}
			}
			if found := hidden("captura "+capture.Var.Name, capture.Value); found != nil {
				return found
			}
		}
	case *ir.Address, *ir.FuncRef:
		if selectOrigin != nil && len(at) == 0 {
			return selectOrigin(x, call)
		}
	case *ir.Generator:
		if selectOrigin != nil && len(at) == 0 {
			return selectOrigin(x, call)
		}
		if len(at) > 0 && at[0] == taskYieldElement {
			var found *threadBound
			ir.Walk(x.Body, func(node any) bool {
				switch stmt := node.(type) {
				case *ir.Task, *ir.Arrow, *ir.Generator:
					return false
				case *ir.YieldStmt:
					found = s.trace(stmt.Value, at[1:], path, call, selectOrigin)
				}
				return found == nil
			})
			return found
		}
		for _, v := range x.Captures {
			if found := hidden("captura "+v.Name, &ir.VarRef{Var: v}); found != nil {
				return found
			}
		}
	case *ir.BlockExpr:
		return s.result(x.Body, x.Label, find)
	case *ir.Lock:
		if x.Value {
			if found := s.resultError(x.Body, at, path, call, selectOrigin); found != nil {
				return found
			}
			return s.result(x.Body, x.Label, func(value ir.Expr) *threadBound { return piece("valor de Result", value) })
		}
	case *ir.Checked:
		if found := s.resultError(x.Body, at, path, call, selectOrigin); found != nil {
			return found
		}
		return s.result(x.Body, x.Label, func(value ir.Expr) *threadBound { return piece("valor de Result", value) })
	case *ir.TaskCombine:
		// El combinador conserva las tareas de entrada. all y allSettled
		// añaden un array y allSettled además envuelve cada resultado.
		if len(at) == 0 {
			return find(x.X)
		}
		source := at
		if at[0] == "resultado de Async" && (x.Name == "all" || x.Name == "allSettled") {
			if len(at) < 2 {
				return s.trace(x.X, []string{"elemento del array"}, path, call, selectOrigin)
			}
			if at[1] != "elemento del array" {
				return nil
			}
			tail := at[2:]
			if x.Name == "allSettled" {
				if len(tail) == 0 {
					return s.trace(x.X, []string{"elemento del array"}, path, call, selectOrigin)
				}
				if tail[0] == taskResultError {
					return s.trace(x.X, append([]string{"elemento del array"}, tail...), path, call, selectOrigin)
				}
				if tail[0] != "valor de Result" {
					return nil
				}
				tail = tail[1:]
			}
			source = append([]string{"resultado de Async"}, tail...)
		}
		return s.trace(x.X, append([]string{"elemento del array"}, source...), path, call, selectOrigin)
	case *ir.Task:
		if found := s.resultError(x.Body, at, path, call, selectOrigin); found != nil {
			return found
		}
		return s.result(x.Body, x.Label, func(value ir.Expr) *threadBound { return piece("resultado de Async", value) })
	case *ir.TaskUntil:
		if len(at) > 0 && at[0] == taskResultError {
			return s.untilRaise(x, call, s.errorOrigin(at[1:], path, selectOrigin))
		}
	case *ir.TaskJoin:
		if len(at) == 0 && selectOrigin == nil {
			if found := project(x.X, taskResultError); found != nil {
				return found
			}
			return s.trace(x.X, []string{"resultado de Async"}, append(path, "valor de Result"), call, nil)
		}
		if len(at) > 0 && at[0] == taskResultError {
			return find(x.X)
		}
		if len(at) > 0 && at[0] == "valor de Result" {
			tail := at[1:]
			if x.SharedResult != nil {
				// La caja del resultado agrega una proyección, el error queda afuera.
				if len(tail) > 0 && tail[0] == "campo read" {
					tail = tail[1:]
				}
				if len(tail) > 0 && tail[0] == "campo v" {
					tail = tail[1:]
				}
			}
			return s.trace(x.X, append([]string{"resultado de Async"}, tail...), path, call, selectOrigin)
		}
	case *ir.ResultOpen:
		if found := s.openedError(x, at, path, call, selectOrigin); found != nil {
			return found
		}
		if len(at) == 0 && selectOrigin != nil {
			return nil
		}
		for i, slots := range x.Paths {
			part := tupleTaskPart(i)
			var next []string
			if len(at) == 0 {
				next = append(path, part, "valor opcional")
			} else if at[0] != part {
				continue
			} else {
				next = path
			}
			source := []string{"valor de Result"}
			for _, slot := range slots {
				source = append(source, tupleTaskPart(slot))
			}
			if len(at) > 1 && at[1] == "valor opcional" {
				source = append(source, at[2:]...)
			}
			if found := s.trace(x.X, source, next, call, selectOrigin); found != nil {
				return found
			}
		}
	case *ir.Switch:
		for _, branch := range x.Branches {
			if found := s.result(branch.Body, x.Label, find); found != nil {
				return found
			}
		}
		if x.Rescue != nil {
			if found := s.result(x.Rescue.Body, x.Label, find); found != nil {
				return found
			}
		}
		return find(x.Fallback)
	case *ir.Call:
		return s.callTargets(x, call, returned)
	case *ir.Invoke:
		return s.invokeTargets(x, call, returned)
	}
	return nil
}

// Project nested fields before considering a whole-value initializer, so a
// definite write to o.h.f kills just that field of the old o.
func (s *threadBoundSources) structFields(expr ir.Expr, st *ir.Struct, at, path []string, call *threadBoundCall, active map[*ir.Struct]bool) *threadBound {
	if active[st] {
		return nil
	}
	active[st] = true
	defer delete(active, st)
	for _, field := range st.Fields {
		part := "campo " + field.Name
		next, route := append(at, part), append(path, part)
		var found *threadBound
		if inner, ok := field.Type.(*ir.Struct); ok {
			found = s.structFields(expr, inner, next, route, call, active)
		} else {
			found = s.value(expr, next, route, call)
		}
		if found != nil {
			return found
		}
	}
	return nil
}

func threadBoundValueApplies(t ir.Type, found *threadBound) bool {
	if found == nil {
		return false
	}
	abstract := false
	threadBoundType(t, func(*ir.TypeParam, []string) { abstract = true })
	// A thread-bound type in a concrete generic argument is diagnosed at the
	// instantiation. Keep discoveries that depend on the value's hidden data.
	return found.hidden || !abstract
}

func (c *checker) checkThreadBoundValues(s *threadBoundSources, f *ir.Func) {
	ir.Walk(f.Body, func(node any) bool {
		switch task := node.(type) {
		case *ir.TaskCombine:
			task.ThreadBound = s.value(task.X, nil, nil, nil) != nil || s.unknownAffinity(task.X, nil)
		case *ir.Task:
			pos := c.taskPositions[task]
			if task.Fiber {
				return true
			}
			if !task.Thread {
				if found := s.affinityWitness(task.Body); found != nil {
					c.errf(pos, "async no puede conservar %s durante %s porque puede cambiar de hilo: %s; usa fiber", found.name, found.wait, found.reason)
				}
			}
			for _, v := range task.Captures {
				if threadBoundType(v.Type, nil) == nil {
					if found := s.value(task.CaptureValues[v], nil, nil, nil); threadBoundValueApplies(v.Type, found) {
						c.errf(pos, "no se puede trasladar %s: %s; no puede salir de su hilo, usa fiber", v.Name, found)
					}
				}
			}
			if threadBoundType(task.T.Elem, nil) == nil {
				if found := s.result(task.Body, task.Label, func(x ir.Expr) *threadBound { return s.value(x, nil, nil, nil) }); threadBoundValueApplies(task.T.Elem, found) {
					c.errf(pos, "no se puede devolver %s: %s; no puede salir de su hilo, usa fiber", task.T.Elem, found)
				}
			}
			if found := s.raised(task.Body, nil); found != nil {
				c.errf(pos, "no se puede devolver el error: %s; no puede salir de su hilo, usa fiber", found)
			}
		case *ir.TaskUntil:
			if found := s.value(task.Condition, nil, nil, nil); found != nil {
				c.errf(c.taskPositions[task], "no se puede trasladar la condición de Async:until: %s; no puede salir de su hilo", found)
			}
			if found := s.untilRaise(task, nil, s.errorOrigin(nil, nil, nil)); found != nil {
				c.errf(c.taskPositions[task], "no se puede devolver el error de Async:until: %s; no puede salir de su hilo", found)
			}
		}
		return true
	})
}

func (c *checker) checkTaskType(t ir.Type, name, action string, pos syntax.Pos) {
	if found := threadBoundType(t, c.taskParameter(c.cloneOwner, name)); found != nil {
		c.errf(pos, "no se puede %s %s: %s; no puede salir de su hilo, usa fiber", action, name, found)
	}
}

func (c *checker) checkTaskArguments(fn *ir.Func, pos syntax.Pos) {
	if fn.Origin == nil || len(c.taskTypeParams) == 0 {
		return
	}
	sub := specializationArguments(fn)
	var params []*ir.TypeParam
	for param := range sub {
		if _, required := c.taskTypeParams[taskTypeParameter{fn.Origin, param}]; required {
			params = append(params, param)
		}
	}
	sort.Slice(params, func(i, j int) bool { return params[i].Name < params[j].Name })
	for _, param := range params {
		path := c.taskTypeParams[taskTypeParameter{fn.Origin, param}]
		if found := threadBoundType(sub[param], c.taskParameter(c.cloneOwner, path)); found != nil {
			c.errf(pos, "%s() traslada %s a otro hilo: %s; usa fiber", fn.Name, path, found)
			return
		}
	}
}
