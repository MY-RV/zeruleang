package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

type variadicReferenceKey struct {
	origin *ir.Func
	args   *ir.Tuple
}

type variadicReference struct {
	fn    *ir.Func
	decl  *syntax.FuncDecl
	owner *checker
	types map[string]ir.Type
}

type variadicReferences struct {
	decls   map[*ir.Func]*syntax.FuncDecl
	owners  map[*ir.Module]*checker
	cache   map[variadicReferenceKey]*ir.Func
	helpers []*variadicReference
}

// A function value uses the same slice ABI as an ordinary arrow. Recheck its
// source with substituted types instead of allocating an adapter slice.
func (c *checker) concreteFunctionReference(fn *ir.Func) *ir.Func {
	needsHelper := needsConcreteCallableArgs(fn.TypeArgs)
	for _, p := range fn.Params {
		needsHelper = needsHelper || p.VariadicGeneric && p.VariadicMode != "*"
	}
	for _, borrow := range []*ir.BorrowResult{fn.ReturnBorrow, fn.CursorBorrow} {
		if borrow == nil {
			continue
		}
		for _, source := range borrow.Sources {
			if source >= 0 && fn.Params[source].Generic && fn.Params[source].Type.Kind() != ir.KTypeParam {
				needsHelper = true
			}
		}
	}
	if !needsHelper {
		return fn
	}
	return c.concreteFunction(fn)
}

// La firma genérica en Rust pide Clone. No lo implementan los callbacks borrados,
// las direcciones, los préstamos exclusivos, las reservas de mem.create y
// mem.uninit, los cursores Yield ni los atómicos.
func needsConcreteCallableArgs(args []ir.Type) bool {
	for _, arg := range args {
		if ir.ContainsOwned(arg, func(t ir.Type) bool {
			if i, ok := t.(*ir.Interface); ok && ir.IsMemoryInterface(i) {
				return true
			}
			return t.Kind() == ir.KFunction || t.Kind() == ir.KYield || t.Kind() == ir.KPointer || t.Kind() == ir.KOwner || t.Kind() == ir.KUninit || t.Kind() == ir.KExclusive || ir.IsAtomic(t)
		}) {
			return true
		}
	}
	return false
}

func (c *checker) concreteFunction(fn *ir.Func) *ir.Func {
	if fn.Origin == nil || len(fn.TypeArgs) == 0 {
		return fn
	}
	refs := c.variadicRefs
	key := variadicReferenceKey{fn.Origin, ir.TupleOf(fn.TypeArgs...)}
	if helper := refs.cache[key]; helper != nil {
		return c.variadicReferenceTarget(helper)
	}
	decl, owner := refs.decls[fn.Origin], refs.owners[fn.Module]
	if decl == nil || owner == nil {
		return fn
	}
	helper := *fn
	helper.Ret = ir.ProjectedType(fn.Ret)
	name := "concrete"
	for _, param := range fn.Params {
		if param.VariadicGeneric {
			name = "variadic_ref"
			break
		}
	}
	helper.Name, helper.Vis, helper.Concrete = owner.freshName(name), "itn", true
	helper.Origin, helper.TypeArgs, helper.TypeParams = nil, nil, nil
	helper.TypeParams = freeTypeParams(fn.TypeArgs)
	helper.Params = nil
	for _, p := range fn.Params {
		q := *p
		_, q.Generic = q.Type.(*ir.TypeParam)
		// Preserve the boxed callable layout of the substituted type argument.
		q.Generic = q.Generic || p.Generic && q.Type.Kind() == ir.KFunction
		q.VariadicGeneric, q.CallbackPattern = false, nil
		normalizeVariadic(&q)
		helper.Params = append(helper.Params, &q)
	}
	index := 0
	for _, slot := range c.slots[fn] {
		copy := slot
		copy.vars = nil
		for range slot.vars {
			copy.vars = append(copy.vars, helper.Params[index])
			index++
		}
		c.slots[&helper] = append(c.slots[&helper], copy)
	}
	types := map[string]ir.Type{}
	for i, p := range fn.Origin.TypeParams {
		if i < len(fn.TypeArgs) {
			types[p.Name] = fn.TypeArgs[i]
		}
	}
	refs.cache[key] = &helper
	refs.helpers = append(refs.helpers, &variadicReference{&helper, decl, owner, types})
	return c.variadicReferenceTarget(&helper)
}

func (c *checker) variadicReferenceTarget(helper *ir.Func) *ir.Func {
	if len(helper.TypeParams) == 0 {
		return helper
	}
	identity := map[*ir.TypeParam]ir.Type{}
	for _, p := range helper.TypeParams {
		identity[p] = p
	}
	return c.specialize(helper, identity)
}

