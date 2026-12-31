package rust

import (
	"slices"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// La vida del dato dentro de Caja<&T> es distinta de la del préstamo
// de la caja. Rust permite omitirla en una entrada, pero no en un campo
// ni cuando el resultado conserva el argumento de tipo.
const argLifetime = "'zr_arg"

func projectedPlace(place string, t ir.Type) string {
	if _, ok := t.(*ir.Exclusive); ok {
		return "(*" + place + ")"
	}
	return place
}

func (e *emitter) exclusiveType(t *ir.Exclusive) string {
	prefix := "&"
	if e.argLifetime != "" {
		prefix += e.argLifetime + " "
	}
	return prefix + "mut " + e.rustType(t.Elem, false)
}

func (e *emitter) structDeclaration(st *ir.Struct) {
	params := e.genericParams(st.TypeParams)
	if ir.ContainsExclusive(st) {
		params = prependLifetimes(params, []string{argLifetime})
		e.argLifetime = argLifetime
		defer func() { e.argLifetime = "" }()
	}
	e.line("%sstruct %s%s {", visibility(st.Vis), e.declarationName(st), params)
	e.ind++
	for _, f := range st.Fields {
		e.line("%s%s: %s,", visibility(f.Vis), ident(f.Name), e.fieldType(st, f))
	}
	e.ind--
	e.line("}")
}

// Un método que copia T sigue necesitando Clone aunque el struct admita
// también instancias con &T. El límite pertenece a ese método.
func (e *emitter) methodBounds(f *ir.Func) string {
	st, ok := f.Owner.(*ir.Struct)
	if !ok || len(e.exclusiveParams) == 0 {
		return ""
	}
	var bounds []string
	for _, p := range st.TypeParams {
		if e.exclusiveParams[p] && slices.Contains(e.methodClones[f.Body], p) {
			bounds = append(bounds, ident(p.Name)+": ::std::clone::Clone + 'static")
		}
	}
	if len(bounds) == 0 {
		return ""
	}
	return " where " + strings.Join(bounds, ", ")
}

func (e *emitter) inherentImpl(owner ir.Type, params []*ir.TypeParam) {
	generic := e.genericParams(params)
	if ir.ContainsExclusive(owner) {
		generic = prependLifetimes(generic, []string{argLifetime})
		e.argLifetime = argLifetime
		defer func() { e.argLifetime = "" }()
	}
	e.line("impl%s %s {", generic, e.rustType(owner, false))
}
