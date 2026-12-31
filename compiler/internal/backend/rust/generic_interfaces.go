package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// Un solo trait por declaración. Sus instancias comparten los nombres de
// los métodos auxiliares, pero cada impl lleva los argumentos que cumple.
func interfaceBase(i *ir.Interface) *ir.Interface {
	if i.Base != nil && i.LockArg == nil {
		return i.Base
	}
	return i
}

func (e *emitter) interfaceType(i *ir.Interface) string {
	name := e.declarationName(interfaceBase(i))
	// Cada permiso de MustLock materializa su propio trait nativo. &T no
	// necesita Clone ni 'static, a diferencia de un argumento Rust ordinario.
	if i.LockArg != nil {
		return name
	}
	var args []string
	for _, p := range i.TypeParams {
		args = append(args, ident(p.Name))
	}
	for _, a := range i.Args {
		args = append(args, e.rustType(a, false))
	}
	if len(args) == 0 {
		return name
	}
	return name + "<" + strings.Join(args, ", ") + ">"
}

// En el trait, x: T pide &T, incluso si el método concreto recibe un
// número por valor. En sentido contrario un método genérico recibe &T.
func (e *emitter) interfaceParam(want, got *ir.Var) (string, string) {
	value := ident(got.Name)
	typ := e.paramType(got)
	if want.Generic && want.Mode != "*" {
		mark := "&"
		if want.Mode == "&" {
			mark = "&mut "
		}
		typ = mark + e.rustType(want.Type, false)
		if got.Mode == "" && !got.Generic && ir.IsCopy(got.Type) && got.Type.Kind() != ir.KStruct {
			value = "*" + value
		}
	} else if got.Generic && got.Mode == "" && ir.IsCopy(got.Type) && got.Type.Kind() != ir.KStruct {
		value = "&" + value
	}
	return typ, value
}

// Los parámetros de interfaz prestados añaden parámetros anónimos al
// final de la función Rust. Se infieren del argumento de cada llamada.
func borrowedInterfaceParam(p *ir.Var) bool {
	i, ok := p.Type.(*ir.Interface)
	return ok && i != ir.UTF && !ir.IsMemoryInterface(i) && p.Mode != "*"
}

func (e *emitter) callTypeArgs(f *ir.Func) string {
	if len(f.TypeArgs) == 0 {
		return ""
	}
	var args []string
	for _, a := range f.TypeArgs {
		args = append(args, e.rustType(a, false))
	}
	for _, p := range baseFunc(f).Params {
		if borrowedInterfaceParam(p) {
			args = append(args, "_")
		}
	}
	return "::<" + strings.Join(args, ", ") + ">"
}

// Un método que promete T presta el valor entero (&String, &Vec<_>,
// &Box<dyn ...>), aunque el método concreto preste una vista de su contenido.
func projectedGenericResult(f *ir.Func) bool {
	if f.Origin == nil {
		return false
	}
	pattern := baseFunc(f.Origin).Ret
	return pattern.Kind() == ir.KTypeParam && !ir.IsText(pattern) && f.Ret.Kind() != ir.KTypeParam &&
		(ir.IsText(f.Ret) || f.Ret.Kind() == ir.KArray || f.Ret.Kind() == ir.KInterface)
}
