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
	T        *Async
	Thread   bool
	Body     *Block
	Label    string
	Captures []*Var
}

func (e *Task) Type() Type { return e.T }

type TaskJoin struct {
	X      Expr
	Result bool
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
			return false
		case *TaskJoin:
			waits = true
		case *Call:
			waits = waits || FuncWaits(x.Func)
		}
		return true
	})
	return waits
}
