package rust

import (
	"fmt"
	"github.com/my-rv/zeruleang/internal/ir"
	"strings"
)

type enumHelpers struct{ data, values, fromKey, fromValue string }

func (e *emitter) helpers(en *ir.Enum) *enumHelpers {
	if h := e.enumHelpers[en]; h != nil {
		return h
	}
	h := &enumHelpers{data: e.fresh("data"), values: e.fresh("values"), fromKey: e.fresh("from_key"), fromValue: e.fresh("from_value")}
	e.enumHelpers[en] = h
	return h
}
func (e *emitter) enum(en *ir.Enum, funcs []*ir.Func) {
	h := e.helpers(en)
	name := e.symbolName(en)
	e.line("")
	customEq, customString := false, false
	for _, f := range funcs {
		if f.Owner == en && f.Protocol {
			customEq = customEq || f.Name == "[==]"
			customString = customString || f.Name == "[string]"
		}
	}
	if customEq {
		e.line("#[derive(Clone, Copy, Debug)]")
	} else {
		e.line("#[derive(Clone, Copy, PartialEq, Eq, Debug)]")
	}
	e.line("%senum %s {", visibility(en.Vis), name)
	e.ind++
	for _, ec := range en.Cases {
		e.line("%s,", ident(ec.Name))
	}
	e.ind--
	e.line("}")
	e.sharedLeaf(name, "")
	e.line("impl %s {", name)
	e.ind++
	if en.ValueType != ir.Void {
		e.line("%sfn %s(self) -> %s {", visibility(en.Vis), h.data, e.rustType(en.ValueType, false))
		e.ind++
		e.line("match self {")
		e.ind++
		for _, ec := range en.Cases {
			e.line("Self::%s => %s,", ident(ec.Name), e.expr(ec.Value, owned))
		}
		e.ind--
		e.line("}")
		e.ind--
		e.line("}")
	}
	var cases []string
	for _, ec := range en.Cases {
		cases = append(cases, "Self::"+ident(ec.Name))
	}
	e.line("%sfn %s() -> &'static [Self; %d] {", visibility(en.Vis), h.values, len(cases))
	e.ind++
	e.line("&[%s]", strings.Join(cases, ", "))
	e.ind--
	e.line("}")
	e.line("%sfn %s(value: &str) -> (%s<Self>, %s<%s>) {", visibility(en.Vis), h.fromKey, e.optionType, e.optionType, e.errorName())
	e.ind++
	e.line("match value {")
	e.ind++
	for _, ec := range en.Cases {
		e.line("%s => (%s(Self::%s), %s),", quote(ec.Name), e.some, ident(ec.Name), e.none)
	}
	e.line("_ => (%s, %s(%s { msg: %s::from(%s) })),", e.none, e.some, e.errorName(), e.stringType, quote("key inválida para "+en.Name))
	e.ind--
	e.line("}")
	e.ind--
	e.line("}")
	if en.ValueType != ir.Void {
		e.line("%sfn %s(value: %s) -> (%s<Self>, %s<%s>) {", visibility(en.Vis), h.fromValue, e.rustType(en.ValueType, true), e.optionType, e.optionType, e.errorName())
		e.ind++
		for _, ec := range en.Cases {
			condition := e.enumEqual("value", ec.Value)

			e.line("if %s { return (%s(Self::%s), %s); }", condition, e.some, ident(ec.Name), e.none)
		}
		e.line("(%s, %s(%s { msg: %s::from(%s) }))", e.none, e.some, e.errorName(), e.stringType, quote("valor inválido para "+en.Name))
		e.ind--
		e.line("}")
	}
	for _, f := range funcs {
		if f.Owner == en {
			e.line("")
			e.fn(f)
		}
	}
	e.ind--
	e.line("}")
	if customString {
		return
	}
	e.line("impl ::std::fmt::Display for %s {", name)
	e.ind++
	e.line("fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {")
	e.ind++
	e.line("f.write_str(match self {")
	e.ind++
	for _, ec := range en.Cases {
		e.line("Self::%s => %s,", ident(ec.Name), quote(ec.Name))
	}
	e.ind--
	e.line("})")
	e.ind--
	e.line("}")
	e.ind--
	e.line("}")
}

