package rust

import (
	"fmt"
	"github.com/my-rv/zeruleang/internal/ir"
	"strings"
)

func unionCase(i int) string { return fmt.Sprintf("Case%d", i) }

func (e *emitter) choiceTruth(t ir.Type, value string) string {
	switch v := t.(type) {
	case *ir.Optional:
		name := e.fresh()
		return "(match " + value + " { " + e.some + "(" + name + ") => " + e.choiceTruth(v.Elem, name) + ", " + e.none + " => false })"
	case *ir.Union:
		var arms []string
		for i, m := range v.Members {
			pattern := e.declarationName(v) + "::" + unionCase(i)
			result := "true"
			if m.Literal == nil {
				name := e.fresh()
				pattern += "(" + name + ")"
				result = e.choiceTruth(m.Type, name)
			} else if m.Type == ir.Bool {
				result = e.expr(m.Literal, natural)
			}
			arms = append(arms, pattern+" => "+result)
		}
		return "(match " + value + " { " + strings.Join(arms, ", ") + " })"
	}
	if t == ir.Bool {
		return "*(" + value + ")"
	}
	return "true"
}

func (e *emitter) unionPattern(u *ir.Union, index int, value ir.Expr, optional bool) string {
	pattern := e.declarationName(u) + "::" + unionCase(index)
	if value == nil {
		return pattern
	}
	name := e.fresh()
	actual := "*" + name
	if value.Type() == ir.String {
		actual = name + ".as_str()"
	}
	pattern += "(" + name + ")"
	if optional {
		pattern = e.some + "(" + pattern + ")"
	}
	return pattern + " if " + actual + " == " + e.expr(value, natural)
}

func (e *emitter) unionConvert(x *ir.UnionConvert, c ctx) string {
	from := x.X.Type().(*ir.Union)
	input := e.expr(x.X, owned)
	if c != owned {
		input = e.copyExpr(x.X)
	}
	var arms []string
	for n, target := range x.Cases {
		source := from.Members[n]
		pattern := e.declarationName(from) + "::" + unionCase(n)
		payload := ""
		if source.Literal == nil {
			payload = e.fresh()
			pattern += "(" + payload + ")"
		} else if x.Union.Members[target].Literal == nil {
			payload = e.expr(source.Literal, owned)
		}
		result := e.declarationName(x.Union) + "::" + unionCase(target)
		if x.Union.Members[target].Literal == nil {
			result += "(" + payload + ")"
		}
		arms = append(arms, pattern+" => "+result)
	}
	code := "(match " + input + " { " + strings.Join(arms, ", ") + " })"
	if c == view {
		return "&" + code
	}
	return code
}
func (e *emitter) union(u *ir.Union) {
	name := e.declarationName(u)
	e.line("")
	derive := "Clone"
	if ir.IsCopy(u) {
		derive += ", Copy"
	}
	if u.LiteralOnly() {
		derive += ", PartialEq, Eq"
	}
	e.line("#[derive(%s)]", derive)
	e.line("pub(crate) enum %s {", name)
	e.ind++
	for i, m := range u.Members {
		if m.Literal == nil {
			e.line("%s(%s),", unionCase(i), e.rustType(m.Type, false))
		} else {
			e.line("%s,", unionCase(i))
		}
	}
	e.ind--
	e.line("}")
	if u.LiteralOnly() {
		e.line("impl ::std::fmt::Display for %s {", name)
		e.ind++
		e.line("fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {")
		e.ind++
		e.line("match self {")
		e.ind++
		for i, m := range u.Members {
			e.line("Self::%s => write!(f, \"{}\", %s),", unionCase(i), e.expr(m.Literal, natural))
		}
		e.ind--
		e.line("}")
		e.ind--
		e.line("}")
		e.ind--
		e.line("}")
	}
}
func (e *emitter) unionLookup(x *ir.UnionLookup) string {
	var cases []string
	for i, m := range x.Union.Members {
		if m.Type == x.X.Type() {
			pattern := e.expr(m.Literal, natural)
			if ir.IsFloat(m.Type) {
				name := e.fresh()
				pattern = name + " if " + name + " == " + pattern
			}
			cases = append(cases, fmt.Sprintf("%s => ::std::result::Result::Ok(%s::%s)", pattern, e.declarationName(x.Union), unionCase(i)))
		}
	}
	cases = append(cases, "_ => ::std::result::Result::Err("+e.basicError(e.stringType+"::from("+quote("valor inválido para unión")+")")+")")
	input := e.expr(x.X, natural)
	if x.X.Type() == ir.String {
		input = e.expr(x.X, asStr)
	}
	return "{ match " + input + " { " + strings.Join(cases, ", ") + " } }"
}
