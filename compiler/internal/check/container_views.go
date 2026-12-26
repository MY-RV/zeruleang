package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// El tipo zerulean no cambia. Cada local puede elegir almacenamiento prestado
// mientras los usos del contenedor no exijan su representación propia.
type containerViews struct {
	parts  map[*ir.ViewValue]containerPart
	locals map[*ir.Var]*containerLocal
}

type containerPart struct {
	pos   syntax.Pos
	loans []loan
}

type containerLocal struct {
	parts  []*ir.ViewValue
	fields ir.ContainerViews
	owned  bool
	writes map[ir.Expr]bool
}

func (c *checker) containerElement(x ir.Expr, to transferPurpose, pos syntax.Pos) ir.Expr {
	if c.containers != nil && (ir.IsText(x.Type()) || x.Type().Kind() == ir.KArray) {
		if b, loans := c.viewOf(x); b != nil && !b.Mutable {
			part := &ir.ViewValue{X: x, Mixed: b.Mixed}
			if c.containers.parts == nil {
				c.containers.parts = make(map[*ir.ViewValue]containerPart)
			}
			c.containers.parts[part] = containerPart{pos, loans}
			return part
		}
	}
	return c.consumePart(x, to, pos)
}

// Cada hoja registra su origen. Una posición de array debe tener la misma
// representación en todas las filas, incluso si contiene otra colección.
func (c *checker) containerShape(value ir.Expr, local *containerLocal) ir.ContainerViews {
	switch x := value.(type) {
	case *ir.ViewValue:
		if _, ok := c.containers.parts[x]; !ok || x.Mixed {
			return nil
		}
		if t := x.Type(); t == ir.String || t == ir.Utf16 || t == ir.Utf32 || t.Kind() == ir.KArray {
			local.parts = append(local.parts, x)
			return ir.ContainerViews{}
		}
	case *ir.TupleValue:
		fields := make(ir.ContainerViews, len(x.Elems))
		before := len(local.parts)
		for i, elem := range x.Elems {
			fields[i] = c.containerShape(elem, local)
		}
		if len(local.parts) > before {
			return fields
		}
	case *ir.Some:
		if elem := c.containerShape(x.X, local); elem != nil {
			return ir.ContainerViews{elem}
		}
	case *ir.ArrayLit:
		before := len(local.parts)
		var shape ir.ContainerViews
		var literals []int
		for i, elem := range x.Elems {
			if _, literal := elem.(*ir.Str); literal && elem.Type() == ir.String {
				literals = append(literals, i)
				continue
			}
			part := c.containerShape(elem, local)
			if part == nil || shape != nil && !shape.Equal(part) {
				local.parts = local.parts[:before]
				return nil
			}
			shape = part
		}
		if shape != nil {
			for _, i := range literals {
				part := &ir.ViewValue{X: x.Elems[i]}
				x.Elems[i] = part
				local.parts = append(local.parts, part)
			}
			return ir.ContainerViews{shape}
		}
	}
	return nil
}

func (c *checker) bindContainer(v *ir.Var, value ir.Expr) {
	if c.containers == nil || len(c.containers.parts) == 0 || v.Name == "_" || v.Param || v.Global != nil || v.IsView || value == nil || v.Type != value.Type() {
		return
	}
	if v.Type.Kind() == ir.KUnion {
		// Una asignación sustituye todo el caso, incluidos sus préstamos.
		c.st.releaseView(v)
	}
	local := &containerLocal{}
	u, union := value.(*ir.UnionValue)
	if union {
		// Los casos de una unión son independientes entre asignaciones.
		if shape := c.containerShape(u.X, local); shape != nil {
			local.fields = make(ir.ContainerViews, len(u.Union.Members))
			local.fields[u.Index] = shape
		}
	} else {
		local.fields = c.containerShape(value, local)
	}
	if len(local.parts) == 0 {
		return
	}
	var origins []loan
	for _, part := range local.parts {
		for _, l := range c.containers.parts[part].loans {
			l.copyAt = viewCopySite{}
			origins = append(origins, l)
		}
	}
	if c.viewEscapes(v, origins) || hasLockLoan(origins) {
		return
	}
	if c.containers.locals == nil {
		c.containers.locals = make(map[*ir.Var]*containerLocal)
	}
	if prior := c.containers.locals[v]; prior != nil {
		if union {
			if field := prior.fields[u.Index]; field != nil && !field.Equal(local.fields[u.Index]) {
				prior.owned = true
				return
			}
			prior.fields[u.Index] = local.fields[u.Index]
		} else if !prior.fields.Equal(local.fields) {
			prior.owned = true
			return
		}
		prior.parts = append(prior.parts, local.parts...)
		local = prior
	} else {
		local.writes = make(map[ir.Expr]bool)
		c.containers.locals[v] = local
	}
	local.writes[value] = true
	c.st.viewLoans[v] = append(c.st.viewLoans[v], origins...)
	recordViewOwners(v, origins)
}