func freeTypeParams(types []ir.Type) []*ir.TypeParam {
	var out []*ir.TypeParam
	seen := map[ir.Type]bool{}
	var visit func(ir.Type)
	visit = func(t ir.Type) {
		if t == nil || seen[t] {
			return
		}
		seen[t] = true
		switch t := t.(type) {
		case *ir.Exclusive:
			visit(t.Elem)
		case *ir.TypeParam:
			out = append(out, t)
			for _, constraint := range t.Constraints {
				visit(constraint.Elem)
			}
		case *ir.Array:
			visit(t.Elem)
			visit(t.Len)
		case *ir.Optional:
			visit(t.Elem)
		case *ir.Uninit:
			visit(t.Elem)
		case *ir.Owner:
			visit(t.Elem)
		case *ir.Pointer:
			visit(t.Elem)
		case *ir.Async:
			visit(t.Elem)
		case *ir.Result:
			visit(t.Elem)
		case *ir.Yield:
			visit(t.Elem)
		case *ir.Iterator:
			visit(t.Elem)
		case *ir.TextUnitType:
			visit(t.Text)
		case *ir.Tuple:
			for _, elem := range t.Elems {
				visit(elem)
			}
		case *ir.Group:
			for _, elem := range t.Types {
				visit(elem)
			}
		case *ir.Interface:
			for _, arg := range t.Args {
				visit(arg)
			}
		case *ir.Struct:
			for _, arg := range t.Args {
				visit(arg)
			}
		case *ir.Union:
			for _, member := range t.Members {
				visit(member.Type)
			}
		case *ir.Function:
			for _, p := range t.Params {
				visit(p.Type)
			}
			visit(t.Ret)
		}
	}
	for _, t := range types {
		visit(t)
	}
	return out
}

func (c *checker) makeTypeParams(ds []*syntax.TypeParam) []*ir.TypeParam {
	if c.typeParams == nil {
		c.typeParams = map[string]*ir.TypeParam{}
	}
	var out []*ir.TypeParam
	for _, d := range ds {
		if _, primitive := ir.Lookup(d.Name); primitive || prelude[d.Name] || d.Name == "this" {
			c.errf(d.Pos, "%s está reservado; usa otro parámetro de tipo", d.Name)
		}
		if c.typeParams[d.Name] != nil {
			c.errf(d.Pos, "tipo %s repetido; usa otro nombre", d.Name)
		}
		p := &ir.TypeParam{Name: d.Name}
		c.typeParams[d.Name] = p
		out = append(out, p)
		if c.editor != nil {
			c.editor.declaration(d.Pos, d.Name, p)
		}
	}
	context := map[string]*ir.TypeParam{}
	for n, p := range c.typeParams {
		context[n] = p
	}
	c.pendingBounds = append(c.pendingBounds, typeBounds{out, ds, context})
	return out
}

func (c *checker) makeFunctionTypeParams(d *syntax.FuncDecl) []*ir.TypeParam {
	params := c.makeTypeParams(d.TypeParams)
	if len(params) == 0 {
		return params
	}
	lengths := map[string]bool{}
	var visit func(*syntax.TypeExpr)
	visit = func(t *syntax.TypeExpr) {
		if t == nil {
			return
		}
		if n, ok := t.Len.(*syntax.Ident); ok {
			lengths[n.Name] = true
		}
		visit(t.Elem)
		visit(t.Pointer)
		visit(t.Ret)
		for _, types := range [][]*syntax.TypeExpr{t.Args, t.Union, t.Elems} {
			for _, item := range types {
				visit(item)
			}
		}
		for _, p := range t.Params {
			visit(p.Type)
		}
		for _, f := range t.Fields {
			visit(f.Type)
		}
	}
	for _, p := range d.Params {
		visit(p.Type)
	}
	visit(d.Ret)
	for i, p := range params {
		p.Numeric = lengths[p.Name]
		if p.Numeric && len(d.TypeParams[i].Constraints) != 0 {
			c.errf(d.TypeParams[i].Pos, "%s es un parámetro de largo; quita sus restricciones de tipo", p.Name)
		}
	}
	return params
}

type typeBounds struct {
	ps      []*ir.TypeParam
	ds      []*syntax.TypeParam
	context map[string]*ir.TypeParam
}

