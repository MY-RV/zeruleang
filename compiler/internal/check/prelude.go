package check

import (
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// Nombres del preludio: no se pueden declarar.
var prelude = map[string]bool{"UTF": true, "Text": true, "Array": true, "Yield": true, "Async": true, "Result": true, "Error": true, "stdo": true, "stde": true, "stdi": true, "ref": true, "zr": true, "error": true, "Iterator": true, "Iterable": true, "Ordered": true, "Equatable": true, "Stringable": true}

// Cada programa registra sus propias implementaciones de Error.
func preludeError() *ir.Interface {
	i := &ir.Interface{Name: "Error", Vis: "pub", Explicit: true}
	i.Methods = []*ir.Func{{
		Name:     "errmsg",
		Owner:    i,
		Vis:      i.Vis,
		Ret:      ir.String,
		Receiver: &ir.Var{Name: "this", Type: i, Param: true},
	}}
	return i
}

func (c *checker) userName(name string) bool {
	return c.lookup(name) != nil || c.imports[name] || c.funcs[name] != nil || c.constants[name] != nil || c.structs[name] != nil || c.enums[name] != nil || c.interfaces[name] != nil || c.aliases[name] != nil || c.typeParams[name] != nil || c.concreteTypes[name] != nil
}

// languageName resolves an explicit global name independently of the prelude.
func (c *checker) languageName(x syntax.Expr) string {
	switch x := unparen(x).(type) {
	case *syntax.Ident:
		if name, ok := qualifiedType(x.Name); ok {
			return name
		}
		if !c.userName(x.Name) {
			return x.Name
		}
	case *syntax.Selector:
		if id, ok := unparen(x.X).(*syntax.Ident); ok && id.Name == "zr" && !x.Associated {
			return x.Name
		}
	}
	return ""
}

func (c *checker) inputCall(call *syntax.Call) (ir.Expr, bool) {
	sel, ok := call.Fun.(*syntax.Selector)
	if !ok || sel.Associated || c.languageName(sel.X) != "stdi" {
		return nil, false
	}
	if sel.Name != "line" {
		c.errf(sel.Pos, "stdi tiene line, no %s", sel.Name)
		return bad, true
	}
	if len(call.Args) != 0 {
		c.errf(call.Pos, "stdi.line() no recibe argumentos")
		return bad, true
	}
	return &ir.ReadLine{}, true
}

func qualifiedType(name string) (string, bool) {
	short, ok := strings.CutPrefix(name, "zr.")
	if !ok {
		return name, false
	}
	_, base := ir.Lookup(short)
	return short, base || prelude[short] && short != "zr"
}
