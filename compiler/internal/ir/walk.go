package ir

import "reflect"

// Walk visits IR nodes, never following references to symbols or types.
func Walk(root any, visit func(any) bool) {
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
			case Type, *Global, *Var, *Func, *Module, *EnumCase:
				return
			}
			if visit(v.Interface()) {
				if arrow, ok := v.Interface().(*Arrow); ok {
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
