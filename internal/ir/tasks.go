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
	TokenBorrow   *Var
	Token         Expr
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
	Timeout Expr
	X       Expr
	Result  bool
}

func (e *TaskJoin) Type() Type {
	if e.Result {
		return e.X.Type().(*Async).Elem
	}
	return OptionalOf(Error)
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
	waits := false
	Walk(root, func(node any) bool {
		switch x := node.(type) {
		case *Task:
			waits = waits || Waits(x.Token)
			return false
		case *Arrow, *Generator:
			return false
		case *TaskCall:
			waits = waits || Waits(x.Token)
			for _, input := range x.Inputs {
				waits = waits || Waits(input.Value)
			}
			return false
		case *SyncCall:
			waits = waits || x.Name == "post" || x.Name == "next"
		case *IterableCall:
			if _, ok := x.X.Type().(*Sync); ok || LazyCursorElem(x.X.Type()) != nil {
				waits = true
			}
		case *Loop:
			if x.Kind == LoopIterator && x.Iter != nil {
				if _, ok := x.Iter.Type().(*Sync); ok || LazyCursorElem(x.Iter.Type()) != nil {
					waits = true
				}
			}
		case *TaskJoin:
			waits = true
		case *Call:
			waits = waits || FuncWaits(x.Func)
		}
		return true
	})
	return waits
}

// TaskCall launches a named block after evaluating its inputs in the caller.
type TaskCall struct {
	TokenBorrow   *Var
	Token         Expr
	Sync          *SyncCall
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
