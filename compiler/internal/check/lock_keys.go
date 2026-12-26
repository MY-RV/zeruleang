package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func containsKeys(t ir.Type) bool { return ir.ContainsOwned(t, ir.IsKeyType) }

func (c *checker) lockKeys(call *syntax.Call) ir.Expr {
	args := call.Args
	if len(args) == 0 {
		c.errf(call.Pos, "Lock:keys necesita al menos un destino")
		return bad
	}
	if len(args) == 1 {
		if tuple, ok := unparen(args[0]).(*syntax.TupleExpr); ok {
			args = tuple.Elems
		}
	}
	for _, arg := range args {
		x := unparen(arg)
		_, group := x.(*syntax.GroupLit)
		_, brace := x.(*syntax.BraceValue)
		if _, bound := c.groupBinding(x); bound || group || brace {
			c.errf(arg.ExprPos(), "Lock:keys no recibe opciones; pásalas a lock")
			return bad
		}
	}
	targets, bindings := c.lockTargets(args)
	if targets == nil {
		return bad
	}
	for i, t := range targets {
		if t.Custom != nil {
			c.errf(call.Pos, "Lock:keys recibe portillas y direcciones; este tipo decide qué bloquea en su [lock]. Usa lock x as {key} { … } y pregunta con key.anyPoisoned()")
			return bad
		}
		if t.Port != nil {
			if !c.lockBinding(t, bindings[i], call.Pos) {
				return bad
			}
			t.Value.KeyValue = true
			t.Saved = c.freshName("saved_port")
		}
	}
	return &ir.LockKeys{Targets: targets}
}

// Resolver primero los operandos. Los nombres desarmados no se pueden
// usar para calcular otro destino de la misma cabecera.
func (c *checker) lockTargets(args []syntax.Expr) ([]*ir.LockTarget, []*syntax.LockDestructure) {
	var targets, known []*ir.LockTarget
	bindings := make([]*syntax.LockDestructure, len(args))
	for i, target := range args {
		if d, ok := unparen(target).(*syntax.LockDestructure); ok {
			bindings[i], target = d, d.X
		}
		t := c.lockTarget(target)
		if t == nil {
			return nil, nil
		}
		if d := bindings[i]; d != nil && t.Port == nil {
			c.errf(d.Pos, "solo se desarma una portilla de lock; usa read o write")
			return nil, nil
		}
		for _, piece := range ir.Destinations([]*ir.LockTarget{t}) {
			for _, other := range known {
				if (piece.Write || other.Write) && piece.SameDestination(other) {
					c.errf(target.ExprPos(), "lock repite una pieza; solo se puede repetir para leer")
					return nil, nil
				}
			}
			known = append(known, piece)
		}
		targets = append(targets, t)
	}
	return targets, bindings
}

func (c *checker) lockBinding(port *ir.LockTarget, d *syntax.LockDestructure, pos syntax.Pos) bool {
	name := c.freshName("locked")
	if d != nil {
		if len(d.Fields) != 1 || d.Fields[0].Field.Text != "v" {
			c.errf(d.Pos, "la portilla de lock solo se desarma con :{v} o :{v: nombre}")
			return false
		}
		if binding := d.Fields[0].Name; binding.Text != "_" {
			name, pos = binding.Text, binding.Pos
		}
	}
	elem := ir.ProjectedType(port.Port.Type().(*ir.Struct).Args[0])
	port.Value = c.declare(name, pos, elem, !port.Write)
	port.Value.LockValue = true
	if port.Write {
		port.Value.Mode = "&"
	}
	return true
}

func (c *checker) lockValueScope(v *ir.Var) *scope {
	for _, a := range c.st.manual {
		if a.status == held {
			for _, t := range a.targets {
				if t.Value == v {
					return a.scope
				}
			}
		}
	}
	for frame := c.activeLock; frame != nil; frame = frame.parent {
		for _, target := range frame.targets {
			if target.Value == v {
				return frame.scope
			}
		}
	}
	return nil
}

func (c *checker) checkKeyValue(v *ir.Var, p syntax.Pos) {
	if c.lockValueScope(v) == nil {
		c.errf(p, "%s solo se puede usar dentro de lock sobre sus llaves", v.Name)
	}
}

// La llamada ya terminó. Retener los mismos orígenes hasta el último
// uso de las llaves, también cuando se mueven a otra variable.
func (c *checker) borrowKeyTargets(targets []*ir.LockTarget) {
	for _, t := range targets {
		switch {
		case t.Keys != nil:
			if v := root(t.Keys); v != nil {
				c.loans = append(c.loans, c.st.viewLoans[v]...)
			} else {
				c.borrowKeyTargets(t.Members())
			}
		case t.Port != nil:
			c.borrowExpr(t.Port)
			if v := root(t.Port); v != nil {
				c.loans = append(c.loans, c.st.viewLoans[v]...)
			}
		case t.Global == nil:
			if a, ok := t.Address.(*ir.Address); ok {
				c.pinAddress(a.X)
			} else {
				c.pinPointerOrigin(t.Address)
			}
		}
	}
}

func (c *checker) bindKeys(v *ir.Var, x ir.Expr, p syntax.Pos) {
	if !ir.IsKeyType(v.Type) || v.Name == "_" {
		return
	}
	switch source := x.(type) {
	case *ir.LockKeys:
		v.KeyTargets = source.Targets
		n := len(c.loans)
		c.borrowKeyTargets(source.Targets)
		c.st.viewLoans[v] = append([]loan(nil), c.loans[n:]...)
		c.loans = c.loans[:n]
	case *ir.ActiveField:
		if owner := root(source.X); owner != nil {
			c.st.viewLoans[v] = c.st.viewLoans[owner]
			if a, ok := c.st.manual[owner]; ok {
				c.st.viewLoans[v] = a.loans
			}
		}
	case *ir.VarRef:
		v.KeyTargets = source.Var.KeyTargets
		c.st.viewLoans[v] = c.st.viewLoans[source.Var]
	default:
		c.errf(p, "las llaves necesitan destinos conocidos; usa Lock:keys directamente (Lock se importa de zr:sync)")
	}
	recordViewOwners(v, c.st.viewLoans[v])
}
