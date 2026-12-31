package rust

import (
	"encoding/json"
	"fmt"
	"reflect"
)

func futureTrait(path string) bool {
	switch path {
	case "core::future::future::Future", "core::future::into_future::IntoFuture":
		return true
	}
	return false
}
func fnTrait(path string) bool {
	switch path {
	case "core::ops::function::Fn", "core::ops::function::FnMut", "core::ops::function::FnOnce":
		return true
	}
	return false
}
func (s *signature) bounds(param string) []bound {
	bounds := s.parameters.bounds(param)
	if s.impl != nil {
		bounds = append(bounds, s.impl.bounds(param)...)
	}
	return bounds
}

func (d *document) futureBound(bounds []bound) (*pathRef, bool) {
	for _, b := range bounds {
		if b.Trait != nil && b.Trait.Modifier != "maybe" && futureTrait(d.path(b.Trait.Trait.ID)) {
			return &b.Trait.Trait, true
		}
	}
	return nil, false
}
func outputBinding(p *pathRef) json.RawMessage {
	if p.Args != nil {
		for _, c := range p.Args.Angle.Constraints {
			if c.Name == "Output" && c.Binding.Equality.Type != nil {
				return c.Binding.Equality.Type
			}
		}
	}
	return nil
}

// For a named return type, the Output definition lives on its trait impl.
// Substitute the actual type arguments from the function's return. A blanket
// IntoFuture impl for every Future adds no information to a concrete impl.
func (s *signature) futureOutput(raw json.RawMessage, depth int) (json.RawMessage, bool, error) {
	if depth > 24 {
		return nil, false, fmt.Errorf("recursive future type is unsupported")
	}
	t := asType(raw)
	d := s.lib.doc
	bounds := t.ImplTrait
	if t.Generic != "" {
		bounds = s.bounds(t.Generic)
	}
	if b, ok := d.futureBound(bounds); ok {
		out := outputBinding(b)
		if out == nil {
			return nil, false, fmt.Errorf("missing Output type for the future")
		}
		return out, true, nil
	}
	if t.Resolved == nil {
		return nil, false, nil
	}
	it := d.Index[id(t.Resolved.ID)]
	if it == nil {
		return nil, false, nil
	}
	if a := it.Inner.TypeAlias; a != nil {
		return s.futureOutput(substitute(a.Type, bindParams(a.Generics, typeArgs(t.Resolved))), depth+1)
	}
	n := it.nominal()
	if n == nil {
		return nil, false, nil
	}
	var output json.RawMessage
	for _, key := range n.Impls {
		imp := d.Index[id(key)]
		if imp == nil || imp.Inner.Impl == nil {
			continue
		}
		i := imp.Inner.Impl
		// rustdoc lists blanket impls under each applicable nominal: their
		// "for" is this nominal, but "blanket_impl" is the actual self type
		// (e.g. F in impl<F: Future> IntoFuture for F). Its projected
		// Output comes from the type's own Future impl.
		if i.Negative || i.Blanket != nil || i.Trait == nil || !futureTrait(d.path(i.Trait.ID)) {
			continue
		}
		self := asType(i.For).Resolved
		if self == nil || id(self.ID) != id(t.Resolved.ID) {
			continue
		}
		bindings := map[string]any{}
		switch matchType(typeTree(i.For), typeTree(raw), bindings) {
		case different:
			continue
		case uncertain:
			return nil, false, fmt.Errorf("generic arguments do not determine whether the return type implements Future or IntoFuture")
		}
		subst := map[string]json.RawMessage{"Self": raw}
		for name, bound := range bindings {
			subst[name], _ = json.Marshal(bound)
		}
		for _, aid := range i.Items {
			assoc := d.Index[id(aid)]
			if assoc != nil && assoc.Name == "Output" && assoc.Inner.AssocType != nil {
				next := substitute(assoc.Inner.AssocType.Type, subst)
				if len(next) == 0 || string(next) == "null" {
					return nil, false, fmt.Errorf("missing Output type for the implementation")
				}
				if output != nil && !reflect.DeepEqual(typeTree(output), typeTree(next)) {
					return nil, false, fmt.Errorf("several implementations define different Output types")
				}
				output = next
			}
		}
	}
	return output, output != nil, nil
}

