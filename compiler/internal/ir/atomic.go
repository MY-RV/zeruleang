package ir

// Atomic se instancia como cualquier struct genérico, pero su almacenamiento
// y sus operaciones pertenecen a zrrt. La identidad no depende del alias.
var Atomic = &Struct{Name: "Atomic", Vis: "pub", TypeParams: []*TypeParam{{Name: "T"}}}

func IsAtomic(t Type) bool {
	s, ok := t.(*Struct)
	return ok && (s == Atomic || s.Base == Atomic)
}

type MemoryOrder string

const (
	SeqCst  MemoryOrder = "seqcst"
	Relaxed MemoryOrder = "relaxed"
	Acquire MemoryOrder = "acquire"
	Release MemoryOrder = "release"
	AcqRel  MemoryOrder = "acqrel"
)

type AtomicCall struct {
	Blocking bool // waitWhileEq en un hilo propio
	Name     string
	Receiver Expr // nil en :new
	Arg      Expr // change recibe la pareja completa
	Order    MemoryOrder
	T        Type
}

func (e *AtomicCall) Type() Type { return e.T }

// Un callback que presta un atómico puede suspenderse aunque su futuro no
// sea Send. Sigue las llamadas de ese grupo, sin entrar en tareas nuevas.
func (groups callbackGroups) markAtomicWaits(dispatch Dispatch) {
	for changed := true; changed; {
		changed = false
		for _, group := range groups {
			if !group.colored || group.send {
				continue
			}
			seen := map[*Func]bool{}
			waits := false
			for _, arrow := range group.arrows {
				waits = waits || dispatch.hasAtomicWait(arrow.Func.Body, seen)
			}
			for _, ref := range group.refs {
				waits = waits || dispatch.hasAtomicWait(FuncOrigin(ref.Func).Body, seen)
			}
			if !waits {
				continue
			}
			for _, v := range group.values {
				if call, ok := v.(*Invoke); ok && !call.AtomicWait {
					call.AtomicWait = true
					changed = true
				}
			}
		}
	}
}

func (d Dispatch) hasAtomicWait(body *Block, seen map[*Func]bool) bool {
	var follow func(*Func) bool
	follow = func(f *Func) bool {
		f = FuncOrigin(f)
		if !f.Waits || seen[f] {
			return false
		}
		seen[f] = true
		for impl := range d[f] {
			if follow(impl) {
				return true
			}
		}
		return d.hasAtomicWait(f.Body, seen)
	}
	found := false
	Walk(body, func(node any) bool {
		if found {
			return false
		}
		switch x := node.(type) {
		case *Task, *Arrow, *Generator:
			return false
		case *AtomicCall:
			found = x.Name == "waitWhileEq"
		case *Invoke:
			found = x.AtomicWait
		case *Call:
			found = follow(x.Func)
		case *Stringify:
			found = follow(x.Method)
		}
		return !found
	})
	return found
}
