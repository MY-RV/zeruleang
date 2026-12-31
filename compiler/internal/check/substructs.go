package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func (c *checker) substructHeaders(parent *ir.Struct, decl *syntax.StructDecl, prog *ir.Program, decls map[*ir.Struct]*syntax.StructDecl) {
	for _, field := range decl.Fields {
		if field.Anonymous == nil {
			continue
		}
		name := parent.Name + "." + field.Name
		if c.structs[name] != nil {
			c.errf(field.Pos, "duplicate field %s in %s", field.Name, parent.Name)
			field.Type = &syntax.TypeExpr{Pos: field.Pos, Name: name}
			continue
		}
		child := &ir.Struct{Name: name, Vis: parent.Vis, Module: parent.Module, Parent: parent, Protocols: map[string]*ir.Func{}}
		used := map[string]bool{}
		var visit func(*syntax.TypeExpr)
		var fields func([]*syntax.FieldDecl)
		visit = func(t *syntax.TypeExpr) {
			if t == nil {
				return
			}
			used[t.Name] = true
			visit(t.Elem)
			for _, a := range t.Args {
				visit(a)
			}
			for _, a := range t.Union {
				visit(a)
			}
			for _, a := range t.Elems {
				visit(a)
			}
			for _, f := range t.Fields {
				visit(f.Type)
			}
		}
		fields = func(fs []*syntax.FieldDecl) {
			for _, f := range fs {
				visit(f.Type)
				if f.Anonymous != nil {
					fields(f.Anonymous.Fields)
				}
			}
		}
		fields(field.Anonymous.Fields)
		parents := map[*ir.TypeParam]bool{}
		for _, p := range parent.TypeParams {
			parents[p] = true
		}
		for before := -1; before != len(used); {
			before = len(used)
			for _, item := range c.pendingBounds {
				for n, p := range item.ps {
					if parents[p] && used[p.Name] {
						for _, bound := range item.ds[n].Constraints {
							visit(bound)
						}
					}
				}
			}
		}
		for _, p := range parent.TypeParams {
			if used[p.Name] {
				child.TypeParams = append(child.TypeParams, p)
			}
		}
		if parent.Children == nil {
			parent.Children = map[string]*ir.Struct{}
		}
		parent.Children[field.Name] = child
		field.Anonymous.Name = name
		field.Anonymous.Vis = parent.Vis
		nullable := field.Type != nil && field.Type.Optional
		field.Type = &syntax.TypeExpr{Pos: field.Pos, Name: name, Optional: nullable}
		c.structs[name] = child
		decls[child] = field.Anonymous
		parent.Module.Structs = append(parent.Module.Structs, child)
		prog.Structs = append(prog.Structs, child)
		c.substructHeaders(child, field.Anonymous, prog, decls)
	}
}
func (c *checker) importSubstructs(alias string, parent *ir.Struct) {
	for name, child := range parent.Children {
		path := alias + "." + name
		c.structs[path] = child
		c.importSubstructs(path, child)
	}
}

func (c *checker) inferStructField(pattern ir.Type, value syntax.Expr, sub map[*ir.TypeParam]ir.Type) {
	expr := unparen(value)
	if o, ok := pattern.(*ir.Optional); ok {
		c.inferStructField(o.Elem, expr, sub)
		return
	}
	var fs []syntax.FieldValue
	switch e := expr.(type) {
	case *syntax.BraceValue:
		fs = e.Group.Fields
	case *syntax.GroupLit:
		fs = e.Fields
	}
	if st, ok := pattern.(*ir.Struct); ok && fs != nil {
		for _, f := range fs {
			if field := st.FieldByName(f.Name); field != nil {
				c.inferStructField(field.Type, f.Value, sub)
			}
		}
		return
	}
	if array, ok := pattern.(*ir.Array); ok {
		if lit, yes := expr.(*syntax.ArrayLit); yes {
			for _, e := range lit.Elems {
				c.inferStructField(array.Elem, e, sub)
			}
			return
		}
	}
	inferType(pattern, c.typeHint(expr), sub)
}