// The callback can satisfy either a direct Fn bound or a library trait's
// blanket implementation for Fn. A future associated with the trait's call
// result tells the backend to wrap a synchronous zerulean function in async move.
func (s *signature) callback(bounds []bound) (bool, bool) {
	d := s.lib.doc
	var callable, async bool
	for _, b := range bounds {
		if b.Trait == nil || b.Trait.Modifier == "maybe" {
			continue
		}
		p := b.Trait.Trait
		if fnTrait(d.path(p.ID)) {
			callable = true
			if p.Args != nil && p.Args.Parens != nil {
				if _, ok, _ := s.futureOutput(p.Args.Parens.Output, 0); ok {
					async = true
				}
			}
			continue
		}
		trait := d.Index[id(p.ID)]
		if trait == nil || trait.Inner.Trait == nil {
			continue
		}
		tr := trait.Inner.Trait
		for _, iid := range tr.Implementations {
			it := d.Index[id(iid)]
			if it == nil || it.Inner.Impl == nil || it.Inner.Impl.Negative {
				continue
			}
			impl := it.Inner.Impl
			generic := asType(impl.For).Generic
			if generic == "" {
				continue
			}
			for _, bound := range impl.Generics.bounds(generic) {
				if bound.Trait == nil || !fnTrait(d.path(bound.Trait.Trait.ID)) {
					continue
				}
				callable = true
				args := bound.Trait.Trait.Args
				if args != nil && args.Parens != nil {
					out := asType(args.Parens.Output)
					if _, ok := d.futureBound(impl.Generics.bounds(out.Generic)); ok {
						async = true
					}
				}
			}
		}
		for _, method := range tr.Items {
			m := d.Index[id(method)]
			if m == nil || m.Inner.Function == nil {
				continue
			}
			var ret struct {
				Qualified *struct {
					Name     string
					SelfType rustType `json:"self_type"`
					Trait    pathRef
				} `json:"qualified_path"`
			}
			_ = json.Unmarshal(m.Inner.Function.Sig.Output, &ret)
			if ret.Qualified == nil || ret.Qualified.SelfType.Generic != "Self" || id(ret.Qualified.Trait.ID) != id(p.ID) {
				continue
			}
			for _, key := range tr.Items {
				assoc := d.Index[id(key)]
				if assoc != nil && assoc.Name == ret.Qualified.Name && assoc.Inner.AssocType != nil {
					if _, ok := d.futureBound(assoc.Inner.AssocType.Bounds); ok {
						async = true
					}
				}
			}
		}
	}
	return callable, async
}

// A specialized impl applies only when its self type matches the concrete
// return. Match nested type trees as well as repeated generic parameters.
// A specialization cannot settle whether Foo<T> is awaitable when T is unknown.
type match uint8

const (
	different match = iota
	uncertain
	same
)

func typeTree(raw json.RawMessage) any {
	var t any
	_ = json.Unmarshal(raw, &t)
	var normalize func(any)
	normalize = func(x any) {
		switch v := x.(type) {
		case map[string]any:
			if _, ok := v["id"]; ok {
				delete(v, "path")
				if args, ok := v["args"].(map[string]any); ok {
					if a, ok := args["angle_bracketed"].(map[string]any); ok && len(a) == 2 {
						types, _ := a["args"].([]any)
						cs, _ := a["constraints"].([]any)
						if len(types) == 0 && len(cs) == 0 {
							v["args"] = nil
						}
					}
				}
				if v["args"] == nil {
					delete(v, "args")
				}
			}
			for _, ch := range v {
				normalize(ch)
			}
		case []any:
			for _, ch := range v {
				normalize(ch)
			}
		}
	}
	normalize(t)
	return t
}
func matchType(formal, actual any, env map[string]any) match {
	pattern, _ := formal.(map[string]any)
	if name, ok := pattern["generic"].(string); ok {
		if v, bound := env[name]; bound {
			if reflect.DeepEqual(v, actual) {
				return same
			}
			return uncertain
		}
		env[name] = actual
		return same
	}
	if value, ok := actual.(map[string]any); ok && value["generic"] != nil {
		return uncertain
	}
	agreed := same
	switch f := formal.(type) {
	case map[string]any:
		a, ok := actual.(map[string]any)
		if !ok || len(a) != len(f) {
			return different
		}
		for k, v := range f {
			ch, ok := a[k]
			if !ok {
				return different
			}
			agreed = min(agreed, matchType(v, ch, env))
		}
	case []any:
		a, ok := actual.([]any)
		if !ok || len(a) != len(f) {
			return different
		}
		for i, v := range f {
			agreed = min(agreed, matchType(v, a[i], env))
		}
	default:
		if !reflect.DeepEqual(formal, actual) {
			return different
		}
	}
	return agreed
}
