// Especialización de genéricos: instancias, sustitución y refresco.
package ir

import (
	"fmt"
)

var instances = map[string]*Struct{}

func Instantiate(base *Struct, args []Type) *Struct {
	if len(args) == 0 {
		return base
	}
	key := fmt.Sprintf("%p", base)
	for _, a := range args {
		key += fmt.Sprintf("/%p", a)
	}
	if s := instances[key]; s != nil {
		return s
	}
	st := &Struct{Name: base.Name, Vis: base.Vis, Module: base.Module, Attrs: base.Attrs, Base: base, Args: append([]Type(nil), args...), Protocols: base.Protocols, Parent: base.Parent, Children: base.Children}
	instances[key] = st
	sub := map[*TypeParam]Type{}
	for i, p := range base.TypeParams {
		if i < len(args) {
			sub[p] = args[i]
		}
	}
	st.Interfaces = substituteInterfaces(base, sub)
	for _, f := range base.Fields {
		nf := *f
		nf.Type = Substitute(f.Type, sub)
		if ft, ok := f.Type.(*Function); ok {
			nf.CallbackPattern = ft
		}
		st.Fields = append(st.Fields, &nf)
	}
	st.Small = instanceSmall(st)
	st.IteratorElem = SubstituteMaybe(base.IteratorElem, sub)
	return st
}

// El campo tiene una sola representación en todas las instancias, incluidas
// las que ya se resolvieron antes de revisar el cuerpo del constructor.
func (s *Struct) LendField(name string) bool {
	if s.Base != nil {
		s = s.Base
	}
	field := s.FieldByName(name)
	fn, ok := field.Type.(*Function)
	if !ok {
		return false // el campo genérico entero es un parámetro de tipo
	}
	pattern := fn.Lending()
	field.Type = pattern
	if len(s.TypeParams) == 0 {
		return true
	}
	for _, instance := range instances {
		if instance.Base == s {
			f := instance.FieldByName(name)
			f.Type = f.Type.(*Function).Lending()
			f.CallbackPattern = pattern
		}
	}
	return true
}

func Substitute(t Type, sub map[*TypeParam]Type) Type {
	switch t := t.(type) {
	case *Exclusive:
		return ExclusiveOf(Substitute(t.Elem, sub))
	case *TextUnitType:
		return TextUnit(Substitute(t.Text, sub))
	case *Function:
		ps := make([]*Var, len(t.Params))
		for i, p := range t.Params {
			q := *p
			q.Type = Substitute(p.Type, sub)
			ps[i] = &q
		}
		return functionWithResult(ps, Substitute(t.Ret, sub), t.Mode, t.BorrowedReturn, t.LendsCapture)
	case *TypeParam:
		if a := sub[t]; a != nil {
			return a
		}
	case *Yield:
		return YieldOf(Substitute(t.Elem, sub))
	case *Async:
		return AsyncOf(Substitute(t.Elem, sub))
	case *Result:
		return ResultOf(Substitute(t.Elem, sub))
	case *Uninit:
		return UninitOf(Substitute(t.Elem, sub))
	case *Owner:
		return OwnerOf(t.Allocator, Substitute(t.Elem, sub))
	case *Pointer:
		return PointerOf(Substitute(t.Elem, sub))
	case *Array:
		return FixedArrayOf(Substitute(t.Elem, sub), Substitute(t.Len, sub))
	case *Optional:
		return OptionalOf(Substitute(t.Elem, sub))
	case *Tuple:
		var ts []Type
		for _, e := range t.Elems {
			ts = append(ts, Substitute(e, sub))
		}
		return TupleOf(ts...)
	case *Group:
		var ts []Type
		for _, e := range t.Types {
			ts = append(ts, Substitute(e, sub))
		}
		return GroupOf(t.Names, ts)
	case *Iterator:
		return iteratorOf(Substitute(t.Elem, sub), t.Iterable, t.Traversal)
	case *Interface:
		if t.Base != nil && t.LockArg == nil {
			args := make([]Type, len(t.Args))
			for n, a := range t.Args {
				args[n] = Substitute(a, sub)
			}
			return t.Base.Instantiate(args)
		}
	case *Struct:
		base, args := t.Base, t.Args
		if base == nil {
			base = t
			for _, p := range t.TypeParams {
				args = append(args, p)
			}
		}
		if len(args) > 0 {
			var ts []Type
			for _, a := range args {
				ts = append(ts, Substitute(a, sub))
			}
			return Instantiate(base, ts)
		}
	}
	return t
}

// RefreshInstances completa las instancias nombradas antes de conocer todos los campos.
func RefreshInstances() {
	// Las portillas apuntan a tipos internados. Una vez declarados todos
	// sus campos, no dependen del tamaño ni de los protocolos de T.
	// Se detiene en cuanto una vuelta no cambia nada: casi siempre la segunda.
	for pass, changed := 0, true; changed && pass <= len(instances); pass++ {
		known := len(instances)
		changed = false
		for _, st := range instances {
			base := st.Base
			if IsHandleType(base) && len(st.Fields) == len(base.Fields) {
				continue
			}
			sub := map[*TypeParam]Type{}
			for i, p := range base.TypeParams {
				sub[p] = st.Args[i]
			}
			fields := []*Field{}
			for _, f := range base.Fields {
				nf := *f
				nf.Type = Substitute(f.Type, sub)
				if ft, ok := f.Type.(*Function); ok {
					nf.CallbackPattern = ft
				}
				fields = append(fields, &nf)
			}
			small, elem := st.Small, st.IteratorElem
			changed = changed || !sameFieldTypes(st.Fields, fields)
			st.Fields = fields
			st.Small = instanceSmall(st)
			st.Protocols = base.Protocols
			st.Interfaces = substituteInterfaces(base, sub)
			st.IteratorElem = SubstituteMaybe(base.IteratorElem, sub)
			changed = changed || st.Small != small || st.IteratorElem != elem
		}
		changed = changed || len(instances) != known
	}
}

func sameFieldTypes(a, b []*Field) bool {
	if len(a) != len(b) {
		return false
	}
	for i := range a {
		if a[i].Type != b[i].Type {
			return false
		}
	}
	return true
}

func SubstituteMaybe(t Type, sub map[*TypeParam]Type) Type {
	if t == nil {
		return nil
	}
	return Substitute(t, sub)
}

func instanceSmall(st *Struct) bool {
	if st.Base == nil {
		return st.Small
	}
	if IsHandleType(st) || IsAtomic(st) || IsCollection(st) || IsCollectionView(st) || st.Base.Protocols["[dispose]"] != nil || CloneProtocol(st) != nil {
		return false
	}
	var small func(Type) bool
	small = func(t Type) bool {
		if o, ok := t.(*Optional); ok {
			return small(o.Elem)
		}
		return IsPrimitive(t) && !IsText(t) || t.Kind() == KEnum && IsCopy(t)
	}
	for _, f := range st.Fields {
		if !small(f.Type) {
			return false
		}
	}
	return true
}
