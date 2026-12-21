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
func (groups callbackGroups) markAtomicWaits() {
	for changed := true; changed; {
		changed = false
		for _, group := range groups {
			if !group.colored || group.send {
				continue
			}
			for _, arrow := range group.arrows {
				if !hasAtomicWait(arrow.Func.Body, map[*Func]bool{}) {
					continue
				}
				for _, v := range group.values {
					if call, ok := v.(*Invoke); ok && !call.AtomicWait {
						call.AtomicWait = true
						changed = true
					}
				}
				break
			}
		}
	}
}

func hasAtomicWait(body *Block, seen map[*Func]bool) bool {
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
			f := x.Func
			for f.Origin != nil {
				f = f.Origin
			}
			if f.Waits && !seen[f] {
				seen[f] = true
				found = hasAtomicWait(f.Body, seen)
			}
		}
		return !found
	})
	return found
}