func (c *checker) resolveBounds() {
	pending := c.pendingBounds
	c.pendingBounds = nil
	prior := c.typeParams
	defer func() { c.typeParams = prior }()
	for _, item := range pending {
		c.typeParams = item.context
		for i, d := range item.ds {
			if item.ps[i].Numeric {
				continue
			}
			for _, bound := range d.Constraints {
				name := bound.Name
				b := ir.Constraint{Name: name}
				iface := c.interfaces[name]
				if name == "Error" {
					iface = c.errorType
				}
				if native := c.importedName(name); native == "MustLock" || native == "Lockeable" {
					b.Name = native
					b.Interface, _ = c.lockContract(bound).(*ir.Interface)
					if b.Interface == nil {
						continue
					}
				} else if iface != nil {
					b.Interface, _ = c.interfaceType(iface, bound).(*ir.Interface)
					if b.Interface == nil {
						continue
					}
				} else if name == "Integer" || c.aliases[name] != nil {
					b.List = c.resolveTypeList(name)
					if b.List == nil {
						c.errf(bound.Pos, "%s no es una lista de tipos; usa type %s = A | B sin literales", bound.Name, name)
						continue
					}
					if len(bound.Args) > 0 {
						c.errf(bound.Pos, "%s no recibe tipos", bound.Name)
					}
				} else {
					switch name {
					case "Utf":
						c.errf(bound.Pos, "usa UTF: la interfaz común se escribe en mayúsculas")
						continue
					case "UTF", "Ordered", "Equatable", "Hashable", "Textable":
						if len(bound.Args) > 0 {
							c.errf(bound.Pos, "%s no recibe tipos", bound.Name)
						}
					case "Iterator", "Iterable":
						if len(bound.Args) != 1 {
							c.errf(bound.Pos, "%s necesita <T>", bound.Name)
						} else {
							b.Elem = c.resolveType(bound.Args[0])
						}
					default:
						if c.nameHint(bound.Pos, name) {
							continue
						}
						c.errf(bound.Pos, "restricción genérica %s desconocida; declara o importa la interfaz o la lista de tipos", bound.Name)
					}
				}
				item.ps[i].Constraints = append(item.ps[i].Constraints, b)
			}
		}
	}
}

func (c *checker) resolveTypeList(name string) *ir.TypeList {
	if name == "Integer" {
		return c.integerList
	}
	a := c.aliases[name]
	prior := a.owner.typeParams
	a.owner.typeParams = nil
	t := a.owner.resolveAlias(a)
	a.owner.typeParams = prior
	u, ok := t.(*ir.Union)
	if !ok {
		return nil
	}
	if u.TypeList != nil {
		return u.TypeList
	}
	list := &ir.TypeList{Name: a.decl.Name, Module: u.Module}
	for _, member := range u.Members {
		if member.Literal != nil {
			return nil
		}
		list.Members = append(list.Members, member.Type)
	}
	u.TypeList = list
	return list
}

func (c *checker) functionTypes(fn *ir.Func) map[string]*ir.TypeParam {
	ps := map[string]*ir.TypeParam{}
	for _, p := range fn.ReceiverParams {
		ps[p.Name] = p
	}
	if st, ok := fn.Owner.(*ir.Struct); ok && !fn.ConditionalReceiver {
		if st.Base != nil {
			st = st.Base
		}
		for _, p := range st.TypeParams {
			ps[p.Name] = p
		}
	}
	for _, p := range fn.TypeParams {
		ps[p.Name] = p
	}
	return ps
}

type constraintCheck struct {
	ps   []*ir.TypeParam
	args []ir.Type
	pos  syntax.Pos
}

func (c *checker) checkConstraints(ps []*ir.TypeParam, args []ir.Type, p syntax.Pos) {
	c.checkTypeArgs(ps, args, p, false)
}

// Una función libre con cuerpo se vuelve a revisar con los tipos concretos.
// Así las entregas de Yield no requieren Clone y las copias fallan en su uso.
func (c *checker) checkCallConstraints(fn *ir.Func, args []ir.Type, p syntax.Pos) bool {
	concrete := fn.Owner == nil && fn.Bridge == nil && c.variadicRefs != nil && c.variadicRefs.decls[fn] != nil
	return c.checkTypeArgs(fn.TypeParams, args, p, concrete)
}

