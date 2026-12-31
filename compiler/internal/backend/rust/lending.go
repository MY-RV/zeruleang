package rust

import (
	"slices"
	"strconv"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// Un parámetro que solo aparece como resultado de la función guardada
// no necesita Clone. Conservamos el límite si otro campo lo requiere.
func (e *plan) planLentParams(st *ir.Struct) {
	for _, p := range st.TypeParams {
		lent := false
		for _, field := range st.Fields {
			if f, ok := field.Type.(*ir.Function); ok && f.LendsCapture && f.Ret == p {
				lent = true
			} else if slices.Contains(implementationParams(field.Type), p) {
				lent = false
				break
			}
		}
		if lent {
			if e.lentParams == nil {
				e.lentParams = map[*ir.TypeParam]bool{}
			}
			e.lentParams[p] = true
		}
	}
}

// Una copia en el cuerpo o el paso a otro genérico sí puede exigir Clone.
func (e *plan) requireClone(t ir.Type) {
	if len(e.lentParams) != 0 {
		for _, p := range implementationParams(t) {
			delete(e.lentParams, p)
		}
	}
}

// El objeto borra el tipo concreto del entorno, pero conserva en la firma
// de call la relación entre el préstamo del objeto y el resultado.
func (e *emitter) lendingSupport() {
	e.line("")
	e.line("mod %s {", e.lendingModule)
	e.ind++
	e.line("pub(crate) struct Stored<E, F> { pub env: E, pub f: F }")
	for _, mode := range []string{"", "&"} {
		name, mut := lendingTrait(mode)
		e.line("pub(crate) trait %s<A, R> {", name)
		e.line("    fn call(&%sself, args: A) -> &R;", mut)
		e.line("}")
		e.line("impl<E, A, R, F: Fn(&%sE, A) -> &R> %s<A, R> for Stored<E, F> {", mut, name)
		e.line("    fn call(&%sself, args: A) -> &R { (self.f)(&%sself.env, args) }", mut, mut)
		e.line("}")
	}
	e.ind--
	e.line("}")
}

func lendingTrait(mode string) (string, string) {
	if mode == "&" {
		return "LendMut", "mut "
	}
	return "Lend", ""
}

func (e *emitter) lendingBound(t *ir.Function) string {
	trait, _ := lendingTrait(t.Mode)
	var params []string
	for _, p := range t.Params {
		params = append(params, e.paramType(p))
	}
	args := callbackTuple(params)
	binder := ""
	if strings.Contains(args, "&") || strings.Contains(args, "UtfView<'_>") {
		binder = "for<'cb> "
		args = strings.ReplaceAll(args, "&", "&'cb ")
		args = strings.ReplaceAll(args, "UtfView<'_>", "UtfView<'cb>")
	}
	return binder + "crate::" + e.lendingModule + "::" + trait + "<" + args + ", " + e.rustType(t.Ret, false) + ">"
}

type capturedField struct {
	source ir.Expr
	name   string
}

func (e *emitter) capturedField(x ir.Expr) *ir.VarRef {
	for i := len(e.captureFields) - 1; i >= 0; i-- {
		field := e.captureFields[i]
		if ir.SameSharedKey(field.source, x) {
			return &ir.VarRef{Var: &ir.Var{Name: field.name, Type: x.Type()}}
		}
	}
	return nil
}

// La función no captura variables Rust. Cada lugar se mueve una vez al
// entorno, antes de sustituir sus usos dentro del cuerpo de la arrow.
func (e *emitter) lendingEnvironment(a *ir.Arrow) func([]string, string) string {
	env := e.fresh("env")
	typ := e.generatedName("ZrEnv")
	var params, types, values []string
	for i, cap := range a.Captures {
		params = append(params, "C"+strconv.Itoa(i))
		types = append(types, e.rustType(cap.Value.Type(), false))
		values = append(values, e.expr(cap.Value, owned))
	}
	for i, cap := range a.Captures {
		name := env + "." + strconv.Itoa(i)
		if cap.Path != "" {
			e.captureFields = append(e.captureFields, capturedField{cap.Value, name})
		} else {
			e.captureNames[cap.Var], e.captureOwned[cap.Var] = name, true
		}
	}
	return func(ps []string, body string) string {
		_, mut := lendingTrait(a.T.Mode)
		var args []string
		for _, p := range a.Func.Params {
			args = append(args, e.paramType(p))
		}
		shape := strings.Join(params, ", ")
		fieldType := typ + "<" + strings.Join(types, ", ") + ">"
		fn := e.fresh("lend")
		sig := "for<'env> fn(&'env " + mut + fieldType + ", " + callbackTuple(args) + ") -> &'env " + e.rustType(a.T.Ret, false)
		return strings.TrimSpace(e.buffered(func() {
			e.line("{")
			e.ind++
			e.line("struct %s<%s>(%s);", typ, shape, shape)
			e.line("let %s: %s = |%s, %s| %s;", fn, sig, env, e.awaitableParameters(a.Func.Params, ps), strings.ReplaceAll(body, "\n", "\n    "))
			e.line("::std::boxed::Box::new(crate::%s::Stored { env: %s(%s), f: %s }) as %s",
				e.lendingModule, typ, strings.Join(values, ", "), fn, e.functionObjectType(a.T, a.ThreadSafe))
			e.ind--
			e.line("}")
		}))
	}
}

// El entorno siempre presta el valor entero, incluso cuando un T genérico
// se concreta en String o Vec. La proyección ocurre en el sitio de uso.
func (e *emitter) lendingResult(code string, t ir.Type, c ctx) string {
	if c == viewStorage {
		return code
	}
	if ir.IsCopy(t) {
		return "(*(" + code + "))"
	}
	if ir.IsText(t) || t.Kind() == ir.KArray || t.Kind() == ir.KInterface {
		code = e.callbackProjection("("+code+")", t)
	}
	if c == owned {
		return e.ownView(code, t)
	}
	return code
}