func (c *checker) ownContainer(v *ir.Var) bool {
	if c.containers != nil {
		if local := c.containers.locals[v]; local != nil {
			local.owned = true
			return true
		}
	}
	return false
}

// El último uso del nombre puede preceder al de un recorte, de una rama
// de match o de un recorrido que sigue leyendo el mismo almacenamiento.
func (c *checker) containerBorrowed(v *ir.Var) bool {
	if c.containers == nil || c.containers.locals[v] == nil {
		return false
	}
	if binding := c.narrowed(fieldPlace{v: v}); binding != nil {
		// En la rama importa el último uso del contenido, no la duración
		// del préstamo que impide reasignar la unión durante el match.
		v = binding
	}
	return c.borrowed(v) || c.hasReadLoan(v, "")
}

// Las firmas ordinarias y los campos usan el tipo propio. Conservamos la
// vista si solo se consulta el contenedor o se proyectan sus elementos.
func (c *checker) finishContainers(body *ir.Block) {
	if len(c.containers.parts) == 0 {
		return
	}
	reads := map[ir.Expr]bool{}
	read := func(x ir.Expr) { reads[x] = true }
	// Los nombres de una rama o un recorrido leen el contenedor original.
	owners := map[*ir.Var]*ir.Var{}
	aliases := map[*ir.Var]ir.ContainerViews{}
	owner := func(v *ir.Var) *ir.Var {
		if source := owners[v]; source != nil {
			return source
		}
		return v
	}
	storage := func(v *ir.Var) ir.ContainerViews {
		if local := c.containers.locals[v]; local != nil {
			return local.fields
		}
		return aliases[v]
	}
	// Un T genérico recibe &String o &Vec, incluso si zerulean solo pide leer T.
	// Su resultado puede seguir prestado del argumento después de la llamada.
	argument := func(x ir.Expr, p *ir.Var) {
		if p != nil && (p.Generic || p.AddressParam) && ir.ContainerProjection(x, storage).Leaf() {
			c.ownContainer(owner(root(x)))
		}
	}
	write := func(v *ir.Var, value ir.Expr) {
		if local := c.containers.locals[v]; local != nil && !local.writes[value] {
			switch x := value.(type) {
			case *ir.UnionValue:
				if local.fields.Field(x.Index) == nil {
					local.writes[x] = true
					return
				}
				if lit, ok := x.X.(*ir.Str); ok && lit.Type() == ir.String {
					part := &ir.ViewValue{X: lit}
					x.X = part
					local.parts = append(local.parts, part)
					local.writes[x] = true
					return
				}
			case *ir.Nil:
				return
			case *ir.ArrayLit:
				if len(x.Elems) == 0 {
					return
				}
			}
			local.owned = true
		}
	}
	ir.Walk(body, func(node any) bool {
		// Proyectar un contenedor completo hacia una firma propia exige
		// materializarlo. Una cadena de proyecciones hasta la hoja sí se presta.
		if x, ok := node.(ir.Expr); ok && !reads[x] {
			if len(ir.ContainerProjection(x, storage)) > 0 {
				c.ownContainer(owner(root(x)))
			}
		}
		switch x := node.(type) {
		case *ir.Let:
			write(x.Var, x.Value)
		case *ir.Assign:
			write(x.Var, x.Value)
		case *ir.ArrayCall:
			if ref, ok := x.X.(*ir.VarRef); ok && x.Name == "push" {
				read(ref)
				for _, arg := range x.Args {
					write(ref.Var, arg)
				}
			} else {
				c.ownContainer(owner(root(x.X)))
			}
		case *ir.IndexAssign:
			c.ownContainer(owner(root(x.Target)))
		case *ir.FieldAssign:
			c.ownContainer(owner(root(x.Target)))
		case *ir.Destructure:
			for _, v := range x.Vars {
				c.ownContainer(owner(v))
			}
		case *ir.Address:
			c.ownContainer(owner(root(x.X)))
		case *ir.Call:
			argument(x.Receiver, x.Func.Receiver)
			for i, arg := range x.Args {
				if i < len(x.Func.Params) {
					argument(arg, x.Func.Params[i])
				}
			}
		case *ir.InterfaceValue:
			if x.Interface != ir.UTF && ir.ContainerProjection(x.X, storage).Leaf() {
				c.ownContainer(owner(root(x.X)))
			}
		case *ir.Switch:
			if x.Subject.Type().Kind() == ir.KUnion {
				read(x.Subject)
				for _, b := range x.Branches {
					if b.Binding != nil && len(b.Members) == 1 {
						owners[b.Binding] = owner(root(x.Subject))
						aliases[b.Binding] = ir.ContainerProjection(x.Subject, storage).Field(b.Members[0])
					}
				}
			}
		case *ir.UnionTest:
			read(x.X)
		case *ir.ChoiceTruth:
			read(x.X)
		case *ir.AlwaysTrue:
			read(x.X)
		case *ir.Index:
			read(x.X)
		case *ir.FieldRef:
			read(x.X)
		case *ir.Unwrap:
			read(x.X)
		case *ir.HasValue:
			read(x.X)
		case *ir.Len:
			read(x.X)
		case *ir.CompositeText:
			read(x.X)
		case *ir.Print:
			read(x.Arg)
		case *ir.Interp:
			for _, p := range x.Parts {
				read(p.Expr)
			}
		case *ir.Loop:
			if x.Kind == ir.LoopArray {
				if elem := ir.ContainerProjection(x.Iter, storage).Field(0); elem != nil {
					read(x.Iter)
					owners[x.Var] = owner(root(x.Iter))
					aliases[x.Var] = elem
				}
			}
		case *ir.Task:
			for _, v := range x.Captures {
				c.ownContainer(owner(v))
			}
		case *ir.Arrow:
			for _, capture := range x.Captures {
				c.ownContainer(owner(capture.Var))
			}
		}
		return true
	})
	for v, local := range c.containers.locals {
		if local.owned || v.DeferredTake || v.MemoryBacked || v.IsView {
			continue
		}
		v.ContainerViews = local.fields
		for value := range local.writes {
			if u, ok := value.(*ir.UnionValue); ok {
				u.ViewStorage = true
			}
		}
		for _, part := range local.parts {
			part.InContainer = true
		}
	}
	for v, elem := range aliases {
		if elem == nil || owners[v] == nil || owners[v].ContainerViews == nil {
			continue
		}
		if elem.Leaf() {
			v.ViewElement = true
		} else {
			v.ContainerViews = elem
		}
	}
	for part, info := range c.containers.parts {
		if !part.InContainer {
			c.warnContainerCopy(info.pos, part.Type())
		}
	}
}

// Una promoción implícita en un argumento prestado no pasa por consume.
// La firma de la función exige el opcional o la unión con datos propios.
func (c *checker) checkContainerArgument(x ir.Expr, pos syntax.Pos) {
	var elem ir.Expr
	switch x := x.(type) {
	case *ir.Some:
		elem = x.X
	case *ir.UnionValue:
		elem = x.X
	}
	if elem != nil && (ir.IsText(elem.Type()) || elem.Type().Kind() == ir.KArray) {
		if b, _ := c.viewOf(elem); b != nil && !b.Mutable {
			c.warnContainerCopy(pos, elem.Type())
		}
	}
}

func (c *checker) warnContainerCopy(pos syntax.Pos, t ir.Type) {
	c.warnf(pos, "la vista se clona porque el contenedor necesita datos propios. %s", copyAdvice(t))
}