func (c *checker) checkTypeArgs(ps []*ir.TypeParam, args []ir.Type, p syntax.Pos, concrete bool) (specialize bool) {
	if c.headers {
		c.pending = append(c.pending, constraintCheck{ps: ps, args: args, pos: p})
		return
	}
	sub := map[*ir.TypeParam]ir.Type{}
	for i, tp := range ps {
		if i < len(args) {
			sub[tp] = args[i]
		}
	}
	for i, tp := range ps {
		if i >= len(args) {
			break
		}
		t := args[i]
		if tp == ir.Atomic.TypeParams[0] && t != ir.Invalid && t != ir.Bool && t.Kind() != ir.KPointer && !c.integerList.Admits(t) {
			c.errf(p, "Atomic no admite %s; usa bool, un entero de 8 a 64 bits, usize, isize o @T", t)
			continue
		}
		// El mapa guarda V por movimiento. Solo clone necesita poder copiarlo.
		if tp == ir.HashMap.TypeParams[1] {
			continue
		}
		c.syncClone(t, p)
		if !concrete && !ir.IsCloneable(t) && containsOwnedYield(t) {
			c.errf(p, "este genérico exige copias y Yield no se puede clonar; recibe *Yield<T> o usa una función libre que lo mueva")
			continue
		}
		if t == ir.Invalid {
			continue
		}
		if tp.Numeric {
			if !isArrayLength(t) {
				c.errf(p, "%s necesita un largo entero, llegó %s", tp.Name, t)
			}
			continue
		}
		for _, b := range tp.Constraints {
			if b.List != nil {
				if !b.List.Admits(t) {
					c.errf(p, "%s no cumple %s; usa un tipo de la lista", t, b.Name)
				}
				continue
			}
			if b.Name == "Hashable" {
				if why := c.collectionIssue(t, true, p); why != "" {
					c.errf(p, "%s no puede ser clave: %s", t, why)
				}
				continue
			}
			if b.Name == "Iterator" && compilerSequence(t) {
				c.errf(p, "%s no cumple Iterator: %s", t, iteratorMissingEndValue)
				continue
			}
			if b.Interface != nil {
				c.conforms(t, ir.Substitute(b.Interface, sub).(*ir.Interface), p, true)
				continue
			}
			if b.Name == "Textable" {
				format, why := c.textFormat(t, p, true)
				if why != "" {
					c.errf(p, "%s no cumple Textable: %s; define un método [text]", t, why)
				} else {
					c.recordTextable(tp, t, format)
				}
				continue
			}
			if t.Kind() == ir.KInterface && !(t == ir.UTF && b.Name == "UTF") {
				if b.Name == "Ordered" || b.Name == "Equatable" {
					c.errf(p, "la interfaz dinámica %s no cumple %s: sus valores pueden tener tipos concretos distintos; pasa el tipo concreto o usa una función de comparación", t, b.Name)
				} else {
					c.errf(p, "la interfaz dinámica %s no cumple %s; pasa el tipo concreto", t, b.Name)
				}
				continue
			}
			ok := false
			if other, yes := t.(*ir.TypeParam); yes {
				ok = other.Has(b.Name)
				if b.Elem != nil {
					ok = false
					for _, bound := range other.Constraints {
						if bound.Name == b.Name && bound.Elem == ir.Substitute(b.Elem, sub) {
							ok = true
						}
					}
				}
			} else {
				switch b.Name {
				case "UTF":
					ok = ir.IsText(t)
				case "Ordered":
					ok = !ir.IsFloat(t) && (ir.IsBuiltinOrdered(t) || c.method(t, "[<]", false) != nil)
				case "Equatable":
					ok = ir.IsPrimitive(t) || t.Kind() == ir.KEnum || c.method(t, "[==]", false) != nil
					if !ok && ir.ComparesByParts(t) {
						ok = c.collectionIssue(t, false, p) == ""
					}
				case "Iterator", "Iterable":
					elem := c.iterElement(t, b.Name == "Iterable")
					if elem == nil && b.Name == "Iterator" && c.invalidIteratorNext(t, p) {
						continue
					}
					ok = elem != nil && elem == ir.Substitute(b.Elem, sub)
				}
			}
			if ok {
				if c.protocolArgument(t, b.Name, concrete, p) {
					specialize = true
				}
				switch b.Name {
				case "Ordered":
					if !c.safeProtocol(c.method(t, "[==]", false), b.Name, p) {
						continue
					}
					if f := c.method(t, "[<]", false); f != nil {
						if !c.safeProtocol(f, b.Name, p) {
							continue
						}
						c.memberVisible(f.Vis, t, p, "protocolo [<]")
					}
				case "Equatable":
					if f := c.method(t, "[==]", false); f != nil {
						if !c.safeProtocol(f, b.Name, p) {
							continue
						}
						c.memberVisible(f.Vis, t, p, "protocolo [==]")
					}
				case "Iterator", "Iterable":
					if concrete && b.Name == "Iterable" && directCollection(t) {
						specialize = true
						continue
					}
					c.checkIteration(t, b.Name == "Iterable", p, b.Name)
				}
			}
			if !ok {
				if b.Name == "Ordered" && ir.IsFloat(t) {
					c.errf(p, "%s no cumple Ordered: NaN impide un orden total", t)
					continue
				}
				c.errf(p, "%s no cumple %s; agrega el protocolo o usa otro tipo", t, b.Name)
			}
		}
	}
	return specialize
}

