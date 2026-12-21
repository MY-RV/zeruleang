package ir

// Async is an owning receipt for a running task.
type Async struct{ Elem Type }

func (*Async) Kind() Kind       { return KAsync }
func (t *Async) String() string { return "Async<" + t.Elem.String() + ">" }

var asyncTypes = map[Type]*Async{}

func AsyncOf(t Type) *Async {
	if a := asyncTypes[t]; a != nil {
		return a
	}
	a := &Async{Elem: t}
	asyncTypes[t] = a
	return a
}

type Task struct {
	Handled       bool
	Direct        *Func
	T             *Async
	Thread        bool
	Fiber         bool
	Body          *Block
	Label         string
	Captures      []*Var
	CaptureValues map[*Var]Expr
}

func (e *Task) Type() Type { return e.T }

type TaskJoin struct {
	SharedResult Type // IRef<T> o void al esperar por IRef.v; nil para una entrega ordinaria.
	X            Expr
	Timeout      Expr
	Repeat       bool
	Borrowed     bool
}

func (e *TaskJoin) Type() Type {
	if e.SharedResult != nil {
		return ResultOf(e.SharedResult)
	}
	return ResultOf(e.X.Type().(*Async).Elem)
}

func RepeatableTaskResult(t Type) bool {
	return IsPrimitive(t) && IsCopy(t)
}

type TaskCombine struct {
	ThreadBound bool
	X           Expr
	Name        string
	T           *Async
}

func (e *TaskCombine) Type() Type { return e.T }

// InferWaits computes the least effect fixed point; launching a task and creating
// an arrow are boundaries, invoking an awaitable arrow is a suspension point.
func InferWaits(p *Program) {
	callbacks := callbackFlows(p)
	for changed := true; changed; {
		changed = callbacks.propagate()
		for _, f := range p.Funcs {
			if !f.Waits && Waits(f.Body) {
				f.Waits = true
				changed = true
			}
		}
	}
	callbacks.markAtomicWaits()
	inferLockWaits(p)
}

// La adquisición puede suspender a la tarea, pero no cuenta como una
// espera externa dentro de otro lock. Las firmas de protocolos, interfaces
// y callbacks síncronos conservan su ABI y conducen la espera en su hilo.
func inferLockWaits(p *Program) {
	fixed := map[*Func]bool{}
	fix := func(f *Func) {
		for f != nil && f.Origin != nil {
			f = f.Origin
		}
		fixed[f] = true
	}
	for _, i := range p.Interfaces {
		for _, methods := range i.MethodSets {
			for _, m := range methods {
				fix(m)
			}
		}
	}
	var locks []*Lock
	var manual []*ManualLock
	light := false
	for _, f := range p.Funcs {
		Walk(f.Body, func(node any) bool {
			switch x := node.(type) {
			case *Task:
				light = light || !x.Thread
			case *ManualLock:
				if !x.Options.AlwaysImmediate() {
					manual = append(manual, x)
				}
			case *Lock:
				if x.Options.AlwaysImmediate() {
					break
				}
				for _, target := range x.Targets {
					if !target.Frozen {
						locks = append(locks, x)
						break
					}
				}
			}
			return true
		})
	}
	if !light || len(locks)+len(manual) == 0 {
		return
	}
	for _, m := range manual {
		m.Suspend = true
	}
	for _, l := range locks {
		l.Suspend = true
	}
	for changed := true; changed; {
		changed = false
		for _, f := range p.Funcs {
			if f.Origin == nil && !f.Waits && !f.LockWait && !fixed[f] && !f.Protocol && !(f.Name == "next" && f.Owner != nil) && Waits(f.Body) {
				f.LockWait, changed = true, true
			}
		}
	}
}

func FuncWaits(f *Func) bool {
	if f.Origin != nil {
		return FuncWaits(f.Origin)
	}
	return f.Waits || f.LockWait
}
func Waits(root any) bool {
	return walkWaits(root, FuncWaits, nil)
}

