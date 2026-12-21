package check

import "github.com/my-rv/zeruleang/internal/ir"

// The current executor has a local queue for pool workers, but a caller may
// also be main, a dedicated thread or a temporary replacement worker. Until
// those launchers all service and retain their own queues, flag waits that
// may carry a task-local value instead of promising caller-thread affinity.
func (s *taskLocalSources) affinityWitness(body *ir.Block) *taskLocal {
	if !ir.Waits(body) {
		return nil
	}

	active := map[*ir.Func]bool{}
	var scan func(any, *taskLocal, *taskLocalCall) *taskLocal
	scan = func(root any, held *taskLocal, call *taskLocalCall) *taskLocal {
		if held != nil && ir.Waits(root) {
			return held
		}
		var found *taskLocal
		inspectCall := func(fn *ir.Func, frame *taskLocalCall) *taskLocal {
			if fn.Body == nil || active[fn] || !ir.FuncWaits(fn) {
				return nil
			}
			active[fn] = true
			defer delete(active, fn)
			if value := frame.args[fn.Receiver]; value != nil {
				origin := frame.argumentContext
				if frame.receiver == fn.Receiver {
					origin = frame.receiverContext
				}
				if found := s.value(value, nil, nil, origin); found != nil {
					return found
				}
			}
			for _, p := range fn.Params {
				if found := s.value(frame.args[p], nil, nil, frame.argumentContext); found != nil {
					return found
				}
			}
			return scan(fn.Body, nil, frame)
		}
		ir.Walk(root, func(node any) bool {
			if found != nil {
				return false
			}
			switch x := node.(type) {
			case *ir.Task, *ir.Arrow, *ir.Generator:
				return false
			case *ir.Block:
				local := held
				for _, stmt := range x.Stmts {
					if found = scan(stmt, local, call); found != nil {
						return false
					}
					switch bind := stmt.(type) {
					case *ir.Let:
						if bind.Var.Name != "_" && local == nil {
							local = s.value(bind.Value, nil, nil, call)
						}
					case *ir.Destructure:
						for i, v := range bind.Vars {
							if v.Name != "_" && local == nil {
								part := tupleTaskPart(i)
								if group, ok := bind.Value.Type().(*ir.Group); ok && i < len(group.Names) {
									part = "campo " + group.Names[i]
								}
								local = s.value(bind.Value, []string{part}, nil, call)
							}
						}
					case *ir.Assign:
						if local == nil {
							local = s.value(bind.Value, nil, nil, call)
						}
					}
				}
				if x.Rescue != nil {
					found = scan(x.Rescue.Body, held, call)
				}
				return false
			case *ir.Loop:
				if x.Var != nil && ir.Waits(x.Body) {
					found = taskLocalType(x.Var.Type, nil)
					if found == nil && x.Iter != nil && ir.LazyCursorElem(x.Iter.Type()) != nil {
						found = s.value(x.Iter, []string{taskYieldElement}, nil, call)
					}
				}
			case *ir.Call:
				found = s.callTargets(x, call, inspectCall)
			case *ir.Invoke:
				found = s.invokeTargets(x, call, inspectCall)
			}
			return found == nil
		})
		return found
	}
	return scan(body, nil, nil)
}