func inferType(pattern, actual ir.Type, sub map[*ir.TypeParam]ir.Type) {
	switch p := pattern.(type) {
	case *ir.Exclusive:
		if a, ok := actual.(*ir.Exclusive); ok {
			inferType(p.Elem, a.Elem, sub)
		}
	case *ir.Tuple:
		if a, ok := actual.(*ir.Tuple); ok && len(p.Elems) == len(a.Elems) {
			for i, t := range p.Elems {
				inferType(t, a.Elems[i], sub)
			}
		}
	case *ir.Function:
		if a, ok := actual.(*ir.Function); ok {
			inferType(p.Ret, a.Ret, sub)
			for i, v := range p.Params {
				if i < len(a.Params) {
					inferType(v.Type, a.Params[i].Type, sub)
				}
			}
		}
	case *ir.TypeParam:
		if actual != nil && actual != ir.Invalid && actual != ir.Never && p.Numeric == isArrayLength(actual) {
			if sub[p] == nil {
				sub[p] = actual
			}
		}
	case *ir.Yield:
		if a, ok := actual.(*ir.Yield); ok {
			inferType(p.Elem, a.Elem, sub)
		}
	case *ir.Result:
		if a, ok := actual.(*ir.Result); ok {
			inferType(p.Elem, a.Elem, sub)
		}
	case *ir.Async:
		if a, ok := actual.(*ir.Async); ok {
			inferType(p.Elem, a.Elem, sub)
		}
	case *ir.Uninit:
		if a, ok := actual.(*ir.Uninit); ok {
			inferType(p.Elem, a.Elem, sub)
		}
	case *ir.Owner:
		if a, ok := actual.(*ir.Owner); ok && a.Allocator == p.Allocator {
			inferType(p.Elem, a.Elem, sub)
		}
	case *ir.Pointer:
		if a, ok := actual.(*ir.Pointer); ok {
			inferType(p.Elem, a.Elem, sub)
		}
	case *ir.Array:
		if a, ok := actual.(*ir.Array); ok {
			inferType(p.Elem, a.Elem, sub)
			if p.Len != nil && a.Len != nil {
				inferType(p.Len, a.Len, sub)
			}
		}
	case *ir.Optional:
		if a, ok := actual.(*ir.Optional); ok {
			inferType(p.Elem, a.Elem, sub)
		} else {
			inferType(p.Elem, actual, sub)
		}
	case *ir.Iterator:
		if a, ok := actual.(*ir.Iterator); ok && a.Iterable == p.Iterable && a.Traversal == p.Traversal {
			inferType(p.Elem, a.Elem, sub)
		}
	case *ir.Interface:
		if a, ok := actual.(*ir.Interface); ok && p.Base != nil && p.Base == a.Base {
			for i, t := range p.Args {
				inferType(t, a.Args[i], sub)
			}
		}
	case *ir.Struct:
		if a, ok := actual.(*ir.Struct); ok {
			base := p.Base
			if base == nil {
				base = p
			}
			ab := a.Base
			if ab == nil {
				ab = a
			}
			if base == ab {
				args := p.Args
				if len(args) == 0 {
					for _, tp := range p.TypeParams {
						args = append(args, tp)
					}
				}
				for i, t := range args {
					if i < len(a.Args) {
						inferType(t, a.Args[i], sub)
					}
				}
			}
		}
	}
}
func (c *checker) specialize(fn *ir.Func, sub map[*ir.TypeParam]ir.Type) *ir.Func {
	copy := *fn
	if fn.Origin != nil {
		copy.Origin = fn.Origin
	} else {
		copy.Origin = fn
	}
	copy.Ret = ir.Substitute(fn.Ret, sub)
	if fn.Owner != nil {
		copy.Owner = ir.Substitute(fn.Owner, sub)
	}
	copy.Params = nil
	for _, v := range fn.Params {
		p := *v
		p.Type = ir.Substitute(v.Type, sub)
		if ft, ok := v.Type.(*ir.Function); ok {
			p.CallbackPattern = ft
		}
		if v.Mode != "*" && !ir.IsCopy(v.Type) && ir.IsCopy(p.Type) && p.Type.Kind() != ir.KStruct {
			p.Generic = true
		}
		copy.Params = append(copy.Params, &p)
	}
	if fn.Receiver != nil {
		r := *fn.Receiver
		r.Type = ir.Substitute(r.Type, sub)
		copy.Receiver = &r
		copy.Owner = r.Type
	}
	copy.ReceiverArgs = nil
	for i, p := range copy.Origin.ReceiverParams {
		arg := sub[p]
		if arg == nil && i < len(fn.ReceiverArgs) {
			arg = ir.SubstituteMaybe(fn.ReceiverArgs[i], sub)
		}
		copy.ReceiverArgs = append(copy.ReceiverArgs, arg)
	}
	copy.TypeArgs = nil
	for _, p := range fn.TypeParams {
		if t := sub[p]; t != nil {
			copy.TypeArgs = append(copy.TypeArgs, t)
		}
	}
	slots := []paramSlot{}
	index := 0
	for _, old := range c.slots[fn] {
		s := old
		s.vars = nil
		for range old.vars {
			s.vars = append(s.vars, copy.Params[index])
			index++
		}
		if old.group != nil {
			s.group = ir.Substitute(old.group, sub).(*ir.Group)
		}
		slots = append(slots, s)
	}
	c.slots[&copy] = slots
	return &copy
}
func (c *checker) specializeOwner(fn *ir.Func, owner ir.Type) *ir.Func {
	st, ok := owner.(*ir.Struct)
	if !ok || st.Base == nil {
		return fn
	}
	sub := map[*ir.TypeParam]ir.Type{}
	for i, p := range st.Base.TypeParams {
		sub[p] = st.Args[i]
	}
	return c.specialize(fn, sub)
}

