package rust

import "github.com/my-rv/zeruleang/compiler/internal/ir"

// Una función que solo conoce T a través de una manija no necesita T: Clone.
// Una llamada genérica puede volver a exigirlo. Propagamos ese requisito
// también entre funciones que se llaman entre sí.
func (e *plan) planHandleParams(funcs []*ir.Func) {
	e.handleParams = map[*ir.TypeParam]bool{}
	dependencies := map[*ir.TypeParam][]*ir.TypeParam{}
	for _, f := range funcs {
		if f.Owner != nil || f.Body == nil || f.Bridge != nil {
			continue
		}
		for _, p := range f.TypeParams {
			if p.Numeric || !handleParamSignature(f, p) {
				continue
			}
			ok := true
			ir.Walk(f.Body, func(node any) bool {
				switch x := node.(type) {
				case *ir.Let:
					ok = ok && !exposesHandleParam(x.Var.Type, p)
				case *ir.Call:
					dependencies[p] = append(dependencies[p], handleParamCallee(x.Func, p)...)
				case *ir.FuncRef:
					dependencies[p] = append(dependencies[p], handleParamCallee(x.Func, p)...)
				}
				if x, isExpr := node.(ir.Expr); isExpr {
					ok = ok && !exposesHandleParam(x.Type(), p)
				}
				return ok
			})
			e.handleParams[p] = ok
		}
	}
	for changed := true; changed; {
		changed = false
		for p, callees := range dependencies {
			if !e.handleParams[p] {
				continue
			}
			for _, callee := range callees {
				if !e.handleParams[callee] && !e.lentParams[callee] {
					delete(e.handleParams, p)
					changed = true
					break
				}
			}
		}
	}
}

func handleParamSignature(f *ir.Func, p *ir.TypeParam) bool {
	if exposesHandleParam(f.Ret, p) {
		return false
	}
	behindHandle := handleParamElement(f.Ret) == p
	for _, param := range f.Params {
		if exposesHandleParam(param.Type, p) {
			return false
		}
		behindHandle = behindHandle || handleParamElement(param.Type) == p
	}
	return behindHandle
}

func handleParamCallee(f *ir.Func, p *ir.TypeParam) []*ir.TypeParam {
	var required []*ir.TypeParam
	base := baseFunc(f)
	for i, arg := range f.TypeArgs {
		if i < len(base.TypeParams) && exposesHandleParam(arg, p) {
			required = append(required, base.TypeParams[i])
		}
	}
	return required
}

func handleParamElement(t ir.Type) ir.Type {
	if ir.IsHandleType(t) {
		return ir.ProjectedType(t.(*ir.Struct).Args[0])
	}
	return nil
}

func exposesHandleParam(t ir.Type, p *ir.TypeParam) bool {
	return ir.ContainsOwned(t, func(t ir.Type) bool {
		switch t := t.(type) {
		case *ir.Struct:
			if elem := handleParamElement(t); elem != nil {
				return elem != p && exposesHandleParam(elem, p)
			}
			for _, arg := range t.Args {
				if exposesHandleParam(arg, p) {
					return true
				}
			}
		case *ir.Function:
			if exposesHandleParam(t.Ret, p) {
				return true
			}
			for _, param := range t.Params {
				if exposesHandleParam(param.Type, p) {
					return true
				}
			}
		case *ir.Array:
			return exposesHandleParam(t.Len, p)
		case *ir.Exclusive:
			return exposesHandleParam(t.Elem, p)
		case *ir.Pointer:
			return exposesHandleParam(t.Elem, p)
		case *ir.Uninit:
			return exposesHandleParam(t.Elem, p)
		case *ir.Async:
			return exposesHandleParam(t.Elem, p)
		case *ir.Yield:
			return exposesHandleParam(t.Elem, p)
		case *ir.Iterator:
			return exposesHandleParam(t.Elem, p)
		}
		return t == p
	})
}
