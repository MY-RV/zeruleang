package rust

import (
	"strconv"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

// Las proyecciones heredan el permiso de la raíz. Un parámetro de lectura
// puede prestar su dirección, pero no da permiso para escribir a través de ella.
func (e *emitter) address(a *ir.Address) string {
	x := a.X
	if x.Type().Kind() == ir.KUninit {
		return "(" + e.place(x) + ").__zr_ptr()"
	}
	if x.Type().Kind() == ir.KOwner {
		return "(" + e.readPlace(x) + ").ptr()"
	}
	if d, ok := x.(*ir.Deref); ok {
		return "(" + e.expr(d.X, natural) + ").clone_ptr()"
	}
	root := x
	for {
		switch p := root.(type) {
		case *ir.FieldRef:
			root = p.X
		case *ir.Index:
			root = p.X
		case *ir.Unwrap:
			root = p.X
		default:
			addr := e.rawAddress(x, e.captureExpr(root), a.ForLock)
			if g := globalBase(x); g != nil && e.usesGlobalLocks {
				return "{ " + e.qualified(g) + ".__zr_expose(); " + addr + " }"
			}
			return addr
		}
	}
}

func (e *emitter) rawAddress(x, root ir.Expr, forLock bool) string {
	mutable, indirect := true, false
	if ref, ok := root.(*ir.VarRef); ok {
		v := ref.Var
		indirect = v.Borrowed || v.IsView || v.Param && v.Mode != "*" && (v.Mode == "&" || v.Generic || ir.IsOwned(v.Type) || v == e.receiver)
		mutable = !indirect || v.Mode == "&" || v.MutableView
	}
	if forLock || ir.HandleProjection(x) != nil {
		mutable = false
	}
	// IndexMut de Vec solo presta el elemento. Deriva la dirección del
	// buffer completo para que add y sub puedan alcanzar los vecinos.
	if i, ok := x.(*ir.Index); ok && i.X.Type().Kind() == ir.KArray && !ir.IsFixedArray(i.X.Type()) {
		index := "(" + e.expr(i.At, natural) + ") as usize"
		if !mutable {
			return "::zrrt::pointer::Ptr::__zr_index(&(" + e.readPlace(i.X) + "), " + index + ")"
		}
		code, base := e.placeCode(i.X)
		if _, variable := i.X.(*ir.VarRef); !variable || !indirect {
			base = "&mut (" + base + ")"
		}
		call := "::zrrt::pointer::Ptr::__zr_index_mut(" + index + ", " + base + ")"
		if code != "" {
			return "{ " + code + call + " }"
		}
		return call
	}
	place := e.placeMode(x, mutable)
	_, variable := x.(*ir.VarRef)
	_, unwrap := x.(*ir.Unwrap)
	if variable && indirect || unwrap {
		place = "*(" + place + ")"
	}
	raw := "&raw mut " + place
	if !mutable {
		raw = "(&raw const " + place + ").cast_mut()"
	}
	return "::zrrt::pointer::Ptr::__zr_addr(" + raw + ")"
}

func (e *emitter) pointerPlace(x *ir.Deref, mutable bool) string {
	p := e.expr(x.X, natural)
	if mutable {
		// El préstamo exclusivo de la proyección dura solo esta operación.
		return "(*(" + p + ").clone_ptr().__zr_mut())"
	}
	return "(*(" + p + ").__zr_borrow())"
}

// Los índices y los operadores compuestos pueden reutilizar el lugar.
// Evalúa la dirección una sola vez y aplaza el préstamo hasta cada acceso.
func (e *emitter) pointerPlaceCode(d *ir.Deref) (string, string) {
	name := e.temp()
	return "let mut " + name + " = (" + e.expr(d.X, natural) + ").clone_ptr(); ", "(*" + name + ".__zr_mut())"
}

func (e *emitter) pointerAssign(s *ir.PointerAssign) {
	if s.Protocol != nil {
		e.protocolAssign(s.Target, s.Protocol, s.Value)
		return
	}
	if s.Op != "=" {
		e.indexedAssign(s.Target, s.Op, s.Value)
		return
	}
	// Evalúa el valor antes de acceder al destino, incluso en p@ = p@ + 1.
	rhs := e.temp()
	e.line("{ let %s = %s; (%s).__zr_write(%s); }", rhs, e.expr(s.Value, owned), e.expr(s.Target.X, natural), rhs)
}

// Ptr no implementa Clone. La copia de una estructura con direcciones
// debe duplicar cada dirección explícitamente, sin leer lo que señala.
func needsPointerClone(t ir.Type) bool {
	switch t := t.(type) {
	case *ir.Pointer:
		return true
	case *ir.Optional:
		return needsPointerClone(t.Elem)
	case *ir.Array:
		return needsPointerClone(t.Elem)
	case *ir.Tuple:
		for _, typ := range t.Elems {
			if needsPointerClone(typ) {
				return true
			}
		}
	}
	return false
}

func pointerFields(st *ir.Struct) bool {
	for _, f := range st.Fields {
		if needsPointerClone(f.Type) {
			return true
		}
	}
	return false
}

func (e *emitter) clonePlace(place string, t ir.Type) string {
	if !needsPointerClone(t) {
		return "(" + place + ").clone()"
	}
	switch t := t.(type) {
	case *ir.Optional:
		item := e.temp()
		return "(" + place + ").as_ref().map(|" + item + "| " + e.clonePlace("*"+item, t.Elem) + ")"
	case *ir.Array:
		item := e.temp()
		if t.Len != nil {
			return "(" + place + ").each_ref().map(|" + item + "| " + e.clonePlace("*"+item, t.Elem) + ")"
		}
		return "(" + place + ").iter().map(|" + item + "| " + e.clonePlace("*"+item, t.Elem) + ").collect::<::std::vec::Vec<_>>()"
	case *ir.Tuple:
		base := e.temp()
		var fields []string
		for i, typ := range t.Elems {
			fields = append(fields, e.clonePlace(base+"."+strconv.Itoa(i), typ))
		}
		return "{ let " + base + " = &(" + place + "); " + tupleCode(fields) + " }"
	}
	return "(" + place + ").clone_ptr()"
}

func (e *emitter) pointerStructClone(st *ir.Struct) {
	e.line("impl%s ::std::clone::Clone for %s {", e.genericParams(st.TypeParams), e.structType(st))
	e.line("    fn clone(&self) -> Self {")
	var fields []string
	for _, f := range st.Fields {
		name, typ := ident(f.Name), f.Type
		if e.movableField(st, f) {
			typ = ir.OptionalOf(typ)
		}
		fields = append(fields, name+": "+e.clonePlace("self."+name, typ))
	}
	e.line("        %s", e.structLiteral(st, strings.Join(fields, ", ")))
	e.line("    }")
	e.line("}")
}

func (e *emitter) pointerCall(x *ir.PointerCall, c ctx) string {
	recv := "(" + e.expr(x.X, natural) + ").__zr_"
	var code string
	switch x.Name {
	case "add", "sub":
		code = recv + x.Name + "(" + e.expr(x.Args[0], natural) + ")"
	case "readVolatile":
		code = recv + "read_volatile()"
	case "writeVolatile":
		code = recv + "write_volatile(" + e.expr(x.Args[0], owned) + ")"
	case "copyTo", "copyToNonOverlapping":
		method := "copy_to"
		if x.Name == "copyToNonOverlapping" {
			method = "copy_to_non_overlapping"
		}
		code = recv + method + "(" + e.expr(x.Args[0], view) + ", " + e.expr(x.Args[1], natural) + ")"
	}
	return e.valueAdapt(code, x.T, c)
}
