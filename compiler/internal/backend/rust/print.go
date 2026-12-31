package rust

import (
	"fmt"
	"slices"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

func (e *emitter) textPrintBounds(runtime string) string {
	const unit = "type Unit: Copy + std::fmt::Display + PartialEq"
	for _, p := range e.printPlans {
		if p != nil && p.units {
			runtime = strings.ReplaceAll(runtime, unit, unit+" + crate::"+p.name)
		}
	}
	return runtime
}

func (p *printPlan) signature() string {
	if !p.wait {
		return "fn render(&self, out: &mut ::std::string::String, nested: bool)"
	}
	send := ""
	if p.send {
		send = " + Send"
	}
	return "fn render<'a>(&'a self, out: &'a mut ::std::string::String, nested: bool) -> ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = ()>" + send + " + 'a>>"
}

func (e *emitter) printSupport() {
	if e.quoteText != "" {
		e.line("")
		e.line("fn %s(out: &mut ::std::string::String, chars: impl ::std::iter::Iterator<Item = char>, quote: char) {", e.quoteText)
		e.line("%s", quoteBody)
	}
	for _, p := range e.printPlans {
		if p != nil {
			e.line("")
			bound := ""
			if p.send {
				bound = ": Sync"
			}
			e.line("pub(crate) trait %s%s { %s; }", p.name, bound, p.signature())
		}
	}
	e.printImpls(nil)
}

// Las implementaciones de los tipos nominales se emiten en su módulo,
// donde se pueden consultar también los campos privados.
func (e *emitter) printImpls(home *ir.Module) {
	for _, p := range e.printPlans {
		if p == nil {
			continue
		}
		trait := "crate::" + p.name
		impls := map[string]func(){}
		add := func(params, typ, bounds string, body func()) {
			head := "impl" + params + " " + trait + " for " + typ + bounds
			impls[head] = body
		}
		if home == nil {
			if p.units && e.usesGenericUTF {
				add("", "crate::"+e.textModule+"::UtfUnit", "", func() {
					e.line("match self {")
					for _, variant := range []string{"U8", "U16", "U32"} {
						e.line("    Self::%s(v) => { %s }", variant, p.render("v", "nested"))
					}
					e.line("}")
				})
			}
			for _, ref := range []string{"&T", "&mut T"} {
				add("<T: "+trait+" + ?Sized>", ref, "", func() { e.line("%s", p.render("&**self", "nested")) })
			}
		}
		for t, method := range p.types {
			if truthHome(t) != home {
				continue
			}
			params, typ, bounds := "", "", ""
			switch v := t.(type) {
			case *ir.TypeParam:
				continue
			case *ir.Array:
				params = "<T: " + trait + ">"
				typ = "::std::vec::Vec<T>"
				if v.Len != nil {
					params, typ = "<T: "+trait+", const N: usize>", "[T; N]"
				} else {
					add(params, "[T]", "", func() { e.printContainer(p, v, "self", "nested", nil) })
					if e.usesBuffers {
						add(params, "::zrrt::buffer::Buffer<'_, T>", "", func() { e.printContainer(p, v, "self", "nested", nil) })
					}
				}
			case *ir.Optional:
				params, typ = "<T: "+trait+">", "::std::option::Option<T>"
			case *ir.Tuple:
				tuple := tupleTruthImpl(len(v.Elems))
				params, typ = tuple.params, tuple.typ
				var requirements []string
				for i := range v.Elems {
					requirements = append(requirements, fmt.Sprintf("T%d: %s", i, trait))
				}
				bounds = wherePrint(requirements)
			case *ir.Struct:
				if ir.IsCollection(v) {
					if v.Base == ir.HashMap {
						add("<K: "+trait+", V: "+trait+">", "::zrrt::collections::HashMap<K, V>", "", func() { e.printCollection(p, true) })
					} else {
						add("<T: "+trait+">", "::zrrt::collections::HashSet<T>", "", func() { e.printCollection(p, false) })
					}
					continue
				}
				if ir.IsCollectionView(v) {
					continue
				}
				st := structBase(v)
				params, typ = e.genericParams(st.TypeParams), e.rustType(st, false)
				if method == nil {
					var requirements []string
					for _, tp := range st.TypeParams {
						if !tp.Numeric {
							requirements = append(requirements, ident(tp.Name)+": "+trait)
						}
					}
					bounds = wherePrint(requirements)
				}
			case *ir.Union:
				typ = e.rustType(t, false)
				if storage := e.unionStorage[v]; storage != nil {
					var args, requirements []string
					for i, m := range v.Members {
						if m.Literal != nil {
							continue
						}
						name := fmt.Sprintf("T%d", i)
						args = append(args, name)
						requirements = append(requirements, name+": "+trait)
					}
					params = "<" + strings.Join(args, ", ") + ">"
					typ = e.declarationName(storage) + params
					bounds = wherePrint(requirements)
				}
			case *ir.TextUnitType:
				if v.Text == ir.Utf32 {
					continue
				}
				typ = e.truthImpl(t).typ
				if typ == "" {
					continue
				}
			default:
				typ = e.rustType(t, false)
				if t == ir.String {
					add("", "str", "", func() { e.printChars("self", false) })
				}
				if t == ir.UTF {
					add("", "crate::"+e.textModule+"::UtfView<'_>", "", func() { e.printChars("&self.text()", false) })
				}
			}
			add(params, typ, bounds, func() { e.printBody(p, t, method) })
		}
		var heads []string
		for head := range impls {
			heads = append(heads, head)
		}
		slices.Sort(heads)
		for _, head := range heads {
			e.line("%s {", head)
			e.ind++
			e.line("%s {", p.signature())
			e.ind++
			if p.wait {
				e.line("::std::boxed::Box::pin(async move {")
				e.ind++
			}
			impls[head]()
			if p.wait {
				e.ind--
				e.line("})")
			}
			e.ind--
			e.line("}")
			e.ind--
			e.line("}")
		}
	}
}

func wherePrint(bounds []string) string {
	if len(bounds) == 0 {
		return ""
	}
	return " where " + strings.Join(bounds, ", ")
}

func (p *printPlan) render(value, nested string) string {
	code := "crate::" + p.name + "::render(" + value + ", out, " + nested + ")"
	if p.wait {
		code += ".await"
	}
	return code + ";"
}

func (e *emitter) printMethod(method *ir.Func) string {
	code := "self." + e.funcName(method) + "()"
	if iface, ok := method.Owner.(*ir.Interface); ok {
		code = e.declarationName(iface) + "::" + e.funcName(method) + "(self)"
	}
	if ir.FuncWaits(method) {
		code += ".await"
	}
	if b := method.ReturnBorrow; b != nil && b.Mixed {
		code = e.mixedView(code, ir.String, natural, false)
	}
	return code
}

func (e *emitter) printBody(p *printPlan, t ir.Type, method *ir.Func) {
	if method != nil {
		e.line("out.push_str(&(%s));", e.printMethod(method))
		return
	}
	switch v := t.(type) {
	case *ir.Array, *ir.Tuple, *ir.Optional, *ir.Union:
		e.printContainer(p, t, "self", "nested", nil)
	case *ir.Struct:
		st := structBase(v)
		if len(st.Fields) == 0 {
			e.line("out.push_str(%s);", quote(st.Name+" {}"))
			return
		}
		e.line("out.push_str(%s);", quote(st.Name+" { "))
		for i, field := range st.Fields {
			prefix := ""
			if i != 0 {
				prefix = ", "
			}
			e.line("out.push_str(%s);", quote(prefix+field.Name+": "))
			e.line("%s", p.render("&"+e.fieldPlace("self", st, field, false), "true"))
		}
		e.line("out.push_str(\" }\");")
	default:
		switch t {
		case ir.Rune:
			e.printChars("self", true)
		case ir.String:
			e.printChars("self", false)
		case ir.Utf16, ir.Utf32:
			e.printChars("&crate::"+e.textModule+"::Source::text(self)", false)
		case ir.UTF:
			e.printChars("&self.as_utf().text()", false)
		default:
			e.line("::std::fmt::Write::write_fmt(out, format_args!(\"{}\", self)).unwrap();")
		}
	}
}

func (e *emitter) printChars(value string, runeValue bool) {
	if runeValue {
		e.line("if nested { crate::%s(out, ::std::iter::once(*self), '\\''); } else { out.push(*self); }", e.quoteText)
	} else {
		e.line("let s: &str = %s;", value)
		e.line("if nested { crate::%s(out, s.chars(), '\"'); } else { out.push_str(s); }", e.quoteText)
	}
}

const quoteBody = `    out.push(quote);
    for c in chars {
        match c {
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\0' => out.push_str("\\0"),
            '\\' => out.push_str("\\\\"),
            c if c == quote || quote == '"' && matches!(c, '{' | '}') => { out.push('\\'); out.push(c); }
            c if c.is_ascii_control() => ::std::fmt::Write::write_fmt(out, format_args!("\\x{:02x}", c as u32)).unwrap(),
            c => out.push(c),
        }
    }
    out.push(quote);
}`
