package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// Cada programa comparte un contrato base y una instancia por argumento
// de MustLock. Las tablas de implementaciones pertenecen al programa.
type lockContracts struct {
	program *ir.Program
	byArg   map[ir.Type]*ir.Interface
}

func (c *checker) lockContract(te *syntax.TypeExpr) ir.Type {
	var arg ir.Type
	if te.Name == "MustLock" {
		if len(te.Args) != 1 {
			c.errf(te.Pos, "MustLock pide un tipo: MustLock<T>")
			return ir.Invalid
		}
		arg = c.valueTypeArg(te.Args[0])
	} else if len(te.Args) != 0 {
		c.errf(te.Pos, "Lockeable no recibe argumentos de tipo")
		return ir.Invalid
	}
	contracts := c.lockContracts
	if i := contracts.byArg[arg]; i != nil {
		return i
	}
	prog := contracts.program
	m := prog.Modules[0]
	i := &ir.Interface{Name: te.Name, Vis: "pub", Module: m, Explicit: arg != nil, LockArg: arg}
	f := &ir.Func{Protocol: true, Name: "[lock]", Owner: i, Module: m, Vis: "pub", Ret: ir.ResultOf(ir.ActiveLock), Receiver: &ir.Var{Name: "this", Type: i, Param: true}, Params: []*ir.Var{{Name: "opciones", Type: ir.LockOptionsType, Param: true}}}
	i.Methods = []*ir.Func{f}
	c.methods[i] = map[string]*ir.Func{f.Name: f}
	contracts.byArg[arg] = i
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
					c.errf(p, "MustLock de lectura no permite escribir; declara MustLock<&T>")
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
