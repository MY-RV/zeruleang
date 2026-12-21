package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func directCursorCall(x ir.Expr) bool {
	if converted, ok := x.(*ir.IteratorValue); ok {
		return directCursorCall(converted.X)
	}
	_, ok := x.(*ir.Call)
	return ok
}

// Cursor dependencies belong to the owned cursor, which can be moved without
// moving the data borrowed by its suspended producer.
func cursorType(t ir.Type) bool { return ir.LazyCursorElem(t) != nil || t == ir.TextRunes }

func (c *checker) cursorDeps(x ir.Expr) []loan {
	if x == nil || !cursorType(x.Type()) {
		return nil
	}
	if deps, ok := c.ownerExprLoans[x]; ok {
		return deps
	}
	switch x := x.(type) {
	case *ir.Clone:
		return c.cursorDeps(x.X)
	case *ir.StringCall:
		if x.Name == "rune" {
			_, deps := c.sourceView(x.X, x.Pos)
			return deps
		}
	case *ir.VarRef:
		return c.st.ownerLoans[x.Var]
	case *ir.IteratorValue:
		return c.cursorDeps(x.X)
	case *ir.Call:
		if x.Func.CursorBorrow == nil {
			return nil
		}
		var deps []loan
		for _, source := range x.Func.CursorBorrow.Sources {
			input := x.Receiver
			if source >= 0 {
				if source >= len(x.Args) {
					continue
				}
				input = x.Args[source]
			}
			if _, literal := input.(*ir.Str); literal {
				continue
			}
			view, origins := c.viewOf(input)
			if view != nil && view.Static {
				continue
			}
			if len(origins) > 0 {
				for _, origin := range origins {
					if x.Func.CursorBorrow.Mutable {
						origin.mode = "&"
					}
					deps = append(deps, origin)
				}
			} else {
				v, path := place(input)
				mode := ""
				if x.Func.CursorBorrow.Mutable {
					mode = "&"
				}
				deps = append(deps, loan{v: v, path: path, mode: mode})
			}
		}
		return deps
	case *ir.Cond:
		return append(append([]loan(nil), c.cursorDeps(x.A)...), c.cursorDeps(x.B)...)
	case *ir.BlockExpr:
		return c.cursorBlockDeps(x.Body, x.Label)
	case *ir.Switch:
		var deps []loan
		for _, b := range x.Branches {
			deps = append(deps, c.cursorBlockDeps(b.Body, x.Label)...)
		}
		if x.Rescue != nil {
			deps = append(deps, c.cursorBlockDeps(x.Rescue.Body, x.Label)...)
		}
		return deps
	}
	return nil
}

func (c *checker) cursorBlockDeps(b *ir.Block, label string) []loan {
	return blockDeps(b, label, c.cursorDeps)
}
func blockDeps(b *ir.Block, label string, origins func(ir.Expr) []loan) []loan {
	var deps []loan
	ir.Walk(b, func(node any) bool {
		switch node := node.(type) {
		case *ir.Task, *ir.Arrow, *ir.Generator:
			return false
		case *ir.Return:
			if node.Label == label {
				deps = append(deps, origins(node.Value)...)
			}
		}
		return true
	})
	return deps
}

func (c *checker) consumeCursor(x ir.Expr, to transferPurpose, p syntax.Pos) ir.Expr {
	if deps := c.cursorDeps(x); len(deps) > 0 {
		if c.ownerExprLoans == nil {
			c.ownerExprLoans = map[ir.Expr][]loan{}
		}
		c.ownerExprLoans[x] = deps
		if ref, ok := x.(*ir.VarRef); ok {
			c.st.releaseOwner(ref.Var)
		}
	}
	return c.consumeMemory(x, to, p)
}

