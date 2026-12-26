package check

import (
	"strconv"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) resolveType(te *syntax.TypeExpr) ir.Type {
	return c.resolveTypeAt(te, false)
}

func (c *checker) resolveTypeAt(te *syntax.TypeExpr, behindPointer bool) ir.Type {
	if te.RustPath != "" {
		st := c.rustTypes[te.RustPath]
		if st == nil {
			st = &ir.Struct{Name: te.RustPath, RustPath: te.RustPath, Vis: "pub", Module: c.module}
			c.rustTypes[te.RustPath] = st
		}
		if te.Optional {
			return ir.OptionalOf(st)
		}
		return st
	}
	if name, builtin := qualifiedType(te.Name); builtin {
		copy := *te
		copy.Name = name
		// Resolve type arguments in the caller's scope before bypassing short names.
		args := make([]*syntax.TypeExpr, len(te.Args))
		concrete := map[string]ir.Type{}
		for i, arg := range te.Args {
			key := "__zr_type_arg_" + string(rune('a'+i))
			if name == "RefLock" || name == "MustLock" {
				concrete[key] = c.valueTypeArg(arg)
			} else {
				concrete[key] = c.resolveType(arg)
			}
			args[i] = &syntax.TypeExpr{Pos: arg.Pos, Name: key}
		}
		copy.Args = args
		global := *c
		global.scope = nil
		global.imports = nil
		global.funcs = nil
		global.constants = nil
		global.interfaces = nil
		global.aliases = nil
		global.enums = nil
		global.structs = nil
		global.timeImports = nil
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
	if te.Name == "error" {
		if te.Optional {
			c.errf(te.Pos, "usa Error?: el tipo error ya no existe")
		} else {
			c.errf(te.Pos, "usa Error: el tipo error ya no existe")
		}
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
	if te.Pointer != nil {
		var p ir.Type
		if name, _ := qualifiedType(te.Pointer.Name); name == "LockToken" && len(te.Pointer.Args) == 0 && te.Pointer.Mark == "" {
			p = ir.LockToken
		} else {
			p = ir.PointerOf(c.resolveTypeAt(te.Pointer, true))
		}
		if te.Optional {
			return ir.OptionalOf(p)
		}
		return p
	}
	if te.Name == "void" {
		if te.Mark == "" && !te.Optional {
			return ir.Void
		}
		c.errf(te.Pos, "void no lleva marca ni ?: no hay ningún valor que prestar, entregar o dejar en nil")
		return ir.Invalid
	}
	if te.Function {
		c.validateVariadics(te.Params)
		var ps []*ir.Var
		for _, p := range te.Params {
			pt := c.paramType(p.Type)
			v := &ir.Var{Type: pt, Mode: parameterMode(pt, p.Type.Mark)}
			if p.Variadic {
				v.Variadic, v.VariadicMode = true, p.Type.Mark
				v.Mode = ""
				if p.Type.Mark == "&" {
					v.Mode = "&"
				}
			}
			normalizeVariadic(v)
			ps = append(ps, v)
		}
		t := ir.Type(c.functionType(ps, te.Ret, te.Mark))
		if te.Optional {
			t = ir.OptionalOf(t)
		}
		return t
	}
	if len(te.Union) > 0 || te.Literal != nil {
		t := c.unionType(te)
		if te.Optional && t != ir.Invalid {
			return ir.OptionalOf(t)
		}
		return t
	}
	if te.Name == "Integer" {
		if len(te.Args) != 0 {
			c.errf(te.Pos, "%s no recibe tipos", te.Name)
			return ir.Invalid
		}
		var parts []*syntax.TypeExpr
		for _, t := range c.integerList.Members {
			parts = append(parts, &syntax.TypeExpr{Pos: te.Pos, Name: t.String()})
		}
		t := c.unionType(&syntax.TypeExpr{Pos: te.Pos, Union: parts})
		if te.Optional {
			return ir.OptionalOf(t)
		}
		return t
	}
	if i := c.interfaces[te.Name]; i != nil {
		t := c.interfaceType(i, te)
		if te.Optional && t != ir.Invalid {
			return ir.OptionalOf(t)
		}
		return t
	}
	if te.Group {
		if te.Mark != "" || te.Optional {
			c.errf(te.Pos, "un space no lleva marcas ni ?; marca sus campos")
		}
		return c.groupType(te)
	}
	if alias := c.aliases[te.Name]; alias != nil {
		t := alias.owner.resolveAlias(alias)
		if st, ok := t.(*ir.Struct); ok && st.COpaque && !behindPointer {
			c.errf(te.Pos, "%s es opaco en C; úsalo solo detrás de @", te.Name)
			return ir.Invalid
		}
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
		}
		if te.Optional {
			return ir.OptionalOf(ir.TupleOf(ts...))
		}
		return ir.TupleOf(ts...)
	}
	if te.Mark != "" {
		c.errf(te.Pos, "la marca %s describe el acceso en parámetros, receptores y retornos; escribe el tipo sin la marca aquí", te.Mark)
		return ir.Invalid
	}
	var t ir.Type
	if te.Elem != nil {
		elem := c.resolveType(te.Elem)
		if elem == ir.Invalid {
			return ir.Invalid
		}
		if containsStoredGroup(elem) {
			c.errf(te.Pos, "un space no se guarda en arrays; usa un struct")
			return ir.Invalid
		}
		t = ir.ArrayOf(elem)
		if te.Len != nil {
			length := c.arrayLength(te.Len)
			if length == ir.Invalid {
				return ir.Invalid
			}
			t = ir.FixedArrayOf(elem, length)
		}
	} else if concrete := c.concreteTypes[te.Name]; concrete != nil {
		t = concrete
	} else if p := c.typeParams[te.Name]; p != nil {
		t = p
	} else if te.Name == "Lockeable" || te.Name == "MustLock" {
		t = c.lockContract(te)
	} else if te.Name == "ActiveLock" || te.Name == "LockOptions" {
		t = ir.ActiveLock
		if te.Name == "LockOptions" {
			t = ir.LockOptionsType
		}
	} else if te.Name == "Lock" || te.Name == "LockKey" {
		t = ir.LockType
		if te.Name == "LockKey" {
			t = ir.LockKey
		}
	} else if te.Name == "UTF" {
		t = ir.UTF
	} else if te.Name == "Error" {
		t = c.errorType
	} else if te.Name == "Yield" {
		if len(te.Args) != 1 {
			c.errf(te.Pos, "Yield pide un tipo: Yield<T>")
			return ir.Invalid
		}
		elem := c.resolveType(te.Args[0])
		if elem == ir.Void || elem == ir.Never || elem.Kind() == ir.KGroup {
			c.errf(te.Pos, "Yield necesita un tipo de valor para sus elementos")
		}
		t = ir.YieldOf(elem)
	} else if te.Name == "Result" && !c.userName("Result") {
		if len(te.Args) < 1 || len(te.Args) > 2 {
			c.errf(te.Pos, "Result pide Result<T> o Result<T, Error>")
			return ir.Invalid
		}
		if len(te.Args) == 2 {
			failure := c.resolveType(te.Args[1])
			if failure == ir.Invalid {
				return ir.Invalid
			}
			if failure != c.errorType {
				c.errf(te.Args[1].Pos, "el segundo tipo de Result debe ser Error; usa Result<T>")
				return ir.Invalid
			}
		}
		t = ir.ResultOf(c.resolveType(te.Args[0]))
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
	} else if native := c.timeImports[te.Name]; native != nil {
		t = native
	} else if en := c.enums[te.Name]; en != nil {
		c.useAsmEnum(en)
		t = en
	} else if st := c.namedStruct(te.Name); st != nil {
		t = st
		if len(st.TypeParams) > 0 {
			args := []ir.Type{}
			for _, a := range te.Args {
				args = append(args, c.valueTypeArg(a))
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
			if ir.IsHandleType(st) && st.Name != "RefLock" && ir.ContainsExclusive(args[0]) {
				c.errf(te.Pos, "%s necesita un valor propio; el permiso de escritura se declara en RefLock<&T>", st.Name)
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
	if st, ok := t.(*ir.Struct); ok && st.COpaque && !behindPointer {
		c.errf(te.Pos, "%s es opaco en C; úsalo solo detrás de @", te.Name)
		return ir.Invalid
	}
	if isArrayLength(t) {
		c.errf(te.Pos, "%s es un parámetro de largo; úsalo en T[%s]", te.Name, te.Name)
		return ir.Invalid
	}
	if len(te.Args) > 0 && te.Name != "MustLock" {
		switch t.(type) {
		case *ir.Struct, *ir.Iterator, *ir.Async, *ir.Yield, *ir.Result:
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

func isArrayLength(t ir.Type) bool {
	switch t := t.(type) {
	case ir.ArrayLength:
		return true
	case *ir.TypeParam:
		return t.Numeric
	}
	return false
}

func (c *checker) arrayLength(x syntax.Expr) ir.Type {
	switch x := x.(type) {
	case *syntax.IntLit:
		if x.Suffix != "" {
			t, _ := ir.Lookup(x.Suffix)
			if t == nil || !ir.IsInt(t) {
				c.errf(x.Pos, "el largo del array fijo necesita un entero")
				return ir.Invalid
			}
			if c.intLit(x.Pos, x.Text, x.Suffix, false, ir.Usize).Type() == ir.Invalid {
				return ir.Invalid
			}
		}
		n, err := strconv.ParseUint(strings.ReplaceAll(x.Text, "_", ""), 10, 64)
		if err == nil {
			return ir.ArrayLength(n)
		}
		c.errf(x.Pos, "el largo del array fijo debe caber en usize")
	case *syntax.Ident:
		if t := c.concreteTypes[x.Name]; isArrayLength(t) {
			return t
		}
		if t := c.typeParams[x.Name]; t != nil && t.Numeric {
			return t
		}
		c.errf(x.Pos, "%s no es un parámetro de largo; usa un entero o decláralo en la firma", x.Name)
	default:
		c.errf(x.ExprPos(), "el largo de un array fijo necesita un entero no negativo o un parámetro de largo")
	}
	return ir.Invalid
}

func parameterMode(t ir.Type, mark string) string {
	if mark == "" && (ir.IsFixedArray(t) || ir.IsTime(t) || t.Kind() == ir.KPointer) {
		return "*"
	}
	return mark
}

func containsStoredGroup(t ir.Type) bool {
	switch t := t.(type) {
	case *ir.Group:
		return true
	case *ir.Optional:
		return containsStoredGroup(t.Elem)
	case *ir.Result:
		return containsStoredGroup(t.Elem)
	case *ir.Tuple:
		for _, elem := range t.Elems {
			if containsStoredGroup(elem) {
				return true
			}
		}
	}
	return false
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
	t := c.resolveTypeAt(a.syntax, strings.HasPrefix(c.module.Path, "c:"))
	delete(c.aliasActive, name)
	a.decl.Shape = t
	return t
}

func (c *checker) functionType(params []*ir.Var, ret *syntax.TypeExpr, mode string) *ir.Function {
	if c.borrowedResultType(ret) {
		return ir.FunctionWithResult(params, c.paramType(ret), mode, true)
	}
	t := c.resolveType(ret)
	return ir.FunctionWithResult(params, t, mode, implicitViewType(t))
}
