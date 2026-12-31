package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func (c *checker) lockTarget(target syntax.Expr) *ir.LockTarget {
	pos := target.ExprPos()
	if id, ok := unparen(target).(*syntax.Ident); ok {
		if vi := c.lookup(id.Name); vi != nil && vi.v.Global != nil && vi.v.Type.Kind() != ir.KPointer {
			c.errf(pos, "lock needs an address; use lock @%s", id.Name)
			return nil
		}
	}
	var x ir.Expr
	if addr, ok := unparen(target).(*syntax.AddressExpr); ok {
		x = c.address(addr, true)
		if c.editor != nil {
			c.editor.expression(target, x.Type())
		}
	} else {
		x = c.expr(target, ir.Invalid)
	}
	if x.Type() == ir.Invalid {
		return nil
	}
	if x.Type() == ir.LockType {
		t := &ir.LockTarget{Keys: x}
		c.borrowExpr(x)
		if v := root(x); v != nil {
			c.loans = append(c.loans, c.st.viewLoans[v]...)
		} else {
			c.borrowKeyTargets(t.Members())
		}
		return t
	}
	if ptr, ok := x.Type().(*ir.Pointer); ok {
		if !c.checkLockSize(ptr.Elem, pos) {
			return nil
		}
		t := &ir.LockTarget{Address: x, Write: true}
		if addr, direct := x.(*ir.Address); direct {
			if v := root(addr.X); v != nil {
				t.Global = v.Global
				if syntaxAddr, ok := unparen(target).(*syntax.AddressExpr); ok && t.Global != nil {
					c.globalLockAddress(syntaxAddr.X)
				}
				c.pinAddress(addr.X)
			}
		} else {
			c.requireUnsafe(ir.UnsafeStructured, pos, "lock on a stored address is only allowed")
			c.pinPointerOrigin(x)
		}
		return t
	}
	if ir.HandleName(x.Type()) == "RefLock" {
		arg := x.Type().(*ir.Struct).Args[0]
		if !c.checkLockSize(ir.ProjectedType(arg), pos) {
			return nil
		}
		t := &ir.LockTarget{Port: x, Write: arg.Kind() == ir.KExclusive}
		if field := ir.PortProjection(x); field != nil && ir.HandleName(field.X.Type()) == "IRef" {
			t.Frozen = true
			c.warnf(pos, "lock on IRef.read is unnecessary; read directly with .v")
		}
		c.borrowExpr(x)
		return t
	}
	if fn := c.method(x.Type(), "[lock]", false); fn != nil {
		if fn.Vis != "pub" || fn.Extension {
			c.errf(pos, "lock needs a public [lock] declared alongside the type")
			return nil
		}
		if root(x) == nil || !ir.SameSharedKey(x, x) {
			c.errf(pos, "cannot prove the lifetime of the [lock] target; store it in a variable")
			return nil
		}
		c.pinAddress(x)
		if methodOrigin(fn).LockBorrowsReceiver {
			c.borrowExpr(x)
		}
		return &ir.LockTarget{Custom: x, Protocol: fn, Write: true}
	}
	_, name := c.file.ExpressionAt(pos)
	if name == "" {
		name = "name"
	}
	switch {
	case ir.HandleName(x.Type()) == "IRef":
		c.errf(pos, "IRef needs no lock; read directly with %s.v", name)
	case ir.HandleName(x.Type()) == "VRef":
		c.errf(pos, "lock needs a read gate; use %s.read", name)
	case ir.IsHandleType(x.Type()):
		c.errf(pos, "lock needs a gate, not a handle of type %s; use .read or .write depending on the permit", x.Type())
	case x.Type().Kind() == ir.KTuple:
		c.errf(pos, "lock needs a tuple literal; list the targets directly in lock")
	case zeroLockSize(x.Type()):
		c.errf(pos, "cannot lock %s: its size is zero; use a nonempty lock target", x.Type())
	case !addressable(x):
		c.errf(pos, "lock needs a gate or an address; store the value in a variable and lock its address")
	default:
		c.errf(pos, "lock needs a gate or an address; use @%s", name)
	}
	return nil
}

func (c *checker) checkLockSize(t ir.Type, pos syntax.Pos) bool {
	if p, ok := t.(*ir.TypeParam); ok {
		c.paramUses[parameterUse{fn: c.cloneOwner, param: p, use: lockValue}] = true
	}
	if zeroLockSize(t) {
		c.errf(pos, "cannot lock %s: its size is zero", t)
		return false
	}
	return true
}

// No hace falta fijar el layout de un struct para detectar que todos
// sus campos miden cero. Las primitivas del runtime tienen su propio layout.
func zeroLockSize(t ir.Type) bool {
	switch x := t.(type) {
	case *ir.Struct:
		if x.RustPath != "" || x.COpaque || ir.IsHandleType(t) || ir.IsAtomic(t) || ir.IsCollection(t) || t == ir.CancelToken || ir.IsArenaMem(t) {
			return false
		}
		for _, f := range x.Fields {
			if !zeroLockSize(f.Type) {
				return false
			}
		}
		return true
	case *ir.Tuple:
		for _, elem := range x.Elems {
			if !zeroLockSize(elem) {
				return false
			}
		}
		return true
	case *ir.Array:
		return x.Len != nil && (x.Len == ir.ArrayLength(0) || zeroLockSize(x.Elem))
	}
	return t == ir.Void
}
