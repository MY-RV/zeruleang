package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func handleHint(t ir.Type) string {
	switch ir.HandleName(t) {
	case "Ref":
		return "; to write, use lock r.write { r.write.v = … }, and to read, use lock r.read { … r.read.v … }"
	case "VRef":
		return "; to read, use lock r.read { … r.read.v … }"
	case "IRef":
		return "; read the contents with .v"
	}
	return ""
}

func (c *checker) legacyAutolock(arg syntax.Expr) bool {
	tuple, ok := unparen(arg).(*syntax.TupleExpr)
	if !ok || len(tuple.Elems) != 2 {
		return false
	}
	options := tuple.Elems[1]
	if brace, ok := unparen(options).(*syntax.BraceValue); ok {
		options = brace.Group
	}
	for _, field := range c.optionFields(options) {
		if field.Name == "autolock" {
			c.errf(field.Pos, "autolock no longer exists; use lock on the .read or .write gate")
			return true
		}
	}
	return false
}

func (c *checker) checkRefValue(t ir.Type, pos syntax.Pos) bool {
	switch t := t.(type) {
	case *ir.Async:
		c.errf(pos, "a task cannot be stored in Ref; use iref t to share it")
		return false
	case *ir.TypeParam:
		c.paramUses[parameterUse{fn: c.cloneOwner, param: t, use: boxRef}] = true
	}
	return true
}