func specializationArguments(fn *ir.Func) map[*ir.TypeParam]ir.Type {
	sub := map[*ir.TypeParam]ir.Type{}
	if fn.Owner != nil {
		inferType(selfType(fn.Origin.Owner), selfType(fn.Owner), sub)
	}
	for i, arg := range fn.TypeArgs {
		sub[fn.Origin.TypeParams[i]] = arg
	}
	return sub
}

func (c *checker) genericArgument(p *ir.TypeParam, arg *syntax.TypeExpr) ir.Type {
	if !p.Numeric {
		return c.valueTypeArg(arg)
	}
	if arg.Len == nil && arg.Elem == nil && arg.Mark == "" && !arg.Optional && len(arg.Args) == 0 {
		if arg.Literal != nil {
			return c.arrayLength(arg.Literal)
		}
		if arg.Name != "" {
			return c.arrayLength(&syntax.Ident{Pos: arg.Pos, Name: arg.Name})
		}
	}
	c.errf(arg.Pos, "%s necesita un entero o un parámetro de largo", p.Name)
	return ir.Invalid
}

func (c *checker) inferArgument(pattern ir.Type, arg syntax.Expr, sub map[*ir.TypeParam]ir.Type) {
	if p, ok := pattern.(*ir.Array); ok && p.Len != nil {
		if lit, ok := unparen(arg).(*syntax.ArrayLit); ok {
			inferType(p.Len, ir.ArrayLength(len(lit.Elems)), sub)
			if ir.IsFixedArray(p.Elem) {
				for _, elem := range lit.Elems {
					c.inferArgument(p.Elem, elem, sub)
				}
				return
			}
		}
	}
	actual := c.typeHint(arg)
	if i, ok := pattern.(*ir.Interface); ok {
		c.inferInterfaceArgs(i, actual, sub)
		return
	}
	inferType(pattern, actual, sub)
}

func (c *checker) genericCall(fn *ir.Func, explicit []*syntax.TypeExpr, args []syntax.Expr, want ir.Type, p syntax.Pos) (*ir.Func, bool) {
	if len(fn.TypeParams) == 0 {
		if len(explicit) > 0 {
			c.errf(p, "%s no es genérica; quita <…>", fn.Name)
		}
		return fn, false
	}
	sub := map[*ir.TypeParam]ir.Type{}
	if len(explicit) > 0 {
		if len(explicit) != len(fn.TypeParams) {
			c.errf(p, "%s pide %d tipos, recibió %d", fn.Name, len(fn.TypeParams), len(explicit))
			return fn, false
		}
		for i, a := range explicit {
			sub[fn.TypeParams[i]] = c.genericArgument(fn.TypeParams[i], a)
		}
	} else {
		if want != ir.Invalid {
			inferType(fn.Ret, want, sub)
		}
		order := []int{}
		for i, a := range args {
			if !isUntyped(a) {
				order = append(order, i)
			}
		}
		for i, a := range args {
			if isUntyped(a) {
				order = append(order, i)
			}
		}
		for _, i := range order {
			a := args[i]
			idx := i
			if idx >= len(c.slots[fn]) {
				idx = len(c.slots[fn]) - 1
			}
			if idx < 0 {
				continue
			}
			s := c.slots[fn][idx]
			if len(s.vars) == 1 && s.vars[0].Variadic {
				pattern, actual := c.variadicInference(s.vars[0], a)
				inferType(pattern, actual, sub)
				continue
			}
			if idx != i {
				continue
			}
			if s.group != nil {
				if spread, ok := unparen(a).(*syntax.Spread); ok {
					if st, ok := c.typeHint(spread.X).(*ir.Struct); ok {
						for j, name := range s.group.Names {
							if f := st.FieldByName(name); f != nil {
								inferType(s.group.Types[j], ir.ProjectedType(f.Type), sub)
							}
						}
					}
				} else if lit, ok := unparen(a).(*syntax.GroupLit); ok {
					for _, f := range lit.Fields {
						for j, n := range s.group.Names {
							if f.Name == n {
								c.inferArgument(s.group.Types[j], f.Value, sub)
							}
						}
					}
				}
			} else {
				c.inferArgument(s.vars[0].Type, a, sub)
			}
		}
		if want != ir.Invalid {
			inferType(fn.Ret, want, sub)
		}
	}
	c.inferConstraints(fn.TypeParams, sub)
	ts := []ir.Type{}
	for _, tp := range fn.TypeParams {
		t := sub[tp]
		if t == nil {
			if tp.Numeric {
				c.errf(p, "no se puede inferir el largo %s; escribe %s<%s>(…) con el largo", tp.Name, fn.Name, tp.Name)
			} else {
				c.errf(p, "no se puede inferir %s; escribe %s<T>(…)", tp.Name, fn.Name)
			}
			t = ir.Invalid
			sub[tp] = t
		}
		ts = append(ts, t)
	}
	concrete := c.checkCallConstraints(fn, ts, p)
	return c.specialize(fn, sub), concrete
}

