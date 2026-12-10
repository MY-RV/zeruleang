package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) resolveType(te *syntax.TypeExpr) ir.Type {
	if name, builtin := qualifiedType(te.Name); builtin {
		copy := *te
		copy.Name = name
		// Resolve type arguments in the caller's scope before bypassing short names.
		args := make([]*syntax.TypeExpr, len(te.Args))
		concrete := map[string]ir.Type{}
		for i, arg := range te.Args {
			key := "__zr_type_arg_" + string(rune('a'+i))
			concrete[key] = c.resolveType(arg)
			args[i] = &syntax.TypeExpr{Pos: arg.Pos, Name: key}
		}
		copy.Args = args
		global := *c
		global.scope = nil
		global.imports = nil
		global.funcs = nil
		global.constants = nil
		global.standardTypes = nil
		global.interfaces = nil
		global.aliases = nil
		global.enums = nil
		global.structs = nil
		global.typeParams = nil
		global.concreteTypes = concrete
		t := global.resolveType(&copy)
		c.errs = global.errs
		return t
	}

	if te.Name == "string" {
		c.errf(te.Pos, "usa text: string ya no existe")
		return ir.Invalid
	}
	if te.Name == "Array" && !c.userName("Array") {
		if len(te.Args) != 1 {
			c.errf(te.Pos, "Array pide un tipo: Array<T>")
			return ir.Invalid
		}
		copy := *te
		copy.Name = ""
		copy.Elem = te.Args[0]
		copy.Args = nil
		return c.resolveType(&copy)
	}
	if te.Ref != nil {
		return ir.RefOf(c.resolveType(te.Ref), false)
	}
	if te.Name == "void" && te.Mark == "" && !te.Optional {
		return ir.Void
	}
	if te.Function {
		c.validateVariadics(te.Params)
		var ps []*ir.Var
		for _, p := range te.Params {
			v := &ir.Var{Type: c.paramType(p.Type), Mode: p.Type.Mark, Variadic: p.Variadic, VariadicMode: p.Type.Mark}
			if p.Variadic {
				v.Mode = ""
				if p.Type.Mark == "&" {
					v.Mode = "&"
				}
			}
			normalizeVariadic(v)
			ps = append(ps, v)
		}
		t := ir.Type(ir.FunctionOf(ps, c.resolveType(te.Ret), te.Mark))
		if te.Optional {
			t = ir.OptionalOf(t)
		}
		return t
	}
	if len(te.Union) > 0 || te.Literal != nil {
		return c.unionType(te)
	}
	if te.Name == "Self" {
		if c.allowSelf {
			if te.Optional {
				return ir.OptionalOf(ir.Self)
			}
			return ir.Self
		}
		if c.fn != nil && c.fn.Owner != nil {
			t := selfType(c.fn.Owner)
			if te.Optional {
				return ir.OptionalOf(t)
			}
			return t
		}
		c.errf(te.Pos, "Self solo se usa en firmas de interfaces o métodos")
		return ir.Invalid
	}
	if i := c.interfaces[te.Name]; i != nil {
		if te.Optional {
			return ir.OptionalOf(i)
		}
		return i
	}
	if te.Group {
		if te.Mark != "" || te.Optional {
			c.errf(te.Pos, "un space no lleva marcas ni ?; marca sus campos")
		}
		return c.groupType(te)
	}
	if alias := c.aliases[te.Name]; alias != nil {
		t := alias.owner.resolveAlias(alias)
		if t.Kind() == ir.KGroup && (te.Mark != "" || te.Optional) {
			c.errf(te.Pos, "un space no lleva marcas ni ?; marca sus campos")
			return ir.Invalid
		}
		if te.Optional {
			return ir.OptionalOf(t)
		}
		return t
	}

	if len(te.Elems) > 0 {
		ts := make([]ir.Type, len(te.Elems))
		for i, e := range te.Elems {
			ts[i] = c.resolveType(e)
			if ts[i].Kind() == ir.KGroup {
				c.errf(e.Pos, "un space solo se devuelve como space; desarma sus campos")
				ts[i] = ir.Invalid
			}
		}
		if te.Optional {
			return ir.OptionalOf(ir.TupleOf(ts...))
		}
		return ir.TupleOf(ts...)
	}
	if te.Mark != "" {
		c.errf(te.Pos, "todavía no: %s en tipos (préstamo exclusivo / valor)", te.Mark)
		return ir.Invalid
	}
	var t ir.Type
	if te.Elem != nil {
		elem := c.resolveType(te.Elem)
		if elem == ir.Invalid {
			return ir.Invalid
		}
		if elem.Kind() == ir.KGroup {
			c.errf(te.Pos, "un space no se guarda en arrays; usa un struct")
			return ir.Invalid
		}
		t = ir.ArrayOf(elem)
	} else if concrete := c.concreteTypes[te.Name]; concrete != nil {
		t = concrete
	} else if p := c.typeParams[te.Name]; p != nil {
		t = p
	} else if te.Name == "Self" && c.fn != nil && c.fn.Owner != nil {
		t = selfType(c.fn.Owner)
	} else if flavor := c.standardType(te.Name); flavor != "" {
		if flavor == "Duration" || flavor == "Instant" || flavor == "CancelToken" {
			if len(te.Args) != 0 {
				c.errf(te.Pos, "%s no recibe argumentos de tipo", te.Name)
			}
			switch flavor {
			case "Duration":
				t = ir.Duration
			case "Instant":
				t = ir.Instant
			default:
				t = ir.SyncOf(flavor, ir.Void)
			}
		} else {
			if len(te.Args) != 1 {
				c.errf(te.Pos, "%s pide un tipo: %s<T>", te.Name, te.Name)
				return ir.Invalid
			}
			elem := c.resolveType(te.Args[0])
			if elem == ir.Void || elem == ir.Never || elem.Kind() == ir.KGroup {
				c.errf(te.Pos, "%s necesita un tipo de valor para sus elementos", te.Name)
			}
			if flavor == "Topic" && !ir.IsCloneable(elem) {
				c.errf(te.Pos, "Topic necesita elementos que se puedan clonar para todos los suscritos; usa un tipo sin funciones ni Yield")
			}
			t = ir.SyncOf(flavor, elem)
		}
	} else if te.Name == "Async" && !c.userName("Async") {
		if len(te.Args) != 1 {
			c.errf(te.Pos, "Async pide un tipo: Async<T>")
			return ir.Invalid
		}
		t = ir.AsyncOf(c.resolveType(te.Args[0]))
	} else if (te.Name == "Iterator" || te.Name == "Iterable") && !c.userName(te.Name) {
		if len(te.Args) != 1 {
			c.errf(te.Pos, "%s pide un tipo: %s<T>", te.Name, te.Name)
			return ir.Invalid
		}
		t = ir.IteratorOf(c.resolveType(te.Args[0]), te.Name == "Iterable")
	} else if en := c.enums[te.Name]; en != nil {
		t = en
	} else if st := c.structs[te.Name]; st != nil {
		t = st
		if len(st.TypeParams) > 0 {
			args := []ir.Type{}
			for _, a := range te.Args {
				args = append(args, c.resolveType(a))
			}
			if len(args) == 0 {
				for _, p := range st.TypeParams {
					if c.typeParams[p.Name] != p {
						c.errf(te.Pos, "%s necesita argumentos de tipo; usa %s<T>", st.Name, st.Name)
						return ir.Invalid
					}
					args = append(args, p)
				}
			}
			if len(args) != len(st.TypeParams) {
				c.errf(te.Pos, "%s pide %d tipos, recibió %d", st.Name, len(st.TypeParams), len(args))
				return ir.Invalid
			}
			c.checkConstraints(st.TypeParams, args, te.Pos)
			t = ir.Instantiate(st, args)
		} else if len(te.Args) > 0 {
			c.errf(te.Pos, "%s no es genérico; quita <…>", st.Name)
		}
	} else {
		var ok bool
		t, ok = ir.Lookup(te.Name)
		if !ok {
			c.errf(te.Pos, "tipo desconocido %s", te.Name)
			return ir.Invalid
		}
	}
	if len(te.Args) > 0 {
		switch t.(type) {
		case *ir.Struct, *ir.Iterator, *ir.Async, *ir.Sync:
		default:
			c.errf(te.Pos, "%s no recibe argumentos de tipo; quita <…>", te.Name)
		}
	}
	if te.Optional && t.Kind() == ir.KGroup {
		c.errf(te.Pos, "un space no puede ser opcional; usa un struct")
		return ir.Invalid
	}
	if te.Optional {
		return ir.OptionalOf(t)
	}
	return t
}
func (c *checker) paramType(te *syntax.TypeExpr) ir.Type {
	if te.Function {
		return c.resolveType(te)
	}
	plain := *te
	plain.Mark = ""
	return c.resolveType(&plain)
}

func (c *checker) resolveAlias(a *groupAlias) ir.Type {
	if a.decl.Shape != nil {
		return a.decl.Shape
	}
	name := a.decl.Name
	if c.aliasActive[name] {
		c.errf(a.syntax.Pos, "forma de space circular: %s", name)
		return ir.Invalid
	}
	c.aliasActive[name] = true
	t := c.resolveType(a.syntax)
	delete(c.aliasActive, name)
	a.decl.Shape = t
	return t
}
