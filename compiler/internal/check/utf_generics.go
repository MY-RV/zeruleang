package check

import "github.com/my-rv/zeruleang/compiler/internal/ir"

func erasedUTFSource(fn *ir.Func, source int) bool {
	if fn.Params[source].Type != ir.UTF {
		return false
	}
	p, ok := fn.Origin.Params[source].Type.(*ir.TypeParam)
	return ok && p.Has("UTF")
}