func (c *checker) hintCall(fn *ir.Func, explicit []*syntax.TypeExpr, args []syntax.Expr) ir.Type {
	if fn.IsMathDeclaration() {
		return c.mathCallHint(fn, explicit, args)
	}
	if len(fn.TypeParams) == 0 {
		return ir.ProjectedType(fn.Ret)
	}
	sub := map[*ir.TypeParam]ir.Type{}
	if len(explicit) == len(fn.TypeParams) {
		for i, a := range explicit {
			sub[fn.TypeParams[i]] = c.genericArgument(fn.TypeParams[i], a)
		}
	} else {
		for i, a := range args {
			idx := i
			if idx >= len(fn.Params) {
				idx = len(fn.Params) - 1
			}
			if idx < 0 {
				continue
			}
			if fn.Params[idx].Variadic {
				pattern, actual := c.variadicInference(fn.Params[idx], a)
				inferType(pattern, actual, sub)
			} else if idx == i {
				c.inferArgument(fn.Params[i].Type, a, sub)
			}
		}
	}
	c.inferConstraints(fn.TypeParams, sub)
	for _, p := range fn.TypeParams {
		if sub[p] == nil {
			return ir.Invalid
		}
	}
	return ir.ProjectedType(ir.Substitute(fn.Ret, sub))
}

func selfType(t ir.Type) ir.Type {
	if st, ok := t.(*ir.Struct); ok && st.Base == nil && len(st.TypeParams) > 0 {
		var args []ir.Type
		for _, p := range st.TypeParams {
			args = append(args, p)
		}
		return ir.Instantiate(st, args)
	}
	return t
}
func sameOwner(a, b ir.Type) bool {
	if st, ok := a.(*ir.Struct); ok && st.Base != nil {
		a = st.Base
	}
	if st, ok := b.(*ir.Struct); ok && st.Base != nil {
		b = st.Base
	}
	return a == b
}

func (c *checker) inferOwner(fn *ir.Func, args []syntax.Expr, want ir.Type, p syntax.Pos) *ir.Func {
	st, ok := fn.Owner.(*ir.Struct)
	if !ok || st.Base != nil || len(st.TypeParams) == 0 || !fn.Associated {
		return fn
	}
	sub := map[*ir.TypeParam]ir.Type{}
	if want != ir.Invalid {
		inferType(fn.Ret, want, sub)
	}
	order := []int{}
	for i, a := range args {
		if !isUntyped(a) {
			order = append(order, i)
		}
	}
	for i, a := range args {
		if isUntyped(a) {
			order = append(order, i)
		}
	}
	for _, i := range order {
		idx := i
		if idx >= len(fn.Params) {
			idx = len(fn.Params) - 1
		}
		if idx < 0 {
			continue
		}
		if fn.Params[idx].Variadic {
			pattern, actual := c.variadicInference(fn.Params[idx], args[i])
			inferType(pattern, actual, sub)
		} else if idx == i {
			inferType(fn.Params[i].Type, c.typeHint(args[i]), sub)
		}
	}
	ts := []ir.Type{}
	for _, tp := range st.TypeParams {
		t := sub[tp]
		if t == nil {
			c.errf(p, "no se puede inferir %s; escribe %s<T>:%s(…)", tp.Name, st.Name, fn.Name)
			t = ir.Invalid
			sub[tp] = t
		}
		ts = append(ts, t)
	}
	c.checkConstraints(st.TypeParams, ts, p)
	return c.specialize(fn, sub)
}

func usesParam(t ir.Type, p *ir.TypeParam) bool {
	return usesParamSeen(t, p, map[ir.Type]bool{})
}

