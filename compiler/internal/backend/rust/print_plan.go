package rust

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// Los valores que esperan necesitan un futuro. Mantener los dos conjuntos
// separados evita propagar esperas entre impresiones independientes.
type printPlan struct {
	name              string
	wait, send, units bool
	types             map[ir.Type]*ir.Func
}

func (p *plan) planPrinting() {
	for method, args := range p.program.Textable {
		for t, f := range args {
			p.formatGenerics = p.formatGenerics || f.Composite || t.Kind() == ir.KInterface || t.Kind() == ir.KOptional && !ir.FuncWaits(method)
		}
	}
	for _, f := range p.formats {
		for _, t := range f.Types {
			p.formatGenerics = p.formatGenerics || t.Kind() == ir.KTypeParam
		}
		p.printPlan(f.Waits()).include(f, p.program.Textable)
	}
	if p.formatGenerics {
		for _, m := range p.printMethods {
			p.printPlan(ir.FuncWaits(m.Method)).include(&ir.TextFormat{Types: []ir.Type{m.X.Type(), m.Method.Owner}}, p.program.Textable)
		}
	} else {
		p.planTextable()
	}
	for _, plan := range p.printPlans {
		if plan == nil {
			continue
		}
		name := "ZrPrint"
		if plan.wait {
			name += "Async"
			plan.send = p.sendText || p.sendPrint
		}
		plan.name = p.reserved.generatedName(name)
		for t := range plan.types {
			if tp, ok := t.(*ir.TypeParam); ok && tp.Has("UTF") && p.usesGenericUTF {
				plan.types[ir.UTF] = nil
			}
			if (ir.IsText(t) || t == ir.Rune) && p.quoteText == "" {
				p.quoteText = p.reserved.generatedName("__zr_quote")
			}
		}
	}
}

func (p *plan) printPlan(wait bool) *printPlan {
	i := 0
	if wait {
		i = 1
	}
	if p.printPlans[i] == nil {
		p.printPlans[i] = &printPlan{wait: wait, types: map[ir.Type]*ir.Func{}}
	}
	return p.printPlans[i]
}

func (p *printPlan) include(f *ir.TextFormat, uses ir.TextableUses) {
	for _, t := range f.Types {
		if _, ok := p.types[t]; ok {
			continue
		}
		p.types[t] = nil
		if unit, ok := t.(*ir.TextUnitType); ok {
			if unit.Text.Kind() == ir.KTypeParam {
				p.units = true
				p.types[ir.U8], p.types[ir.U16], p.types[ir.Rune] = nil, nil, nil
			} else if unit.Text == ir.Utf32 {
				p.types[ir.Rune] = nil
			}
		}
		if tp, ok := t.(*ir.TypeParam); ok {
			for _, arg := range uses[tp.StringMethod] {
				p.include(arg, uses)
			}
			for _, member := range tp.ListMembers() {
				p.types[member] = nil
			}
			if tp.Has("UTF") {
				for _, member := range []ir.Type{ir.String, ir.Utf16, ir.Utf32} {
					p.types[member] = nil
				}
			}
		}
	}
	for _, call := range f.Calls {
		t := call.X.Type()
		p.types[t] = call.Method
		// Un parámetro con contrato Error o [text] se despacha por la
		// interfaz, sin pasar por el límite nominal Textable.
		if t.Kind() == ir.KTypeParam {
			origin := ir.FuncOrigin(call.Method)
			if iface, ok := origin.Owner.(*ir.Interface); ok {
				for _, impl := range iface.Implementors {
					if _, exists := p.types[impl]; !exists {
						p.types[impl] = origin
					}
				}
			}
		}
	}
}

func (e *emitter) compositeText(x ir.Expr, wait bool, views ir.ContainerViews) string {
	plan := e.printPlan(wait)
	out := e.fresh("out")
	code := e.expr(x, natural)
	if ir.IsCollectionView(x.Type()) {
		items := e.fresh("items")
		return "{ let " + items + " = &(" + code + "); let mut " + out + " = " + e.stringType + "::from(\"[\"); " +
			"{ let out = &mut " + out + "; for (i, item) in " + items + projection(x.Type()) + ".enumerate() { " +
			"if i != 0 { out.push_str(\", \"); } " + plan.render("item", "true") + " } out.push(']'); } " + out + " }"
	}
	if a, ok := x.Type().(*ir.Array); ok && a.Len == nil && e.usesBuffers {
		code = "&(" + code + ")[..]"
	}
	if views == nil {
		views = ir.ProjectedViews(x)
	}
	if views != nil && ir.ContainsOwned(x.Type(), func(t ir.Type) bool { return t == ir.Utf16 || t == ir.Utf32 }) {
		return strings.TrimSpace(e.buffered(func() {
			e.line("{")
			e.ind++
			e.line("let value = &(%s);", code)
			e.line("let mut %s = %s::new();", out, e.stringType)
			e.line("let out = &mut %s;", out)
			e.printContainer(plan, x.Type(), "value", "false", views)
			e.line("%s", out)
			e.ind--
			e.line("}")
		}))
	}
	call := "crate::" + plan.name + "::render(&(" + code + "), &mut " + out + ", false)"
	if wait {
		if e.async {
			call += ".await"
		} else {
			call = e.blockOnCallback(call)
		}
	}
	return "{ let mut " + out + " = " + e.stringType + "::new(); " + call + "; " + out + " }"
}

// Una vista de utf16 o utf32 tiene el mismo tipo Rust que una vista de
// arreglos de bytes. Solo la proyección de zerulean permite distinguirlas.
func (e *emitter) printContainer(p *printPlan, t ir.Type, base, nested string, views ir.ContainerViews) {
	child := func(i int, typ ir.Type, value, inner string) {
		view := views.Field(i)
		if len(view) != 0 {
			e.printContainer(p, typ, value, inner, view)
		} else if view.Leaf() && (typ == ir.Utf16 || typ == ir.Utf32) {
			e.line("crate::%s(out, crate::%s::Source::runes(*(%s)), '\"');", e.quoteText, e.textModule, value)
		} else {
			e.line("%s", p.render(value, inner))
		}
	}
	switch v := t.(type) {
	case *ir.Array:
		e.line("out.push('[');")
		e.line("for (i, item) in (%s).iter().enumerate() {", base)
		e.ind++
		e.line("if i != 0 { out.push_str(\", \"); }")
		child(0, v.Elem, "item", "true")
		e.ind--
		e.line("}")
		e.line("out.push(']');")
	case *ir.Tuple:
		e.line("out.push('(');")
		for i, elem := range v.Elems {
			if i != 0 {
				e.line("out.push_str(\", \");")
			}
			child(i, elem, fmt.Sprintf("&(%s).%d", base, i), "true")
		}
		e.line("out.push(')');")
	case *ir.Optional:
		e.line("match %s {", base)
		e.line("    ::std::option::Option::Some(value) => {")
		e.ind += 2
		child(0, v.Elem, "value", nested)
		e.ind -= 2
		e.line("    }")
		e.line("    ::std::option::Option::None => out.push_str(\"nil\"),")
		e.line("}")
	case *ir.Union:
		name := "Self"
		if views != nil {
			name = e.unionName(v, true)
		}
		e.line("match %s {", base)
		for i, m := range v.Members {
			pattern, value := "(value)", "value"
			if m.Literal != nil {
				pattern, value = "", "&("+e.expr(m.Literal, natural)+")"
			}
			e.line("    %s::%s%s => {", name, unionCase(i), pattern)
			e.ind += 2
			child(i, m.Type, value, nested)
			e.ind -= 2
			e.line("    }")
		}
		e.line("}")
	}
}
