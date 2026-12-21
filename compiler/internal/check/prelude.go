package check

import (
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// Nombres del preludio: no se pueden declarar.
var prelude = map[string]bool{"UTF": true, "Text": true, "Array": true, "Yield": true, "Async": true, "Thread": true, "Result": true, "Error": true, "stdo": true, "stde": true, "stdi": true, "zr": true, "error": true, "Iterator": true, "Iterable": true, "Ordered": true, "Equatable": true, "Stringable": true, "Integer": true, "Box": true, "Ref": true, "IRef": true, "VRef": true, "RefLock": true, "LockToken": true, "Lock": true, "LockKey": true, "ActiveLock": true, "LockOptions": true, "Lockeable": true, "MustLock": true, "Extern": true}

// sourcePrelude comparte declaraciones y registra si el programa las usa.
type sourcePrelude struct {
	structs map[string]*ir.Struct
	used    bool
}

func mentionsPrelude(file *syntax.File, names map[string]bool) bool {
	for _, d := range file.Structs {
		if names[d.Name] || names["zr."+d.Name] {
			return true
		}
	}
	return false
}

func (c *checker) namedStruct(name string) *ir.Struct {
	if st := c.structs[name]; st != nil {
		return st
	}
	if a := c.aliases[name]; a != nil {
		if st, ok := a.decl.Shape.(*ir.Struct); ok {
			return st
		}
	}
	if c.sourcePrelude != nil {
		st := c.sourcePrelude.structs[strings.TrimPrefix(name, "zr.")]
		if st != nil {
			c.sourcePrelude.used = true
		}
		return st
	}
	return nil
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