func (c *checker) cursorSourceVisible(dep loan, scope *scope, p syntax.Pos) bool {
	if dep.v == nil {
		c.errf(p, "el iterador conserva un préstamo temporal; guarda primero el dueño en una variable")
		return false
	}
	for s := scope; s != nil; s = s.parent {
		for _, v := range s.vars {
			if v.v == dep.v {
				return true
			}
		}
	}
	c.errf(p, "el iterador conserva el préstamo de %s fuera de su scope; crea el iterador dentro del scope de %s", dep.v.Name, dep.v.Name)
	return false
}

func (c *checker) bindOwner(v *ir.Var, x ir.Expr, p syntax.Pos, declare bool) {
	deps := c.cursorDeps(x)
	if memory := c.memoryDeps(x); len(memory) != 0 {
		deps = memory
		for _, dep := range memory {
			v.MemoryBacked = v.MemoryBacked || !dep.systemMemory
		}
	} else if v.MemoryBacked {
		// Una reasignación desde el sistema conserva la representación del
		// trozo, pero ya no presta la memoria anterior.
		deps = []loan{{staticMemory: true}}
	}
	if v.Name == "_" {
		return
	}
	if len(deps) == 0 {
		c.st.releaseOwner(v)
		return
	}
	s := c.scope
	for s != nil && (s.vars[v.Name] == nil || s.vars[v.Name].v != v) {
		s = s.parent
	}
	for _, dep := range deps {
		if dep.staticMemory {
			continue
		}
		if !cursorType(v.Type) {
			if !c.memoryVisible(dep, s, p) {
				continue
			}
		} else if !c.cursorSourceVisible(dep, s, p) {
			continue
		}
		if !declare && s != nil && s.vars[dep.v.Name] != nil {
			source, dest := s.vars[dep.v.Name].pos, s.vars[v.Name].pos
			if source.Line > dest.Line || source.Line == dest.Line && source.Col > dest.Col {
				if !cursorType(v.Type) {
					c.errf(p, "%s se suelta antes que %s; declara primero la memoria", dep.v.Name, v.Name)
				} else {
					c.errf(p, "el iterador conserva el préstamo de %s, que se suelta antes que %s; declara el dueño primero", dep.v.Name, v.Name)
				}
			}
		}
	}
	c.st.ownerLoans[v] = deps
}

func (c *checker) cursorReturn(x ir.Expr, p syntax.Pos) ir.Expr {
	deps := c.cursorDeps(x)
	if len(deps) > 0 {
		if c.arrow != nil {
			c.errf(p, "todavía no: devolver un iterador con préstamo desde una arrow; usa una función nombrada")
			return c.consumeCursor(x, transferPurpose{kind: moveReturn}, p)
		}
		for _, dep := range deps {
			index := -2
			if dep.v != nil && dep.v.Mode != "*" {
				if dep.v == c.fn.Receiver {
					index = -1
				}
				for i, v := range c.fn.Params {
					if dep.v == v {
						index = i
					}
				}
			}
			if index == -2 {
				if dep.v == nil {
					c.errf(p, "el iterador conserva un préstamo temporal; devuelve un iterador que posea sus capturas")
				} else {
					c.errf(p, "el iterador conserva el préstamo de %s local; devuelve un iterador que posea sus capturas", dep.v.Name)
				}
				continue
			}
			if dep.v.Mode == "&" {
				dep.mode = "&"
			}
			b := c.fn.CursorBorrow
			if b == nil {
				c.fn.CursorBorrow = &ir.BorrowResult{Sources: []int{index}, Mutable: dep.mode == "&"}
				c.concreteChanged = true
			} else if b.Sources[0] != index {
				c.errf(p, "ambiguo: el iterador devuelto depende de más de un préstamo; usa una sola entrada prestada o conserva copias")
				break
			} else if !b.Mutable && dep.mode == "&" {
				b.Mutable = true
				c.concreteChanged = true
			}
		}
	}
	return c.consumeCursor(x, transferPurpose{kind: moveReturn}, p)
}
