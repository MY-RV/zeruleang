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
	T             *Async
	Thread        bool
	Body          *Block
	Label         string
	Captures      []*Var
	CaptureValues map[*Var]Expr
}

func (e *Task) Type() Type { return e.T }

type TaskJoin struct {
	X      Expr
	Repeat bool
}

func (e *TaskJoin) Type() Type {
	return ResultOf(e.X.Type().(*Async).Elem)
}

func RepeatableTaskResult(t Type) bool {
	return IsPrimitive(t) && IsCopy(t)
}

type TaskCombine struct {
	X    Expr
	Name string
	T    *Async
}

func (e *TaskCombine) Type() Type { return e.T }

// InferWaits computes the least effect fixed point; launching a task is a boundary.
func InferWaits(p *Program) {
	for changed := true; changed; {
		changed = false
		for _, f := range p.Funcs {
			if !f.Waits && Waits(f.Body) {
				f.Waits = true
				changed = true
			}
		}
	}
}
func FuncWaits(f *Func) bool {
	if f.Origin != nil {
		return FuncWaits(f.Origin)
	}
	return f.Waits
}
func Waits(root any) bool {
	return walkWaits(root, FuncWaits, nil)
}

// CleanupWaits also tracks synchronous standard input through call edges
// without inferring async Rust signatures for synchronous reads.
func CleanupWaits(p *Program) map[*Func]bool {
	blocking := map[*Func]bool{}
	bindings := map[*Var][]Expr{}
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
			}
			return true
		})
	}
	calls := func(f *Func) bool {
		for f.Origin != nil {
			f = f.Origin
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
		case *Cond:
			return invokes(x.A) || invokes(x.B)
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
	return blocking
}

func walkWaits(root any, calls func(*Func) bool, invokes func(Expr) bool) bool {
	waits := false
	Walk(root, func(node any) bool {
		switch x := node.(type) {
		case *Task:
			return false
		case *Arrow, *Generator:
			return false
		case *TaskCall:
			for _, input := range x.Inputs {
				waits = waits || walkWaits(input.Value, calls, invokes)
			}
			return false
		case *YieldNext:
			waits = true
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
		case *TaskJoin:
			waits = true
		case *ReadLine:
			waits = waits || invokes != nil
		case *Invoke:
			waits = waits || invokes != nil && invokes(x.Fun)
		case *Call:
			waits = waits || calls(x.Func)
		case *Stringify:
			waits = waits || calls(x.Method)
		}
		return true
	})
	return waits
}

// TaskCall launches a named block after evaluating its inputs in the caller.
type TaskCall struct {
	YieldNext     *YieldNext
	Deferred      Expr // built-in call with staged inputs
	Handled       bool
	T             *Async
	Thread        bool
	Inputs        []*Let
	Invoke        *Invoke
	Call          *Call
	Print         *Print
	Rescue        *Rescue
	Label         string
	Captures      []*Var
	CaptureValues map[*Var]Expr
}

func (e *TaskCall) Type() Type { return e.T }