func (e *emitter) switchLabel(x *ir.Switch) string {
	if x.Label != "" {
		return x.Label
	}
	if l := e.switchLabels[x]; l != "" {
		return l
	}
	l := e.fresh("blk")
	e.switchLabels[x] = l
	return l
}
func (e *emitter) emitSwitch(x *ir.Switch) {
	if x.Rescue != nil {
		e.protected(x.T, func() { e.rawSwitch(x) }, func(payload string) {
			e.line("let %s = %s { msg: crate::%s::message(%s.as_ref()) };", rescueBinding(x.Rescue.Error.Name), e.errorName(), e.runtime, payload)
			body := x.Rescue.Body
			if x.Fallback != nil {
				copy := *body
				copy.Stmts = append(append([]ir.Stmt{}, body.Stmts...), &ir.Return{Label: e.switchLabel(x), Value: x.Fallback})
				body = &copy
			}
			e.rescueValue(body, x.T, e.switchLabel(x))
		})
		return
	}
	e.rawSwitch(x)
}
func (e *emitter) rawSwitch(x *ir.Switch) {
	if e.deferTargets[x.Label] && !e.activeDefers[x.Label] {
		e.line("{")
		e.ind++
		e.deferredScope(x, []string{x.Label}, nil, x.T, false, func() { e.rawSwitch(x) })
		e.ind--
		e.line("}")
		return
	}

	value := x.T != ir.Void || e.targetLabels[x.Label] || e.deferTargets[x.Label]
	done := e.localLabel(e.switchLabel(x))
	defer done()
	if value {
		e.line("%s: {", e.label(e.switchLabel(x)))
		e.ind++
	}

	subject := e.expr(x.Subject, natural)
	if x.Subject.Type().Kind() == ir.KUnion {
		subject = e.expr(x.Subject, view)
		if ir.IsCopy(x.Subject.Type()) {
			subject = "&(" + e.expr(x.Subject, natural) + ")"
		}
	}
	if x.Subject.Type() == ir.String {
		subject = e.expr(x.Subject, asStr)
	}
	e.line("match %s {", subject)
	e.ind++
	hasElse := false
	emit := func(b *ir.SwitchBranch) {
		var keys []string
		if b.Else {
			keys = []string{"_"}
			hasElse = true
		} else if b.Member >= 0 && b.Binding != nil {
			keys = []string{e.declarationName(x.Subject.Type().(*ir.Union)) + "::" + unionCase(b.Member) + "(" + e.varName(b.Binding) + ")"}
		} else {
			payloadKeys := false
			for _, k := range b.Keys {
				if k, ok := k.(*ir.UnionValue); ok && k.X != nil {
					payloadKeys = true
				}
			}
			if payloadKeys {
				for _, k := range b.Keys {
					v := k.(*ir.UnionValue)
					e.line("%s => {", e.unionPattern(v.Union, v.Index, v.X))
					e.stmts(b.Body)
					e.line("},")
				}
				return
			}
			for _, k := range b.Keys {
				keys = append(keys, e.expr(k, natural))
			}
		}
		e.line("%s => {", strings.Join(keys, " | "))
		e.stmts(b.Body)
		e.line("},")
	}
	for _, b := range x.Branches {
		if !b.Else {
			emit(b)
		}
	}
	for _, b := range x.Branches {
		if b.Else {
			emit(b)
		}
	}
	if !x.Exhaustive && !hasElse {
		e.line("_ => {},")
	}
	e.ind--
	e.line("}")
	if x.Fallback != nil {
		e.line("%s", e.expr(x.Fallback, owned))
	}
	if value || switchBreak(x) {
		e.ind--
		e.line("}")
	}
}

// Los datos se comparan por sus constantes, sin exigir operadores a los structs de zerulean.
func (e *emitter) enumEqual(value string, x ir.Expr) string {
	switch x := x.(type) {
	case *ir.StructLit:
		var fields []string
		for _, f := range x.Fields {
			fields = append(fields, e.enumEqual(value+"."+ident(f.Field.Name), f.Value))
		}
		if len(fields) == 0 {
			return "true"
		}
		return strings.Join(fields, " && ")
	case *ir.ArrayLit:
		parts := []string{fmt.Sprintf("%s.len() == %d", value, len(x.Elems))}
		for i, el := range x.Elems {
			parts = append(parts, e.enumEqual(fmt.Sprintf("%s[%d]", value, i), el))
		}
		return strings.Join(parts, " && ")
	case *ir.Nil:
		return value + ".is_none()"
	case *ir.Some:
		return value + ".as_ref().is_some_and(|v| " + e.enumEqual("(*v)", x.X) + ")"
	}
	return value + " == " + e.expr(x, natural)
}

func switchBreak(x *ir.Switch) bool {
	var has func(ir.Stmt) bool
	has = func(s ir.Stmt) bool {
		switch s := s.(type) {
		case *ir.Break:
			return s.Label == x.Label
		case *ir.Block:
			for _, s := range s.Stmts {
				if has(s) {
					return true
				}
			}
		case *ir.If:
			return has(s.Then) || s.Else != nil && has(s.Else)
		case *ir.Loop:
			return has(s.Body)
		}
		return false
	}
	for _, b := range x.Branches {
		if has(b.Body) {
			return true
		}
	}
	return false
}
