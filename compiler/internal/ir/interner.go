// Internado y cachés globales de tipos compuestos.
package ir

import (
	"fmt"
)

var exclusives = map[Type]*Exclusive{}

func ExclusiveOf(elem Type) *Exclusive {
	if exclusives[elem] == nil {
		exclusives[elem] = &Exclusive{Elem: elem}
	}
	return exclusives[elem]
}

var textUnits = map[Type]*TextUnitType{}

func TextUnit(t Type) Type {
	if _, generic := t.(*TypeParam); generic || t == UTF {
		if textUnits[t] == nil {
			textUnits[t] = &TextUnitType{Text: t}
		}
		return textUnits[t]
	}
	if t == Utf16 {
		return U16
	}
	if t == Utf32 {
		return Rune
	}
	return U8
}

var results = map[Type]*Result{}

func ResultOf(elem Type) *Result {
	if r := results[elem]; r != nil {
		return r
	}
	r := &Result{Elem: elem}
	results[elem] = r
	return r
}

// ResultPresence keeps the outer optional layer distinct from an optional payload.
func ResultPresence(elem Type) Type {
	if elem.Kind() != KOptional {
		return OptionalOf(elem)
	}
	if o := optionals[elem]; o != nil {
		return o
	}
	o := &Optional{Elem: elem}
	optionals[elem] = o
	return o
}

var (
	arrays    = map[Array]*Array{}
	optionals = map[Type]*Optional{}
	tuples    = map[string]*Tuple{}
)

// ArrayOf devuelve el tipo elem[] internado.
func ArrayOf(elem Type) *Array {
	return FixedArrayOf(elem, nil)
}

func FixedArrayOf(elem, length Type) *Array {
	key := Array{Elem: elem, Len: length}
	if a, ok := arrays[key]; ok {
		return a
	}
	arrays[key] = &key
	return &key
}

// OptionalOf devuelve el tipo elem? internado. T?? es T?.
func OptionalOf(elem Type) Type {
	if elem.Kind() == KOptional {
		return elem
	}
	if o, ok := optionals[elem]; ok {
		return o
	}
	o := &Optional{Elem: elem}
	optionals[elem] = o
	return o
}

// TupleOf devuelve la tupla internada.
func TupleOf(elems ...Type) *Tuple {
	key := ""
	for _, e := range elems {
		if n, ok := e.(ArrayLength); ok {
			key += ",#" + n.String()
		} else {
			key += fmt.Sprintf(",%p", e)
		}
	}
	if t, ok := tuples[key]; ok {
		return t
	}
	t := &Tuple{Elems: append([]Type(nil), elems...)}
	tuples[key] = t
	return t
}

var groups = map[string]*Group{}

func GroupOf(names []string, types []Type) *Group {
	key := ""
	for i, n := range names {
		key += fmt.Sprintf("%s:%p;", n, types[i])
	}
	if g := groups[key]; g != nil {
		return g
	}
	g := &Group{Names: append([]string(nil), names...), Types: append([]Type(nil), types...)}
	groups[key] = g
	return g
}

var iterators = map[string]*Iterator{}

func IteratorOf(elem Type, iterable bool) *Iterator {
	return iteratorOf(elem, iterable, false)
}

func TraversalOf(elem Type) *Iterator {
	return iteratorOf(elem, false, true)
}

func iteratorOf(elem Type, iterable, traversal bool) *Iterator {
	k := fmt.Sprintf("%p/%t/%t", elem, iterable, traversal)
	if t := iterators[k]; t != nil {
		return t
	}
	t := &Iterator{Elem: elem, Iterable: iterable, Traversal: traversal}
	iterators[k] = t
	return t
}

var functions = map[string]*Function{}

func FunctionOf(params []*Var, ret Type, mode string) *Function {
	return FunctionWithResult(params, ret, mode, false)
}

func FunctionWithResult(params []*Var, ret Type, mode string, borrowed bool) *Function {
	return functionWithResult(params, ret, mode, borrowed, false)
}

// Lending conserva separadas las firmas iguales con distinto origen del resultado.
func (t *Function) Lending() *Function {
	return functionWithResult(t.Params, t.Ret, t.Mode, t.BorrowedReturn, true)
}

func functionWithResult(params []*Var, ret Type, mode string, borrowed, capture bool) *Function {
	key := fmt.Sprintf("%s/%p/%t/%t", mode, ret, borrowed, capture)
	for _, p := range params {
		mode := p.Mode
		if p.Mode != "&" && IsPrimitive(p.Type) && !IsText(p.Type) {
			mode = ""
		}
		key += fmt.Sprintf("/%s:%p:%t:%s", mode, p.Type, p.Variadic, p.VariadicMode)
	}
	if t := functions[key]; t != nil {
		return t
	}
	ps := make([]*Var, len(params))
	for i, p := range params {
		q := &Var{Type: p.Type, Mode: p.Mode, Param: true, Variadic: p.Variadic, VariadicMode: p.VariadicMode}
		if p.Mode != "&" && IsPrimitive(p.Type) && !IsText(p.Type) {
			q.Mode = ""
		}
		_, q.Generic = p.Type.(*TypeParam)
		ps[i] = q
	}
	t := &Function{Params: ps, Ret: ret, Mode: mode, BorrowedReturn: borrowed}
	if capture {
		t.LendsCapture = true
		t.ReturnBorrow = &BorrowResult{Sources: []int{-1}, Capture: true}
	} else if borrowed {
		t.ReturnBorrow, t.CopyBorrowResult = SignatureBorrow(nil, ps)
	} else if LazyCursorElem(ret) != nil {
		// El cursor es propio, pero puede mantener vivo el préstamo de la entrada.
		if b, _ := SignatureBorrow(nil, ps); b != nil {
			b.Mixed = false
			b.Mutable = ps[b.Sources[0]].Mode == "&"
			t.CursorBorrow = b
		}
	}
	functions[key] = t
	return t
}