// BlockingWaits includes synchronous input, thread sleep and calls through function values.
func BlockingWaits(p *Program) (map[*Func]bool, func(any) bool) {
	blocking := map[*Func]bool{}
	bindings := map[*Var][]Expr{}
	baseFunc := func(f *Func) *Func {
		for f != nil && f.Origin != nil {
			f = f.Origin
		}
		return f
	}
	addBinding := func(v *Var, x Expr) {
		if v != nil && v.Type != nil && v.Type.Kind() == KFunction && x != nil {
			bindings[v] = append(bindings[v], x)
		}
	}
	for _, f := range p.Funcs {
		Walk(f.Body, func(node any) bool {
			switch x := node.(type) {
			case *Let:
				addBinding(x.Var, x.Value)
			case *Assign:
				addBinding(x.Var, x.Value)
			case *Call:
				for i, param := range baseFunc(x.Func).Params {
					if i < len(x.Args) {
						addBinding(param, x.Args[i])
					}
				}
			}
			return true
		})
	}
	calls := func(f *Func) bool {
		f = baseFunc(f)
		if f == nil {
			return false
		}
		if iface, ok := f.Owner.(*Interface); ok {
			for i, method := range iface.Methods {
				if method.Name != f.Name {
					continue
				}
				for _, methods := range iface.MethodSets {
					if i < len(methods) && blocking[baseFunc(methods[i])] {
						return true
					}
				}
				break
			}
		}
		return blocking[f]
	}
	active := map[Expr]bool{}
	var invokes func(Expr) bool
	invokes = func(x Expr) bool {
		if active[x] {
			return false
		}
		active[x] = true
		defer delete(active, x)
		switch x := x.(type) {
		case *Arrow:
			return walkWaits(x.Func.Body, calls, invokes)
		case *FuncRef:
			return calls(x.Func)
		case *VarRef:
			for _, value := range bindings[x.Var] {
				if invokes(value) {
					return true
				}
			}
		case *Transfer:
			return invokes(x.X)
		case *Clone:
			return invokes(x.X)
		case *Some:
			return invokes(x.X)
		case *Unwrap:
			return invokes(x.X)
		case *Cond:
			return invokes(x.A) || invokes(x.B)
		case *Call:
			waits := false
			Walk(baseFunc(x.Func).Body, func(node any) bool {
				switch n := node.(type) {
				case *Task, *Arrow, *Generator:
					return false
				case *Return:
					if n.Label == "" && n.Value != nil {
						waits = waits || invokes(n.Value)
					}
				}
				return !waits
			})
			return waits
		}
		return false
	}
	for changed := true; changed; {
		changed = false
		for _, f := range p.Funcs {
			if !blocking[f] && (f.Waits || walkWaits(f.Body, calls, invokes)) {
				blocking[f] = true
				changed = true
			}
		}
	}
	return blocking, func(root any) bool { return walkWaits(root, calls, invokes) }
}

func walkWaits(root any, calls func(*Func) bool, invokes func(Expr) bool) bool {
	waits := false
	Walk(root, func(node any) bool {
		switch x := node.(type) {
		case *Task:
			return false
		case *Arrow, *Generator:
			return false
		case *ManualLock:
			waits = waits || invokes == nil && x.Suspend || invokes != nil && x.Options.Until != nil
		case *Lock:
			// Una condición espera un cambio externo incluso si la toma
			// del candado en este programa solo bloquea el hilo.
			waits = waits || invokes == nil && x.Suspend || invokes != nil && x.Options.Until != nil
		case *IterableCall:
			if LazyCursorElem(x.X.Type()) != nil {
				waits = true
			}
		case *Loop:
			if x.Kind == LoopIterator && x.Iter != nil {
				if LazyCursorElem(x.Iter.Type()) != nil {
					waits = true
				}
			}
		case *AtomicCall:
			waits = waits || x.Name == "waitWhileEq" && (!x.Blocking || invokes != nil)
		case *TaskJoin:
			waits = true
		case *ReadLine:
			waits = waits || invokes != nil
		case *TaskSleep:
			waits = waits || x.Thread && invokes != nil
		case *Invoke:
			waits = waits || x.Waits || invokes != nil && invokes(x.Fun)
		case *Call:
			waits = waits || calls(x.Func)
		case *Stringify:
			waits = waits || calls(x.Method)
		}
		return true
	})
	return waits
}
