package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// Solo se derivan las operaciones que exige el programa. Un [clone]
// propio o un destructor no cambian qué campos forman la clave.
func (e *scanState) compareParts(t ir.Type, hash bool) {
	if e.comparisons == nil {
		e.comparisons = map[ir.Type]bool{}
	}
	if prev, seen := e.comparisons[t]; seen && (prev || !hash) {
		return
	}
	e.comparisons[t] = hash
	switch t := t.(type) {
	case *ir.Tuple:
		for _, a := range t.Elems {
			e.compareParts(a, hash)
		}
	case *ir.Optional:
		e.compareParts(t.Elem, hash)
	case *ir.Array:
		e.compareParts(t.Elem, hash)
	case *ir.Union:
		for _, m := range t.Members {
			if m.Literal == nil {
				e.compareParts(m.Type, hash)
			}
		}
	case *ir.Struct:
		if ir.IsCollection(t) {
			e.compareParts(t.Args[0], true)
			if len(t.Args) > 1 {
				e.compareParts(t.Args[1], false)
			}
			return
		}
		st := structBase(t)
		if ir.IsHandleType(t) || st.Protocols["[==]"] != nil {
			return
		}
		e.comparisons[st] = hash || e.comparisons[st]
		for _, f := range t.Fields {
			e.compareParts(f.Type, hash)
		}
	}
}

func (e *emitter) collectionType(st *ir.Struct) string {
	if st.Base == ir.Filtered {
		return "::std::vec::Vec<&" + e.rustType(st.Args[0], false) + ">"
	}
	name := st.Name
	if ir.IsCollectionView(st) {
		name = "HashMap"
	}
	var ts []string
	for _, arg := range st.Args {
		ts = append(ts, e.rustType(arg, false))
	}
	for _, arg := range st.TypeParams {
		ts = append(ts, ident(arg.Name))
	}
	return "::zrrt::collections::" + name + "<" + strings.Join(ts, ", ") + ">"
}

// La consulta recibe la vista, incluso si la clave almacenada es un
// String o un Vec. Explicitar Q evita inferir &&T para una clave prestada.
func (e *emitter) lookupKey(x ir.Expr) (string, string) {
	t := x.Type()
	typ := e.rustType(t, false)
	switch t {
	case ir.String:
		typ = "str"
	case ir.Utf16, ir.Utf32:
		typ = wideTextUnits(t)
	}
	if a, ok := t.(*ir.Array); ok && a.Len == nil {
		typ = "[" + e.rustType(a.Elem, false) + "]"
	}
	arg := e.argument(x, &ir.Var{Type: t})
	if ir.IsCopy(t) && t.Kind() != ir.KStruct {
		arg = "&(" + arg + ")"
	}
	return "::<" + typ + ">", arg
}

func (e *emitter) collectionCall(x *ir.Call, c ctx) string {
	name := x.Func.Name
	switch name {
	case "keys", "values":
		return e.argument(x.Receiver, x.Func.Receiver)
	case "trySet":
		name = "try_set"
	case "tryAdd":
		name = "try_add"
	case "getOrSet":
		name = "get_or_set"
	}
	if x.Func.Associated {
		return rustCtor(e.rustType(x.Type(), false)) + "::new()"
	}
	var args []string
	for i, arg := range x.Args {
		p := x.Func.Params[i]
		if p.Mode == "" {
			ty, value := e.lookupKey(arg)
			name += ty
			args = append(args, value)
		} else {
			args = append(args, e.argument(arg, p))
		}
	}
	var receiver string
	if x.Func.Receiver.Mode == "&" {
		receiver = e.place(x.Receiver)
	} else {
		receiver = e.postfixBase(x.Receiver)
	}
	code := "(" + receiver + ")." + name + "(" + strings.Join(args, ", ") + ")"
	if x.Func.ReturnBorrow == nil && x.Type().Kind() == ir.KResult {
		code += ".map_err(|msg| " + e.basicError(e.stringType+"::from(msg)") + ")"
	}
	return e.callResult(x, c, code, nil, false)
}

func projection(t ir.Type) string {
	if s, ok := t.(*ir.Struct); ok {
		switch s.Base {
		case ir.MapKeys:
			return ".keys()"
		case ir.MapValues:
			return ".values()"
		case ir.Filtered:
			return ".iter().copied()"
		}
	}
	return ".iter()"
}

func (e *emitter) printCollection(p *printPlan, m bool) {
	e.line("out.push('{');")
	e.line("for (i, item) in self.iter().enumerate() {")
	e.ind++
	e.line("if i != 0 { out.push_str(\", \"); }")
	if m {
		e.line("%s", p.render("&item.0", "true"))
		e.line("out.push_str(\": \");")
		e.line("%s", p.render("&item.1", "true"))
	} else {
		e.line("%s", p.render("item", "true"))
	}
	e.ind--
	e.line("}")
	e.line("out.push('}');")
}
