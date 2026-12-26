package ir

import "reflect"

// Walk entra en las flechas sin seguir referencias a símbolos ni tipos.
func Walk(root any, visit func(any) bool) {
	WalkOptions{}.Walk(root, visit)
}

type WalkOptions struct {
	Globals         bool // Visitar también la variable del módulo y su inicializador.
	SkipArrowBodies bool
}

func (opts WalkOptions) Walk(root any, visit func(any) bool) {
	var walk func(reflect.Value)
	walk = func(v reflect.Value) {
		if !v.IsValid() {
			return
		}
		switch v.Kind() {
		case reflect.Interface:
			if !v.IsNil() {
				walk(v.Elem())
			}
		case reflect.Pointer:
			if v.IsNil() {
				return
			}
			switch v.Interface().(type) {
			case Type, *Var, *Func, *Module, *EnumCase:
				return
			case *Global:
				if !opts.Globals {
					return
				}
			}
			if visit(v.Interface()) {
				if arrow, ok := v.Interface().(*Arrow); ok && !opts.SkipArrowBodies {
					walk(reflect.ValueOf(arrow.Func.Body))
				}
				walk(v.Elem())
			}
		case reflect.Struct:
			for i := 0; i < v.NumField(); i++ {
				walk(v.Field(i))
			}
		case reflect.Slice:
			for i := 0; i < v.Len(); i++ {
				walk(v.Index(i))
			}
		}
	}
	walk(reflect.ValueOf(root))
}
