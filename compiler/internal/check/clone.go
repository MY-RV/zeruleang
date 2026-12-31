package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// La promoción del contexto envuelve la copia, igual que con las manijas.
// Una llamada concreta conserva los efectos de la implementación (incluida
// una espera). Rust solo necesita el trait Clone para copias indirectas.
func (c *checker) customClone(x ir.Expr, p syntax.Pos) ir.Expr {
	switch value := x.(type) {
	case *ir.Some:
		if cloned := c.customClone(value.X, p); cloned != nil {
			return &ir.Some{X: cloned}
		}
	case *ir.UnionValue:
		if value.X != nil {
			if cloned := c.customClone(value.X, p); cloned != nil {
				return &ir.UnionValue{Union: value.Union, Index: value.Index, X: cloned}
			}
		}
	case *ir.InterfaceValue:
		if cloned := c.customClone(value.X, p); cloned != nil {
			return &ir.InterfaceValue{Interface: value.Interface, X: cloned}
		}
	}
	if ir.CloneProtocol(x.Type()) == nil {
		return nil
	}
	if c.recursiveClone(x, p) {
		return bad
	}
	method := c.method(x.Type(), "[clone]", false)
	if method == nil || method.Receiver == nil {
		return bad
	}
	c.checkParameterUses(method, p)
	return c.protocolCall(method, x, nil, p)
}

func (c *checker) recursiveClone(x ir.Expr, p syntax.Pos) bool {
	if ref, ok := x.(*ir.VarRef); ok && c.cloneOwner != nil && c.cloneOwner.Name == "[clone]" && ref.Var == c.cloneOwner.Receiver {
		c.errf(p, "clone this inside [clone] would recurse forever; construct another value")
		return true
	}
	return false
}

func (c *checker) syncClone(t ir.Type, p syntax.Pos) {
	if c.protocolUses == nil {
		return
	}
	ir.ContainsCloned(t, func(part ir.Type) bool {
		if f := ir.CloneProtocol(part); f != nil {
			c.protocolUses.synchronous[protocolSite{c.module, f, p, "Clone"}] = true
		}
		return false
	})
}
