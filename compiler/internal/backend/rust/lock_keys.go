package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// La portilla tipada y la palabra del grupo proceden de la misma
// evaluación, también para índices calculados y manijas temporales.
func (e *emitter) lockPort(t *ir.LockTarget, key string) {
	if f := ir.PortProjection(t.Port); f != nil {
		e.line("let %s = &(%s);", key, e.readPlace(f.X))
		if !t.Frozen {
			e.line("let %s = %s.__zr_%s();", key, key, f.Field.Name)
		}
	} else {
		e.line("let %s = &(%s);", key, e.readPlace(t.Port))
	}
}

func (e *emitter) lockKeys(x *ir.LockKeys) string {
	list := e.fresh("targets")
	e.line("let mut %s = ::std::vec![];", list)
	for _, t := range x.Targets {
		switch {
		case t.Keys != nil:
			e.extendKeys(list, t.Keys)
		case t.Port != nil:
			e.lockPort(t, t.Saved)
			if !t.Frozen {
				e.line("%s.push(%s.__zr_target());", list, t.Saved)
			}
		case t.Global != nil:
			if a := t.Address.(*ir.Address); indexedPlace(a.X) {
				if e.keyChecks == nil {
					e.keyChecks = make(map[*ir.LockTarget]string)
				}
				e.keyChecks[t] = e.lockGlobalPlace(a.X)
			}
			e.line("%s.push(%s.__zr_key(|| ::zrrt::refs::Ref::__zr_new(())).__zr_write().__zr_target());", list, e.qualified(t.Global))
		default:
			e.line("%s.push(%s);", list, e.lockAddress(t.Address))
		}
	}
	return "::zrrt::refs::LockKey::__zr_keys(" + list + ")"
}

func (e *emitter) extendKeys(list string, x ir.Expr) {
	var value string
	if keys, ok := x.(*ir.LockKeys); ok {
		value = e.lockKeys(keys)
	} else {
		value = e.expr(x, natural)
	}
	e.line("%s.extend((%s).__zr_targets());", list, value)
}

func (e *emitter) keysExpr(x *ir.LockKeys, suffix string, result ir.Type, c ctx) string {
	code := e.buffered(func() {
		e.line("{")
		e.ind++
		value := e.lockKeys(x)
		e.line("%s%s", value, suffix)
		e.ind--
		e.line("}")
	})
	return e.valueAdapt(strings.TrimSpace(code), result, c)
}

// Buffer y los dueños de Memory ya retiran sus propios tramos. Un Vec
// local necesita retirar también las direcciones de sus elementos.
func (e *emitter) lockArray(x ir.Expr) string {
	if x.Type().Kind() != ir.KArray || ir.IsFixedArray(x.Type()) || bufferExpr(x) {
		return ""
	}
	for {
		switch v := x.(type) {
		case *ir.VarRef:
			return e.lockLocals[v.Var]
		case *ir.FieldRef:
			x = v.X
		case *ir.Unwrap:
			x = v.X
		case *ir.Index:
			x = v.X
		default:
			return ""
		}
	}
}

func (e *emitter) lockAddress(x ir.Expr) string {
	code := "::zrrt::refs::Target::address((" + e.expr(x, natural) + ").addr())"
	if a, ok := x.(*ir.Address); ok {
		for place := a.X; ; {
			switch v := place.(type) {
			case *ir.FieldRef:
				place = v.X
			case *ir.Unwrap:
				place = v.X
			case *ir.Index:
				if local := e.lockArray(v.X); local != "" {
					return code + ".__zr_local(&" + local + ")"
				}
				place = v.X
			default:
				return code
			}
		}
	}
	return code
}

func (e *emitter) lockResize(x *ir.ArrayCall, recv, index string) string {
	local := e.lockArray(x.X)
	if local == "" {
		return ""
	}
	at := "usize::MAX"
	switch x.Name {
	case "push", "pop", "tryPop", "reserve", "clear":
	case "pushStart", "popStart", "tryPopStart":
		at = "0"
	case "pushAt", "popAt":
		at = index
	default:
		return ""
	}
	return local + ".__zr_resize(" + recv + ", " + at + ", |" + recv + "| { "
}

func (e *emitter) poison(x *ir.Poison, c ctx) string {
	method := "__zr_any_poisoned"
	if x.Clear {
		method = "__zr_clear_poison"
	}
	if keys, ok := x.X.(*ir.LockKeys); ok {
		return e.keysExpr(keys, "."+method+"()", x.Type(), c)
	}
	return "(" + e.expr(x.X, natural) + ")." + method + "()"
}

func (e *scanState) scanLockKeys(x *ir.LockKeys) {
	e.needsZrrt, e.usesHandles = true, true
	for _, target := range x.Targets {
		e.scanExpr(target.Expr())
		e.scanVariable(target.Value)
		if target.Saved != "" {
			e.reserved.names[target.Saved] = true
		}
		if target.Address != nil {
			e.usesGlobalLocks = true
		}
	}
}
