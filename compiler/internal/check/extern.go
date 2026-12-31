package check

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/adapter"
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

const externPlacement = "Extern:new is only allowed as the value of a top-level constant"

func (c *checker) externNew(e syntax.Expr) (*syntax.Call, []*syntax.TypeExpr) {
	call, ok := unparen(e).(*syntax.Call)
	if !ok || call.HandleWord {
		return nil, nil
	}
	fun := call.Fun
	var types []*syntax.TypeExpr
	if app, ok := fun.(*syntax.TypeApply); ok {
		fun, types = app.X, app.Args
	}
	if sel, ok := fun.(*syntax.Selector); ok && sel.Associated && sel.Name == "new" && c.languageName(sel.X) == "Extern" {
		return call, types
	}
	return nil, nil
}

// El valor existe solo durante la revisión. Conservamos la firma y los
// argumentos de cada método, sin receptor ni implementación de la interfaz.
func (c *checker) bindExtern(d *syntax.ConstDecl, prog *ir.Program, decls map[*ir.Interface]*syntax.InterfaceDecl) {
	call, types := c.externNew(d.Value)
	if call == nil {
		return
	}
	v := c.constants[d.Name]
	info := c.constantDecls[v]
	if info == nil || info.syntax != d {
		return
	}
	v.Value = bad
	info.extern = map[string]*ir.Func{}
	if len(types) != 1 || len(call.Args) != 1 {
		c.errf(call.Pos, "use Extern:new<Interface>(\"library\")")
		return
	}
	te := types[0]
	iface := c.interfaces[te.Name]
	if iface == nil || len(iface.TypeParams) != 0 || len(te.Args) != 0 || te.Optional || te.Mark != "" {
		c.errf(te.Pos, "Extern:new needs a nongeneric interface")
		return
	}
	lit, ok := unparen(call.Args[0]).(*syntax.StringLit)
	if !ok || len(lit.Parts) != 1 || lit.Parts[0].Expr != nil || strings.TrimSpace(lit.Parts[0].Lit) == "" || strings.ContainsAny(lit.Parts[0].Lit, "\x00\r\n") {
		c.errf(call.Args[0].ExprPos(), "Extern:new needs the library name as a text literal")
		return
	}
	link := lit.Parts[0].Lit
	v.T = iface
	for _, m := range decls[iface].Methods {
		method := c.methods[iface][m.Name]
		if method == nil || len(c.slots[method]) != len(m.Params) {
			continue
		}
		if len(m.TypeParams) != 0 || len(m.ReceiverParams) != 0 || m.Protocol || m.ReceiverMark != "" {
			c.errf(call.Pos, "%s needs a C signature without generics or receiver marks", m.Name)
			continue
		}
		valid := true
		for i, p := range m.Params {
			if p.Variadic || p.Default != nil || p.Type.Mark != "" || c.slots[method][i].group != nil {
				c.errf(call.Pos, "%s needs C parameters without marks, argument groups, default values, or variadics", m.Name)
				valid = false
			}
		}
		for _, p := range method.Params {
			if !cType(p.Type, false, map[*ir.Struct]bool{}) {
				c.errf(call.Pos, "type %s of %s cannot cross into C", p.Type, m.Name)
				valid = false
			}
		}
		if c.borrowedResultType(m.Ret) || method.Ret != ir.Void && !cType(method.Ret, false, map[*ir.Struct]bool{}) {
			c.errf(call.Pos, "return type %s of %s cannot cross into C", method.Ret, m.Name)
			valid = false
		}
		if !valid {
			continue
		}
		fn := &ir.Func{
			Module: c.module, Name: m.Name, Params: method.Params, Ret: method.Ret,
			Body: &ir.Block{}, UnsafeLevel: ir.UnsafeUnstructured,
			Bridge: &adapter.CFunction{Symbol: m.Name, Link: link},
		}
		c.slots[fn] = c.slots[method]
		info.extern[m.Name] = fn
		prog.Funcs = append(prog.Funcs, fn)
	}
}

func (c *checker) externMethod(sel *syntax.Selector) (*ir.Func, bool) {
	id, ok := unparen(sel.X).(*syntax.Ident)
	if !ok || sel.Associated {
		return nil, false
	}
	info := c.constantDecls[c.constants[id.Name]]
	if info == nil || info.extern == nil {
		return nil, false
	}
	return info.extern[sel.Name], true
}

func cType(t ir.Type, behindPointer bool, seen map[*ir.Struct]bool) bool {
	switch t := t.(type) {
	case *ir.Optional:
		p, ok := t.Elem.(*ir.Pointer)
		return ok && cType(p.Elem, true, seen)
	case *ir.Pointer:
		return cType(t.Elem, true, seen)
	case *ir.Struct:
		if t.COpaque {
			return behindPointer
		}
		if !t.Attrs.LayoutC || t.Protocols["[dispose]"] != nil || len(t.Fields) == 0 || len(t.TypeParams) != 0 || t.Base != nil {
			return false
		}
		if seen[t] {
			return true
		}
		seen[t] = true
		for _, f := range t.Fields {
			if !cType(f.Type, false, seen) {
				return false
			}
		}
		return true
	default:
		return t == ir.Bool || ir.IsNumeric(t)
	}
}
