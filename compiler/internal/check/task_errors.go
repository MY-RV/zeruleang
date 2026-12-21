package check

import (
	"slices"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

const taskResultError = "error de Result"

func (s *taskLocalSources) raised(body any, call *taskLocalCall) *taskLocal {
	return s.raiseOrigins(body, call, func(value ir.Expr, frame *taskLocalCall) *taskLocal {
		return s.value(value, nil, nil, frame)
	})
}

func (s *taskLocalSources) raiseOrigins(body any, call *taskLocalCall, find taskLocalOrigin) *taskLocal {
	var found *taskLocal
	called := func(fn *ir.Func, frame *taskLocalCall) *taskLocal {
		return s.callRaise(fn, frame, find)
	}
	ir.Walk(body, func(node any) bool {
		if found != nil {
			return false
		}
		switch x := node.(type) {
		case *ir.Task, *ir.Arrow, *ir.Generator, *ir.Checked:
			return false
		case *ir.Block:
			if x.Rescue != nil {
				found = s.raiseOrigins(x.Rescue.Body, call, find)
				return false
			}
			found = s.cleanupRaise(x, call, find)
		case *ir.Switch:
			if x.Rescue != nil {
				found = s.raiseOrigins(x.Rescue.Body, call, find)
				return false
			}
		case *ir.Lock:
			// Failure is stored in the Result when a lock is used as a value.
			if x.Value {
				return false
			}
		case *ir.Raise:
			if ir.IsError(x.X.Type()) {
				found = find(x.X, call)
			}
		case *ir.Call:
			found = s.callTargets(x, call, called)
		case *ir.Invoke:
			found = s.invokeTargets(x, call, called)
		case *ir.Loop:
			if x.Kind == ir.LoopIterator {
				found = s.cursorRaise(x.Iter, x.Next, call, find)
			}
		case *ir.IterableCall:
			found = s.cursorRaise(x.X, nil, call, find)
		}
		return found == nil
	})
	return found
}

func (s *taskLocalSources) callRaise(fn *ir.Func, frame *taskLocalCall, find taskLocalOrigin) *taskLocal {
	visit := taskLocalVisit{node: fn}
	if fn.Body == nil || s.active[visit] {
		return nil
	}
	s.active[visit] = true
	defer delete(s.active, visit)
	return s.raiseOrigins(fn.Body, frame, find)
}

func (s *taskLocalSources) cleanupRaise(body *ir.Block, call *taskLocalCall, find taskLocalOrigin) *taskLocal {
	return s.cleanupTargets(body, call, func(fn *ir.Func) *taskLocal {
		return s.callRaise(fn, call, find)
	})
}

func (s *taskLocalSources) cleanupTargets(body *ir.Block, call *taskLocalCall, visit func(*ir.Func) *taskLocal) *taskLocal {
	for _, site := range s.cleanups[body] {
		if site.fn != nil {
			if found := visit(site.fn); found != nil {
				return found
			}
			continue
		}
		// A generic helper may drop different concrete types at different
		// call sites. Use this call's arguments before following erased types.
		typ := site.erased
		for frame := call; frame != nil; frame = frame.argumentContext {
			sub := map[*ir.TypeParam]ir.Type{}
			for param, value := range frame.args {
				if param != nil && value != nil {
					inferType(param.Type, value.Type(), sub)
				}
			}
			typ = ir.Substitute(typ, sub)
		}
		if found := s.erasedCleanups(typ, visit, map[ir.Type]bool{}); found != nil {
			return found
		}
	}
	return nil
}

func (s *taskLocalSources) erasedCleanups(typ ir.Type, visit func(*ir.Func) *taskLocal, seen map[ir.Type]bool) *taskLocal {
	if typ == nil || seen[typ] {
		return nil
	}
	seen[typ] = true
	probe := checker{methods: s.methods, autoCleanups: map[cleanupSite]bool{}}
	probe.st = newFlowState()
	probe.recordCleanup(typ, syntax.Pos{})
	for site := range probe.autoCleanups {
		if site.fn != nil {
			if found := visit(site.fn); found != nil {
				return found
			}
			continue
		}
		for _, concrete := range s.cleanupTypes[site.erased] {
			if found := s.erasedCleanups(concrete, visit, seen); found != nil {
				return found
			}
		}
	}
	return nil
}

func (s *taskLocalSources) cursorRaise(cursor ir.Expr, next *ir.Func, call *taskLocalCall, find taskLocalOrigin) *taskLocal {
	if cursor == nil {
		return nil
	}
	if ir.LazyCursorElem(cursor.Type()) != nil {
		return s.trace(cursor, nil, nil, call, func(origin ir.Expr, frame *taskLocalCall) *taskLocal {
			if gen, ok := origin.(*ir.Generator); ok {
				return s.raiseOrigins(gen.Body, frame, find)
			}
			return nil
		})
	}
	if next != nil {
		return s.callTargets(&ir.Call{Func: next, Receiver: cursor}, call, func(fn *ir.Func, frame *taskLocalCall) *taskLocal {
			return s.callRaise(fn, frame, find)
		})
	}
	return nil
}

func (s *taskLocalSources) untilRaise(task *ir.TaskUntil, call *taskLocalCall, find taskLocalOrigin) *taskLocal {
	return s.invokeTargets(&ir.Invoke{Fun: task.Condition}, call, func(fn *ir.Func, frame *taskLocalCall) *taskLocal {
		return s.callRaise(fn, frame, find)
	})
}

// A rescue parameter refers to failures of its protected body. Its own
// handler is outside that protection and can raise one of those failures.
func (s *taskLocalSources) rescued(body any, call *taskLocalCall, find taskLocalOrigin) *taskLocal {
	switch body := body.(type) {
	case *ir.Block:
		if found := s.raiseOrigins(body.Stmts, call, find); found != nil {
			return found
		}
		return s.cleanupRaise(body, call, find)
	case *ir.Switch:
		if found := s.raiseOrigins(body.Subject, call, find); found != nil {
			return found
		}
		for _, branch := range body.Branches {
			if found := s.raiseOrigins(branch.Body, call, find); found != nil {
				return found
			}
		}
		return s.raiseOrigins(body.Fallback, call, find)
	}
	return nil
}

func (s *taskLocalSources) errorOrigin(at, path []string, selectOrigin taskLocalOrigin) taskLocalOrigin {
	return func(value ir.Expr, frame *taskLocalCall) *taskLocal {
		if found := s.trace(value, at, path, frame, selectOrigin); found != nil {
			found.hidden = true
			return found
		}
		return nil
	}
}

func (s *taskLocalSources) resultError(body *ir.Block, at, path []string, call *taskLocalCall, selectOrigin taskLocalOrigin) *taskLocal {
	switch {
	case len(at) == 0 && selectOrigin == nil:
		return s.raiseOrigins(body, call, s.errorOrigin(nil, append(path, taskResultError), nil))
	case len(at) > 0 && at[0] == taskResultError:
		return s.raiseOrigins(body, call, s.errorOrigin(at[1:], path, selectOrigin))
	}
	return nil
}

func (s *taskLocalSources) openedError(open *ir.ResultOpen, at, path []string, call *taskLocalCall, selectOrigin taskLocalOrigin) *taskLocal {
	if len(open.Paths) != 0 {
		part := tupleTaskPart(len(open.Paths))
		switch {
		case len(at) == 0 && selectOrigin == nil:
			path = append(path, part)
		case len(at) > 0 && at[0] == part:
			at = at[1:]
		default:
			return nil
		}
	}
	switch {
	case len(at) == 0 && selectOrigin == nil:
		return s.trace(open.X, []string{taskResultError}, append(path, "valor opcional"), call, nil)
	case len(at) > 0 && at[0] == "valor opcional":
		return s.trace(open.X, slices.Concat([]string{taskResultError}, at[1:]), path, call, selectOrigin)
	}
	return nil
}
