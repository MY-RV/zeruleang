package check

import (
	"slices"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// EditorType conserva el tipo y su origen sin enlazar el programa revisado.
type EditorType struct {
	Kind                       ir.Kind
	Text, Name, Path, ArrayLen string
	Elem                       *EditorType
	Elems                      []*EditorType
	Names                      []string
}

// DeclarationSite distingue nombres que comparten la posición de una cabecera.
type DeclarationSite struct {
	Pos  syntax.Pos
	Name string
}

type FileTypes struct {
	Expressions  map[syntax.Expr]*EditorType
	Declarations map[DeclarationSite]*EditorType
}

type editorTypes struct {
	files     map[string]*checker
	cache     map[ir.Type]*EditorType
	functions map[*ir.Func]*EditorType
}

type editorFile struct {
	*FileTypes
	types      *editorTypes
	signatures map[*syntax.FuncDecl]*ir.Func
}

// CheckProgramWithPrelude revisa el preludio junto con los demás módulos.
func CheckProgramWithPrelude(files []*syntax.File, prelude *syntax.File) (*ir.Program, []syntax.Error) {
	return checkProgram(files, prelude, nil)
}

// CheckProgramWithTypes reúne los datos semánticos que pide el editor.
func CheckProgramWithTypes(files []*syntax.File, prelude *syntax.File, types map[string]*FileTypes) (*ir.Program, []syntax.Error) {
	if types == nil {
		return CheckProgramWithPrelude(files, prelude)
	}
	editor := &editorTypes{
		files:     map[string]*checker{},
		cache:     map[ir.Type]*EditorType{},
		functions: map[*ir.Func]*EditorType{},
	}
	program, diagnostics := checkProgram(files, prelude, editor)
	for path, c := range editor.files {
		c.collectHeaderTypes()
		types[path] = c.editor.FileTypes
	}
	return program, diagnostics
}

func (e *editorTypes) attach(c *checker) *checker {
	if e != nil {
		c.editor = &editorFile{
			FileTypes: &FileTypes{
				Expressions:  map[syntax.Expr]*EditorType{},
				Declarations: map[DeclarationSite]*EditorType{},
			},
			types:      e,
			signatures: map[*syntax.FuncDecl]*ir.Func{},
		}
		e.files[c.file.Path] = c
	}
	return c
}

func (e *editorTypes) reset() *editorTypes {
	if e != nil {
		clear(e.files)
		clear(e.cache)
		clear(e.functions)
	}
	return e
}

func (c *checker) expr(e syntax.Expr, want ir.Type) ir.Expr {
	x := c.checkedExpr(e, want)
	if c.editor != nil {
		c.editor.expression(e, x.Type())
		if call, ok := unparen(e).(*syntax.Call); ok {
			c.editor.callable(call.Fun, x)
		}
	}
	return x
}

func (c *checker) optionalExpr(e syntax.Expr) ir.Expr {
	x := c.checkedOptionalExpr(e)
	if c.editor != nil {
		c.editor.expression(e, x.Type())
	}
	return x
}

func (c *checker) stmt(s syntax.Stmt) ir.Stmt {
	out := c.checkedStmt(s)
	if c.editor != nil {
		c.editor.statement(s, out)
	}
	return out
}

func (f *editorFile) statement(s syntax.Stmt, out ir.Stmt) {
	switch s := s.(type) {
	case *syntax.ExprStmt:
		// Algunos bloques bajan directamente como sentencias.
		switch out := out.(type) {
		case *ir.ExprStmt:
			f.expression(s.X, out.X.Type())
		case ir.Expr:
			f.expression(s.X, out.Type())
		case *ir.Print:
			f.expression(s.X, ir.Void)
		}
	case *syntax.AssignStmt:
		switch out := out.(type) {
		case *ir.Assign:
			f.expression(s.Target, out.Var.Type)
		case *ir.FieldAssign:
			f.expression(s.Target, out.Target.Type())
		case *ir.IndexAssign:
			f.expression(s.Target, out.Target.Type())
		case *ir.PointerAssign:
			f.expression(s.Target, out.Target.Type())
		}
	}
}

func (f *editorFile) callable(fun syntax.Expr, x ir.Expr) {
	var typ *EditorType
	switch x := x.(type) {
	case *ir.Call:
		if x.Func != nil {
			typ = f.types.function(x.Func)
		}
	case *ir.Invoke:
		typ = f.types.snapshot(x.T)
	case *ir.OptionalCall:
		f.callable(fun, x.Body)
	case *ir.Some:
		f.callable(fun, x.X)
	case *ir.NumberWiden:
		f.callable(fun, x.X)
	case *ir.InterfaceValue:
		f.callable(fun, x.X)
	}
	if typ != nil {
		f.Expressions[fun] = typ
	}
}

func (f *editorFile) expression(e syntax.Expr, t ir.Type) {
	typ := f.types.snapshot(t)
	for e != nil {
		if typ != nil {
			f.Expressions[e] = typ
		} else {
			delete(f.Expressions, e)
		}
		p, ok := e.(*syntax.Paren)
		if !ok {
			return
		}
		e = p.X
	}
}

func (f *editorFile) declaration(pos syntax.Pos, name string, t ir.Type) {
	if name == "" || name == "_" || pos.Line == 0 {
		return
	}
	key := DeclarationSite{Pos: pos, Name: name}
	if typ := f.types.snapshot(t); typ != nil {
		f.Declarations[key] = typ
	} else {
		delete(f.Declarations, key)
	}
}

func (e *editorTypes) snapshot(t ir.Type) *EditorType {
	if t == nil || t == ir.Invalid {
		return nil
	}
	if out := e.cache[t]; out != nil {
		return out
	}
	out := &EditorType{Kind: t.Kind(), Text: t.String()}
	e.cache[t] = out
	if decl, ok := t.(ir.Declaration); ok {
		out.Name = decl.DeclName()
		if m := decl.DeclModule(); m != nil {
			out.Path = m.Path
		}
	}
	switch t := t.(type) {
	case *ir.Array:
		out.Elem = e.snapshot(t.Elem)
		if t.Len != nil {
			out.ArrayLen = t.Len.String()
		}
	case *ir.Tuple:
		out.Elems = e.snapshots(t.Elems)
	case *ir.Group:
		out.Names = slices.Clone(t.Names)
		out.Elems = e.snapshots(t.Types)
	case *ir.Optional:
		out.Elem = e.snapshot(t.Elem)
	case *ir.Result:
		out.Elem = e.snapshot(t.Elem)
	case *ir.Async:
		out.Elem = e.snapshot(t.Elem)
	case *ir.Iterator:
		out.Elem = e.snapshot(t.Elem)
	case *ir.Yield:
		out.Elem = e.snapshot(t.Elem)
	case *ir.Pointer:
		out.Elem = e.snapshot(t.Elem)
	case *ir.Exclusive:
		out.Elem = e.snapshot(t.Elem)
	case *ir.Function:
		out.Elem = e.snapshot(t.Ret)
	case *ir.Interface:
		if t.Lockeable || t.LockArg != nil {
			out.Path = ""
		}
	case *ir.Struct:
		if ir.IsCollection(t) {
			out.Elems = e.snapshots(t.Args)
		} else if ir.IsCollectionView(t) {
			out.Elem = e.snapshot(ir.CollectionElement(t))
			if out.Elem != nil {
				out.Text = "Iterable<" + out.Elem.Text + ">"
			}
		}
		if ir.IsAtomic(t) && len(t.Args) == 1 {
			out.Elem = e.snapshot(t.Args[0])
		}
		if t.EnumData && t.Module != nil {
			for _, en := range t.Module.Enums {
				if en.ValueType == t {
					out.Text, out.Name = en.Name, en.Name
					break
				}
			}
		}
	case *ir.Union:
		out.Name = t.Name
		if t.Module != nil {
			out.Path = t.Module.Path
		}
	}
	return out
}

func (e *editorTypes) snapshots(ts []ir.Type) []*EditorType {
	out := make([]*EditorType, len(ts))
	for i, t := range ts {
		out[i] = e.snapshot(t)
	}
	return out
}

func (e *editorTypes) function(fn *ir.Func) *EditorType {
	if t := e.functions[fn]; t != nil {
		return t
	}
	if fn.Ret == nil {
		return nil
	}
	for _, param := range fn.Params {
		if param == nil || param.Type == nil {
			return nil
		}
	}
	sig := ir.Function{Params: fn.Params, Ret: fn.Ret, BorrowedReturn: fn.BorrowedReturn}
	t := &EditorType{Kind: ir.KFunction, Text: sig.String(), Elem: e.snapshot(fn.Ret)}
	e.functions[fn] = t
	return t
}

func (c *checker) collectHeaderTypes() {
	f := c.editor
	for _, d := range c.file.Globals {
		if info := c.globals[d.Name]; info != nil {
			f.declaration(d.Pos, d.Name, info.v.Type)
		}
	}
	for _, d := range c.file.Constants {
		if value := c.constants[d.Name]; value != nil {
			f.declaration(d.Pos, d.Name, value.T)
		}
	}
	for _, d := range c.file.Structs {
		f.structTypes(d, c.structs[d.Name])
	}
	for _, d := range c.file.Enums {
		if en := c.enums[d.Name]; en != nil {
			f.declaration(d.Pos, d.Name, en)
			for _, item := range d.Cases {
				f.declaration(item.Pos, item.Name, en)
			}
			if data, ok := en.ValueType.(*ir.Struct); ok {
				f.fieldTypes(d.Fields, data)
			}
		}
	}
	for _, d := range c.file.Interfaces {
		if iface := c.interfaces[d.Name]; iface != nil {
			f.declaration(d.Pos, d.Name, iface)
		}
	}
	for _, d := range c.file.Types {
		if a := c.aliases[d.Name]; a != nil {
			f.declaration(d.Pos, d.Name, a.decl.Shape)
			if g, ok := a.decl.Shape.(*ir.Group); ok && d.Type != nil && d.Type.Group {
				f.groupTypes(d.Type.Fields, g)
			}
		}
	}
	for d, fn := range f.signatures {
		if t := f.types.function(fn); t != nil {
			f.Declarations[DeclarationSite{Pos: d.Pos, Name: d.Name}] = t
		}
		if fn.Receiver != nil {
			f.declaration(d.Pos, "this", fn.Receiver.Type)
		}
		for i, s := range c.slots[fn] {
			if s.group != nil {
				f.declaration(s.pos, s.name, s.group)
				if p := d.Params[i]; p.Type.Group {
					f.groupTypes(p.Type.Fields, s.group)
				}
			} else {
				f.declaration(s.pos, s.name, s.vars[0].Type)
			}
		}
	}
}

func (f *editorFile) groupTypes(fields []*syntax.Param, g *ir.Group) {
	for i, name := range g.Names {
		for _, field := range fields {
			if field.Name == name {
				f.declaration(field.Pos, name, g.Types[i])
				break
			}
		}
	}
}

func (f *editorFile) structTypes(d *syntax.StructDecl, st *ir.Struct) {
	if st != nil {
		f.declaration(d.Pos, d.Name, st)
		f.fieldTypes(d.Fields, st)
	}
}

func (f *editorFile) fieldTypes(fields []*syntax.FieldDecl, st *ir.Struct) {
	for _, d := range fields {
		if field := st.FieldByName(d.Name); field != nil {
			f.declaration(d.Pos, d.Name, field.Type)
		}
		if d.Anonymous != nil {
			f.structTypes(d.Anonymous, st.Children[d.Name])
		}
	}
}
