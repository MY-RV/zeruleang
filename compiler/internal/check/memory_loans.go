package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Un dueño se mueve, se modifica y se destruye. Solo la memoria que lo
// respalda queda prestada, hasta el último movimiento o la limpieza.
func (c *checker) memorySource(x ir.Expr, direct bool) []loan {
	if value, ok := x.(*ir.InterfaceValue); ok {
		x = value.X
	}
	if _, constant := x.(*ir.ConstantRef); constant && ir.IsSystemMem(x.Type()) {
		if direct {
			return nil
		}
		return []loan{{staticMemory: true}}
	}
	if view, origins := c.viewOf(x); view != nil && len(origins) != 0 {
		deps := append([]loan(nil), origins...)
		for i := range deps {
			deps[i].systemMemory = direct
		}
		return deps
	}
	v, path := place(x)
	return []loan{{v: v, path: path, systemMemory: direct}}
}

func (c *checker) memoryDeps(x ir.Expr) []loan {
	if x == nil || c.st == nil {
		return nil
	}
	t := x.Type()
	if o, ok := t.(*ir.Optional); ok {
		t = o.Elem
	}
	if t == nil || t.Kind() != ir.KOwner && t.Kind() != ir.KArray {
		return nil
	}
	if deps, ok := c.ownerExprLoans[x]; ok {
		return deps
	}
	switch x := x.(type) {
	case *ir.MemCreate:
		// Al anidar dueños se conservan también los préstamos del valor.
		deps := c.memorySource(x.Receiver, ir.IsSystemMem(x.Receiver.Type()))
		return append(deps, c.memoryDeps(x.Value)...)
	case *ir.MemAlloc:
		return c.memorySource(x.Receiver, ir.IsSystemMem(x.Receiver.Type()))
	case *ir.VarRef:
		// Una especialización puede recibir el propio dueño por valor. Su
		// origen es el argumento correspondiente, aunque haya otros del mismo tipo.
		if owner, ok := t.(*ir.Owner); ok && x.Var.Param && x.Var.Mode == "*" {
			return []loan{{v: x.Var, systemMemory: ir.IsSystemMem(owner.Allocator)}}
		}
		return c.st.ownerLoans[x.Var]
	case *ir.Unwrap:
		return c.memoryDeps(x.X)
	case *ir.Some:
		return c.memoryDeps(x.X)
	case *ir.Call:
		if b := x.Func.MemoryBorrow; b != nil {
			return c.memoryInputs(b, x.Receiver, x.Args)
		}
	case *ir.OptionalCall:
		switch body := x.Body.(type) {
		case *ir.MemAlloc:
			return c.memorySource(x.X, ir.IsSystemMem(body.Receiver.Type()))
		case *ir.MemCreate:
			deps := c.memorySource(x.X, ir.IsSystemMem(body.Receiver.Type()))
			return append(deps, c.memoryDeps(body.Value)...)
		}
	case *ir.Invoke:
		return c.memoryInputs(x.T.MemoryBorrow, nil, x.Args)
	case *ir.Cond:
		return append(append([]loan(nil), c.memoryDeps(x.A)...), c.memoryDeps(x.B)...)
	case *ir.Coalesce:
		return append(append([]loan(nil), c.memoryDeps(x.X)...), c.memoryDeps(x.Y)...)
	case *ir.BlockExpr:
		return blockDeps(x.Body, x.Label, c.memoryDeps)
	case *ir.Switch:
		var deps []loan
		for _, b := range x.Branches {
			deps = append(deps, blockDeps(b.Body, x.Label, c.memoryDeps)...)
		}
		if x.Rescue != nil {
			deps = append(deps, blockDeps(x.Rescue.Body, x.Label, c.memoryDeps)...)
		}
		return deps
	}
	return nil
}

