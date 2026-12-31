package rust

import (
	"fmt"
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"strings"
)

func unionCase(i int) string { return fmt.Sprintf("Case%d", i) }

func (e *emitter) choiceTruth(t ir.Type, value string, views ir.ContainerViews) string {
	switch v := t.(type) {
	case *ir.TypeParam:
		if e.truthTypes[v] {
			return "<" + ident(v.Name) + " as crate::" + e.truthTrait + ">::truth(" + value + ")"
		}
	case *ir.Optional:
		name := e.fresh()
		return "(match " + value + " { " + e.some + "(" + name + ") => " + e.choiceTruth(v.Elem, name, views.Field(0)) + ", " + e.none + " => false })"
	case *ir.Union:
		var arms []string
		for i, m := range v.Members {
			pattern := e.unionName(v, views != nil) + "::" + unionCase(i)
			result := "true"
			if m.Literal == nil {
				name := e.fresh()
				pattern += "(" + name + ")"
				result = e.choiceTruth(m.Type, name, views.Field(i))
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

func (e *emitter) unionPattern(u *ir.Union, index int, value ir.Expr, optional bool, views ir.ContainerViews) string {
	pattern := e.unionName(u, views != nil) + "::" + unionCase(index)
	if value == nil {
		return pattern
	}
	name := e.fresh()
	actual := "*" + name
	if value.Type() == ir.String && !views.Field(index).Leaf() {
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
	} else if _, used := e.comparisons[u]; used {
		derive += ", PartialEq"
	}
	storage := e.unionStorage[u]
	if storage != nil {
		var params []string
		for i, m := range u.Members {
			if m.Literal == nil {
				params = append(params, fmt.Sprintf("T%d", i))
			}
		}
		e.line("pub(crate) type %s = %s;", name, e.unionStorageType(u, nil))
		name = e.declarationName(storage) + "<" + strings.Join(params, ", ") + ">"
	}
	if storage != nil || ir.SyncClone(u) {
		e.line("#[derive(%s)]", derive)
	}
	e.line("pub(crate) enum %s {", name)
	e.ind++
	for i, m := range u.Members {
		if m.Literal == nil {
			typ := e.rustType(m.Type, false)
			if storage != nil {
				typ = fmt.Sprintf("T%d", i)
			}
			e.line("%s(%s),", unionCase(i), typ)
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
	cases = append(cases, "_ => ::std::result::Result::Err("+e.basicError(e.stringType+"::from("+quote("invalid union value")+")")+")")
	input := e.expr(x.X, natural)
	if x.X.Type() == ir.String {
		input = e.expr(x.X, asStr)
	}
	return "{ match " + input + " { " + strings.Join(cases, ", ") + " } }"
}

func (e *emitter) unionTest(x *ir.UnionTest) string {
	pattern := e.unionPattern(x.X.Type().(*ir.Union), x.Index, x.Value, false, ir.ProjectedViews(x.X))
	code := "matches!(&(" + e.expr(x.X, natural) + "), " + pattern + ")"
	if x.Neg {
		return "!" + code
	}
	return code
}

func (e *emitter) unionValue(x *ir.UnionValue) string {
	code := e.unionName(x.Union, x.ViewStorage) + "::" + unionCase(x.Index)
	if x.X != nil {
		code += "(" + e.expr(x.X, owned) + ")"
	}
	return code
}

func (e *emitter) copyCase(code string, t ir.Type) string {
	if en, ok := t.(*ir.Enum); ok {
		return e.enumCaseCopy(code, en)
	}
	u := t.(*ir.Union)
	var arms []string
	for i, m := range u.Members {
		name := e.declarationName(u) + "::" + unionCase(i)
		if m.Literal != nil {
			arms = append(arms, name+" => "+name)
			continue
		}
		item := e.fresh()
		value := "*" + item
		if en, ok := m.Type.(*ir.Enum); ok && !ir.IsCopy(en) {
			value = e.enumCaseCopy(value, en)
		}
		arms = append(arms, name+"("+item+") => "+name+"("+value+")")
	}
	return "(match &(" + code + ") { " + strings.Join(arms, ", ") + " })"
}