func usesParamSeen(t ir.Type, p *ir.TypeParam, seen map[ir.Type]bool) bool {
	if t == nil || seen[t] {
		return false
	}
	seen[t] = true
	switch t := t.(type) {
	case *ir.Exclusive:
		return usesParamSeen(t.Elem, p, seen)
	case *ir.TypeParam:
		if t == p {
			return true
		}
		for _, b := range t.Constraints {
			if usesParamSeen(b.Elem, p, seen) {
				return true
			}
		}
	case *ir.Yield:
		return usesParamSeen(t.Elem, p, seen)
	case *ir.Async:
		return usesParamSeen(t.Elem, p, seen)
	case *ir.Result:
		return usesParamSeen(t.Elem, p, seen)
	case *ir.Function:
		if usesParamSeen(t.Ret, p, seen) {
			return true
		}
		for _, v := range t.Params {
			if usesParamSeen(v.Type, p, seen) {
				return true
			}
		}
	case *ir.Uninit:
		return usesParamSeen(t.Elem, p, seen)
	case *ir.Owner:
		return usesParamSeen(t.Elem, p, seen)
	case *ir.Pointer:
		return usesParamSeen(t.Elem, p, seen)
	case *ir.Array:
		return usesParamSeen(t.Elem, p, seen) || usesParamSeen(t.Len, p, seen)
	case *ir.Optional:
		return usesParamSeen(t.Elem, p, seen)
	case *ir.Iterator:
		return usesParamSeen(t.Elem, p, seen)
	case *ir.Interface:
		for _, a := range t.Args {
			if usesParamSeen(a, p, seen) {
				return true
			}
		}
	case *ir.Struct:
		for _, a := range t.Args {
			if usesParamSeen(a, p, seen) {
				return true
			}
		}
	}
	return false
}
func (c *checker) validateStructLayout(st *ir.Struct, p syntax.Pos) {
	var walk func(ir.Type, bool, map[*ir.Struct]bool) bool
	walk = func(t ir.Type, indirect bool, path map[*ir.Struct]bool) bool {
		switch t := t.(type) {
		case *ir.Optional:
			return walk(t.Elem, indirect, path)
		case *ir.Result:
			return walk(t.Elem, indirect, path)
		case *ir.Yield:
			return walk(t.Elem, true, path)
		case *ir.Async:
			return walk(t.Elem, true, path)
		case *ir.Array:
			return walk(t.Elem, indirect || t.Len == nil, path)
		case *ir.Struct:
			base := t
			if t.Base != nil {
				base = t.Base
			}
			if path[base] {
				if !indirect {
					c.errf(p, "%s contiene un ciclo de campos por valor; usa otro tipo", st.Name)
					return false
				}
				if t.Base != nil {
					for i, a := range t.Args {
						if i >= len(base.TypeParams) || a != base.TypeParams[i] {
							c.errf(p, "la recursión de %s puede hacer que sus argumentos crezcan sin límite; conserva los argumentos al cerrar el ciclo", base.Name)
							return false
						}
					}
				}
				return true
			}
			copy := map[*ir.Struct]bool{}
			for k, v := range path {
				copy[k] = v
			}
			copy[base] = true
			for _, f := range base.Fields {
				if !walk(f.Type, indirect, copy) {
					return false
				}
			}
		}
		return true
	}
	for _, f := range st.Fields {
		if !walk(f.Type, false, map[*ir.Struct]bool{st: true}) {
			f.Type = ir.Invalid
		}
	}
	for _, tp := range st.TypeParams {
		used := false
		for _, f := range st.Fields {
			used = used || usesParam(f.Type, tp)
		}
		if !used {
			c.errf(p, "%s no se usa en los campos de %s; úsalo o quita el parámetro", tp.Name, st.Name)
		}
	}
}

func (c *checker) inferConstraints(ps []*ir.TypeParam, sub map[*ir.TypeParam]ir.Type) {
	for pass := 0; pass < len(ps); pass++ {
		for _, p := range ps {
			t := sub[p]
			if t == nil {
				continue
			}
			for _, b := range p.Constraints {
				if b.Interface != nil {
					c.inferInterfaceArgs(b.Interface, t, sub)
				}
				if b.Elem != nil {
					elem := c.iterElement(t, b.Name == "Iterable")
					if elem != nil {
						inferType(b.Elem, elem, sub)
					}
				}
			}
		}
	}
}

func (c *checker) variadicInference(p *ir.Var, arg syntax.Expr) (ir.Type, ir.Type) {
	if spread, ok := arg.(*syntax.Spread); ok {
		return p.Type, c.typeHint(spread.X)
	}
	if a, ok := p.Type.(*ir.Array); ok {
		return a.Elem, c.typeHint(arg)
	}
	return p.Type, ir.Invalid
}
