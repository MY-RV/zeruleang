package rust

import (
	"fmt"
	"slices"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

type truthRequirements struct {
	conditions map[*ir.TypeParam]bool
	bindings   map[*ir.TypeParam][]ir.Type
}

func (r *truthRequirements) recordCondition(t ir.Type) {
	switch t := t.(type) {
	case *ir.TypeParam:
		if !ir.IsText(t) && !t.Has("Ordered") {
			if r.conditions == nil {
				r.conditions = map[*ir.TypeParam]bool{}
			}
			r.conditions[t] = true
		}
	case *ir.Optional:
		r.recordCondition(t.Elem)
	}
}

func (r *truthRequirements) bind(params []*ir.TypeParam, args []ir.Type) {
	if len(args) == 0 {
		return
	}
	if r.bindings == nil {
		r.bindings = map[*ir.TypeParam][]ir.Type{}
	}
	for i, p := range params {
		if i < len(args) && args[i] != nil && !p.Numeric && args[i] != p {
			r.bindings[p] = append(r.bindings[p], args[i])
		}
	}
}

func (r *truthRequirements) recordCall(f *ir.Func) {
	origin := baseFunc(f)
	r.bind(origin.TypeParams, f.TypeArgs)
	r.bind(origin.ReceiverParams, f.ReceiverArgs)
}

// Un límite de condición alcanza también a los parámetros que se
// reenvían a la función y a los tipos concretos con que se instancia.
func (r *truthRequirements) resolve(seen map[ir.Type]bool) map[ir.Type]bool {
	if len(r.conditions) == 0 {
		return nil
	}
	for t := range seen {
		switch t := t.(type) {
		case *ir.Struct:
			if t.Base != nil {
				r.bind(t.Base.TypeParams, t.Args)
			}
		case *ir.Interface:
			if t.Base != nil {
				r.bind(t.Base.TypeParams, t.Args)
			}
		}
	}
	types := map[ir.Type]bool{}
	var demand func(ir.Type)
	demand = func(t ir.Type) {
		if types[t] {
			return
		}
		types[t] = true
		switch t := t.(type) {
		case *ir.TypeParam:
			for _, arg := range r.bindings[t] {
				demand(arg)
			}
			for _, member := range t.ListMembers() {
				demand(member)
			}
		case *ir.Optional:
			demand(t.Elem)
		}
	}
	for p := range r.conditions {
		demand(p)
	}
	return types
}

// Toda unidad UTF es verdadera. El límite permite comprobarla cuando
// Rust solo conoce el tipo asociado Source::Unit.
func (e *emitter) textTruthBounds(runtime string) string {
	if !e.truthUnits {
		return runtime
	}
	const bound = "type Unit: Copy + std::fmt::Display + PartialEq"
	return strings.ReplaceAll(runtime, bound, bound+" + crate::"+e.truthTrait)
}

type truthImpl struct {
	params string
	typ    string
	union  *ir.Union
}

func (e *emitter) truthSupport() {
	if e.truthTrait == "" {
		return
	}
	trait := e.truthTrait
	e.line("")
	e.line("pub(crate) trait %s { fn truth(&self) -> bool { true } }", trait)
	e.line("impl %s for bool { fn truth(&self) -> bool { *self } }", trait)
	e.line("impl<T: %s> %s for ::std::option::Option<T> {", trait, trait)
	e.line("    fn truth(&self) -> bool { self.as_ref().is_some_and(T::truth) }")
	e.line("}")
	e.emitTruthImpls(nil)
}

func (e *emitter) emitTruthImpls(home *ir.Module) {
	if e.truthTrait == "" {
		return
	}
	trait := e.truthTrait
	impls := map[string]truthImpl{}
	for t := range e.truthTypes {
		if truthHome(t) != home {
			continue
		}
		impl := e.truthImpl(t)
		if impl.typ != "" {
			impls[impl.typ] = impl
		}
	}
	if home == nil && e.truthUnits {
		for _, typ := range []string{"u8", "u16", "char"} {
			impls[typ] = truthImpl{typ: typ}
		}
		if e.usesGenericUTF {
			typ := "crate::" + e.textModule + "::UtfUnit"
			impls[typ] = truthImpl{typ: typ}
		}
	}
	var names []string
	for name := range impls {
		names = append(names, name)
	}
	slices.Sort(names)
	for _, name := range names {
		impl := impls[name]
		if impl.union != nil {
			e.line("impl %s for %s { fn truth(&self) -> bool { %s } }", trait, name, e.choiceTruth(impl.union, "self", nil))
		} else {
			e.line("impl%s %s for %s {}", impl.params, trait, name)
		}
	}
}

// Los tipos privados reciben su impl dentro del módulo que los declara.
func truthHome(t ir.Type) *ir.Module {
	switch t := t.(type) {
	case *ir.Enum:
		return t.Module
	case *ir.Union:
		return t.Module
	case *ir.Struct:
		if t.Base != nil {
			t = t.Base
		}
		if t.RustPath == "" && !ir.IsHandleType(t) && !ir.IsAtomic(t) {
			if t.Module != nil && !inlineModule(t.Module) {
				return t.Module
			}
		}
	}
	return nil
}

func (e *emitter) truthImpl(t ir.Type) truthImpl {
	switch t := t.(type) {
	case *ir.TypeParam, *ir.Optional:
		return truthImpl{}
	case *ir.Union:
		return truthImpl{typ: e.rustType(t, false), union: t}
	case *ir.Function:
		return truthImpl{params: "<T: ?Sized>", typ: "::std::boxed::Box<T>"}
	case *ir.Interface:
		if t != ir.UTF {
			return truthImpl{params: "<T: ?Sized>", typ: "::std::boxed::Box<T>"}
		}
	case *ir.Array:
		if t.Len != nil {
			return truthImpl{params: "<T, const N: usize>", typ: "[T; N]"}
		}
		return truthImpl{params: "<T>", typ: "::std::vec::Vec<T>"}
	case *ir.Tuple:
		return tupleTruthImpl(len(t.Elems))
	case *ir.Group:
		return tupleTruthImpl(len(t.Types))
	case *ir.Exclusive:
		return truthImpl{params: "<T: ?Sized>", typ: "&mut T"}
	case *ir.Result:
		return truthImpl{params: "<T, E>", typ: "::std::result::Result<T, E>"}
	case *ir.Async:
		return truthImpl{params: "<T>", typ: "crate::zr_rt::Task<T>"}
	case *ir.Yield:
		return truthImpl{params: "<'a, T>", typ: "crate::zr_rt::Yield<'a, T>"}
	case *ir.Pointer:
		return truthImpl{params: "<T>", typ: "::zrrt::pointer::Ptr<T>"}
	case *ir.Uninit:
		return truthImpl{params: "<T>", typ: "::zrrt::raw::Uninit<T>"}
	case *ir.Owner:
		return truthImpl{params: "<T, M: ::zrrt::owner::Memory + Copy>", typ: "::zrrt::owner::Owned<T, M>"}
	case *ir.Iterator:
		name := "Iterator"
		if t.Iterable {
			name = "Iterable"
		} else if t.Traversal {
			name = "Traversal"
		}
		return truthImpl{params: "<T: 'static>", typ: "crate::" + e.iteratorRuntime + name + "<T>"}
	case *ir.Struct:
		if ir.IsAtomic(t) {
			return truthImpl{params: "<T: ::zrrt::atomic::Value>", typ: "::zrrt::atomic::Atomic<T>"}
		}
		if ir.IsHandleType(t) {
			typ := e.rustType(t, false)
			return truthImpl{params: "<T>", typ: typ[:strings.IndexByte(typ, '<')] + "<T>"}
		}
		if t.Base != nil {
			t = t.Base
		}
		params := e.genericParams(t.TypeParams)
		if ir.ContainsExclusive(t) {
			params = prependLifetimes(params, []string{"'zr_arg"})
			e.argLifetime = "'zr_arg"
			defer func() { e.argLifetime = "" }()
		}
		return truthImpl{params: params, typ: e.rustType(t, false)}
	case *ir.TextUnitType:
		// Source::Unit is concrete for each built-in encoding.
		switch t.Text {
		case ir.String:
			return truthImpl{typ: "u8"}
		case ir.Utf16:
			return truthImpl{typ: "u16"}
		case ir.Utf32:
			return truthImpl{typ: "char"}
		}
		return truthImpl{}
	}
	if t == ir.Bool || t == ir.Invalid {
		return truthImpl{}
	}
	return truthImpl{typ: e.rustType(t, false)}
}

func tupleTruthImpl(arity int) truthImpl {
	if arity == 0 {
		return truthImpl{typ: "()"}
	}
	params := make([]string, arity)
	for i := range params {
		params[i] = fmt.Sprintf("T%d", i)
	}
	return truthImpl{params: "<" + strings.Join(params, ", ") + ">", typ: tupleCode(params)}
}