func (c *checker) memoryInputs(b *ir.BorrowResult, recv ir.Expr, args []ir.Expr) []loan {
	if b == nil {
		return nil
	}
	if b.Static {
		return []loan{{staticMemory: true}}
	}
	var deps []loan
	for _, source := range b.Sources {
		input := recv
		if source >= 0 && source < len(args) {
			input = args[source]
		}
		if input != nil {
			if containsOwner(input.Type()) {
				deps = append(deps, c.memoryDeps(input)...)
			} else {
				deps = append(deps, c.memorySource(input, b.SystemMemory)...)
			}
		}
	}
	return deps
}

func (c *checker) memoryLent(v *ir.Var, path string) bool {
	for owner, deps := range c.st.ownerLoans {
		if cursorType(owner.Type) {
			continue
		}
		for _, dep := range deps {
			if v == dep.v && overlap(path, dep.path) {
				return true
			}
		}
	}
	return false
}

func (c *checker) consumeMemory(x ir.Expr, to transferPurpose, pos syntax.Pos) ir.Expr {
	deps := c.memoryDeps(x)
	if len(deps) == 0 {
		return c.consumeValue(x, to, pos)
	}
	switch to.kind {
	case moveAssignment, moveDispose, moveConditional, moveBlock, moveCoalesce, moveFilter, moveFixedCast:
	case moveCallArgument:
		if !deps[0].systemMemory && x.Type().Kind() != ir.KOwner {
			c.errf(pos, "chunk holds a borrow of its memory; pass the array by borrow")
		}
	default:
		c.errf(pos, "owner holds a borrow of its memory; it cannot be moved to %s", to.destination())
	}
	return c.transferMemory(x, deps, to, pos)
}

func (c *checker) transferMemory(x ir.Expr, deps []loan, to transferPurpose, pos syntax.Pos) ir.Expr {
	if c.ownerExprLoans == nil {
		c.ownerExprLoans = map[ir.Expr][]loan{}
	}
	c.ownerExprLoans[x] = deps
	to.argument = false
	if some, ok := x.(*ir.Some); ok {
		some.X = c.transferMemory(some.X, deps, to, pos)
		return some
	}
	result := c.consumeValue(x, to, pos)
	if v, path := place(x); v != nil && path == "" {
		c.st.releaseOwner(v)
	}
	return result
}

func (c *checker) memoryVisible(dep loan, scope *scope, pos syntax.Pos) bool {
	if dep.v == nil {
		c.errf(pos, "owner needs memory that stays live; store the memory in a variable first")
		return false
	}
	for s := scope; s != nil; s = s.parent {
		if info := s.vars[dep.v.Name]; info != nil && info.v == dep.v {
			return true
		}
	}
	c.errf(pos, "owner holds a borrow of local memory %s outside its scope", dep.v.Name)
	return false
}

func (c *checker) memoryReturn(x ir.Expr, pos syntax.Pos) ir.Expr {
	deps := c.memoryDeps(x)
	for _, dep := range deps {
		index := -2
		if dep.v != nil && (dep.v.Mode != "*" || containsOwner(dep.v.Type)) {
			if dep.v == c.fn.Receiver && c.arrow == nil {
				index = -1
			}
			for i, v := range c.fn.Params {
				if v == dep.v {
					index = i
				}
			}
		}
		if index == -2 && !dep.staticMemory {
			if dep.v == nil {
				c.errf(pos, "cannot return an owner of temporary memory")
			} else {
				c.errf(pos, "cannot return an owner of local memory %s; take the memory as a parameter", dep.v.Name)
			}
			continue
		}
		b := c.fn.MemoryBorrow
		if b == nil || b.Static && !dep.staticMemory {
			b = &ir.BorrowResult{Static: dep.staticMemory, SystemMemory: dep.systemMemory}
			if !dep.staticMemory {
				b.Sources = []int{index}
			}
			c.fn.MemoryBorrow = b
			if c.arrow == nil {
				c.concreteChanged = true
			}
		} else if !dep.staticMemory && b.Sources[0] != index {
			c.errf(pos, "returned owner depends on multiple memory sources; use one borrowed input")
		}
	}
	return c.transferMemory(x, deps, transferPurpose{kind: moveReturn}, pos)
}
