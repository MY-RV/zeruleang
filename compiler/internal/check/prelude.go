package check

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
	"github.com/my-rv/zeruleang/compiler/stdlib"
)

// Nombres del preludio: no se pueden declarar.
var prelude = map[string]bool{"UTF": true, "Text": true, "Array": true, "Yield": true, "Async": true, "Thread": true, "Result": true, "Error": true, "stdo": true, "stde": true, "stdi": true, "stdp": true, "error": true, "Iterator": true, "Iterable": true, "Ordered": true, "Equatable": true, "Hashable": true, "Textable": true, "Integer": true, "Box": true}

// sourcePrelude comparte declaraciones y registra si el programa las usa.
type sourcePrelude struct {
	structs map[string]*ir.Struct
	used    bool
}

func mentionsPrelude(file *syntax.File, names map[string]bool) bool {
	for _, d := range file.Structs {
		if names[d.Name] {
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
	if prelude[name] {
		return c.sourcePrelude.lookup(name)
	}
	return nil
}

// Las palabras clave y el resultado compartido de una tarea usan la
// declaración original, aunque el archivo le haya dado otro nombre.
func (s *sourcePrelude) lookup(name string) *ir.Struct {
	if s == nil {
		return nil
	}
	st := s.structs[name]
	if st != nil {
		s.used = true
	}
	return st
}

func (c *checker) userName(name string) bool {
	return c.lookup(name) != nil || c.imports[name] != nil || c.funcs[name] != nil || c.constants[name] != nil || c.structs[name] != nil || c.enums[name] != nil || c.interfaces[name] != nil || c.aliases[name] != nil || c.typeParams[name] != nil || c.concreteTypes[name] != nil
}

// Los nombres importados conservan su identidad bajo un alias.
func (c *checker) languageName(x syntax.Expr) string {
	if id, ok := unparen(x).(*syntax.Ident); ok {
		if name := c.importedName(id.Name); name != "" {
			return name
		}
		if prelude[id.Name] && !c.userName(id.Name) {
			return id.Name
		}
	}
	return ""
}

func (c *checker) nameHint(pos syntax.Pos, name string) bool {
	if c.userName(name) {
		return false
	}
	if name == "Stringable" {
		c.errf(pos, "Stringable is now called Textable")
		return true
	}
	if module := stdlib.ModuleOf(name); module != "" {
		c.errf(pos, "unknown type %s; import it from %s", name, module)
		return true
	}
	if short, ok := strings.CutPrefix(name, "zr."); ok && !c.userName("zr") {
		if short == "Stringable" {
			short = "Textable"
		}
		if module := stdlib.ModuleOf(short); module != "" {
			c.errf(pos, "the zr. namespace no longer exists; import %s from %s and write it directly", short, module)
		} else if _, basic := ir.Lookup(short); basic || prelude[short] || c.userName(short) {
			c.errf(pos, "the zr. namespace no longer exists; write %s directly", short)
		} else {
			c.errf(pos, "unknown type %s; use a declared type without the zr. prefix", name)
		}
		return true
	}
	return false
}

func (c *checker) unknownType(pos syntax.Pos, name string) {
	if !c.nameHint(pos, name) {
		c.errf(pos, "unknown type %s", name)
	}
}

func (c *checker) inputCall(call *syntax.Call) (ir.Expr, bool) {
	sel, ok := call.Fun.(*syntax.Selector)
	if !ok || sel.Associated {
		return nil, false
	}
	switch c.languageName(sel.X) {
	case "stdp":
		return c.processCall(call, sel), true
	case "stdi":
	default:
		return nil, false
	}
	if sel.Name != "line" {
		c.errf(sel.Pos, "stdi has line, not %s", sel.Name)
		return bad, true
	}
	if len(call.Args) != 0 {
		c.errf(call.Pos, "stdi.line() takes no arguments")
		return bad, true
	}
	return &ir.ReadLine{}, true
}

func (c *checker) processCall(call *syntax.Call, sel *syntax.Selector) ir.Expr {
	var want ir.Type
	switch sel.Name {
	case "args":
		if len(call.Args) != 0 {
			c.errf(call.Pos, "stdp.args() takes no arguments")
			return bad
		}
		return &ir.ProcessCall{Name: sel.Name}
	case "env":
		want = ir.String
	case "exit":
		want = ir.I32
	default:
		c.errf(sel.Pos, "stdp has args, env and exit, not %s", sel.Name)
		return bad
	}
	if len(call.Args) != 1 {
		c.errf(call.Pos, "stdp.%s needs one argument", sel.Name)
		return bad
	}
	x := c.expr(call.Args[0], want)
	c.assignable(x, want, call.Args[0].ExprPos())
	if sel.Name == "exit" {
		c.st.dead = true
	}
	return &ir.ProcessCall{Name: sel.Name, Arg: x}
}
