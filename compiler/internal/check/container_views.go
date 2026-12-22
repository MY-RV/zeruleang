package check

import (
	"slices"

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
	fields []bool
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

// Los campos de una tupla son independientes. En un array todos los
// elementos necesitan la misma representación, incluidos los literales.
func (c *checker) bindContainer(v *ir.Var, value ir.Expr) {
	if c.containers == nil || len(c.containers.parts) == 0 || v.Name == "_" || v.Param || v.Global != nil || v.IsView {
		return
	}
	var elems []ir.Expr
	array := false
	switch x := value.(type) {
	case *ir.ArrayLit:
		elems, array = x.Elems, true
	case *ir.TupleValue:
		elems = x.Elems
	case *ir.Some:
		elems = []ir.Expr{x.X}
	default:
		return
	}
	local := &containerLocal{fields: make([]bool, len(elems))}
	var origins []loan
	for i, elem := range elems {
		part, _ := elem.(*ir.ViewValue)
		info, ok := c.containers.parts[part]
		if !ok {
			if array {
				if _, literal := elem.(*ir.Str); !literal || elem.Type() != ir.String {
					return
				}
			}
			continue
		}
		if part.Mixed || part.Type() != ir.String && part.Type().Kind() != ir.KArray {
			return
		}
		local.parts = append(local.parts, part)
		local.fields[i] = true
		for _, l := range info.loans {
			l.copyAt = viewCopySite{}
			origins = append(origins, l)
		}
	}
	if len(local.parts) == 0 || c.viewEscapes(v, origins) || hasLockLoan(origins) {
		return
	}
	if array {
		local.fields = []bool{true}
		for i, elem := range elems {
			if _, literal := elem.(*ir.Str); literal {
				part := &ir.ViewValue{X: elem}
				elems[i] = part
				local.parts = append(local.parts, part)
			}
		}
	}
	if c.containers.locals == nil {
		c.containers.locals = make(map[*ir.Var]*containerLocal)
	}
	if prior := c.containers.locals[v]; prior != nil {
		if !slices.Equal(prior.fields, local.fields) {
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

// Las firmas ordinarias y los campos usan el tipo propio. Conservamos la
// vista si solo se consulta el contenedor o se proyectan sus elementos.
func (c *checker) finishContainers(body *ir.Block) {
	if len(c.containers.parts) == 0 {
		return
	}
	reads := map[*ir.VarRef]bool{}
	read := func(x ir.Expr) {
		if ref, ok := x.(*ir.VarRef); ok {
			reads[ref] = true
		}
	}
	write := func(v *ir.Var, value ir.Expr) {
		if local := c.containers.locals[v]; local != nil && !local.writes[value] {
			switch x := value.(type) {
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
	var loops []*ir.Loop
	ir.Walk(body, func(node any) bool {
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
				c.ownContainer(root(x.X))
			}
		case *ir.IndexAssign:
			c.ownContainer(root(x.Target))
		case *ir.FieldAssign:
			c.ownContainer(root(x.Target))
		case *ir.Destructure:
			for _, v := range x.Vars {
				c.ownContainer(v)
			}
		case *ir.Address:
			c.ownContainer(root(x.X))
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
		case *ir.Print:
			read(x.Arg)
		case *ir.Interp:
			for _, p := range x.Parts {
				read(p.Expr)
			}
		case *ir.Loop:
			if x.Kind == ir.LoopArray {
				read(x.Iter)
				loops = append(loops, x)
			}
		case *ir.VarRef:
			if !reads[x] {
				c.ownContainer(x.Var)
			}
		case *ir.Task:
			for _, v := range x.Captures {
				c.ownContainer(v)
			}
		case *ir.Arrow:
			for _, capture := range x.Captures {
				c.ownContainer(capture.Var)
			}
		}
		return true
	})
	for v, local := range c.containers.locals {
		if local.owned || v.DeferredTake || v.MemoryBacked || v.IsView {
			continue
		}
		v.ContainerViews = local.fields
		for _, part := range local.parts {
			part.InContainer = true
		}
	}
	for _, loop := range loops {
		if ref, ok := loop.Iter.(*ir.VarRef); ok && ref.Var.ContainerViews != nil {
			loop.Var.ViewElement = true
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
