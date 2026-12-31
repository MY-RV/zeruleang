package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Cada programa comparte un contrato base y una instancia por argumento
// de MustLock. Las tablas de implementaciones pertenecen al programa.
type lockContracts struct {
	program            *ir.Program
	lockable, mustLock *ir.Interface
}

func (c *checker) lockContract(te *syntax.TypeExpr) ir.Type {
	var arg ir.Type
	name := c.importedName(te.Name)
	if name == "MustLock" {
		if len(te.Args) != 1 {
			c.errf(te.Pos, "MustLock takes one type: MustLock<T>")
			return ir.Invalid
		}
		arg = c.valueTypeArg(te.Args[0])
	} else if len(te.Args) != 0 {
		c.errf(te.Pos, "Lockeable takes no type arguments")
		return ir.Invalid
	}
	contracts := c.lockContracts
	prog := contracts.program
	m := prog.Modules[0]
	var i *ir.Interface
	if arg == nil {
		if contracts.lockable == nil {
			contracts.lockable = &ir.Interface{Lockeable: true, Name: name, Vis: "pub", Module: m}
		}
		i = contracts.lockable
	} else {
		if contracts.mustLock == nil {
			contracts.mustLock = &ir.Interface{Name: name, Vis: "pub", Module: m, Explicit: true}
		}
		i = contracts.mustLock.Instantiate([]ir.Type{arg})
		i.LockArg = arg
	}
	if len(i.Methods) != 0 {
		return i
	}
	f := &ir.Func{Protocol: true, Name: "[lock]", Owner: i, Module: m, Vis: "pub", Ret: ir.ResultOf(ir.ActiveLock), Receiver: &ir.Var{Name: "this", Type: i, Param: true}, Params: []*ir.Var{{Name: "options", Type: ir.LockOptionsType, Param: true}}}
	i.Methods = []*ir.Func{f}
	c.methods[i] = map[string]*ir.Func{f.Name: f}
	prog.Interfaces = append(prog.Interfaces, i)
	m.Interfaces = append(m.Interfaces, i)
	return i
}

func mustLockArg(s *ir.Struct) ir.Type {
	if s.Base != nil {
		s = s.Base
	}
	for _, i := range s.Interfaces {
		if i.LockArg != nil {
			return i.LockArg
		}
	}
	return nil
}
func (c *checker) hasCustomLock(x ir.Expr) bool {
	for f := c.activeLock; f != nil; f = f.parent {
		for _, t := range f.targets {
			if t.Custom != nil && ir.SameSharedKey(t.Custom, x) {
				return true
			}
		}
	}
	return false
}
func (c *checker) writableCustom(x ir.Expr, p syntax.Pos) bool {
	for {
		switch a := x.(type) {
		case *ir.FieldRef:
			if s, ok := a.X.Type().(*ir.Struct); ok {
				if arg := mustLockArg(s); arg != nil && arg.Kind() != ir.KExclusive {
					c.errf(p, "read MustLock does not allow writing; declare MustLock<&T> from zr:sync")
					return false
				}
			}
			x = a.X
		case *ir.Index:
			x = a.X
		case *ir.Unwrap:
			x = a.X
		default:
			return true
		}
	}
}
