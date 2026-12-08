package check

import (
	"sort"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func visibility(vis, fallback string) string {
	if vis == "" {
		return fallback
	}
	return vis
}

// CheckProgram registra todos los módulos antes de resolver firmas o cuerpos:
// los ciclos de imports no cambian la disponibilidad de los nombres.
func CheckProgram(files []*syntax.File) (*ir.Program, []syntax.Error) {
	prog := &ir.Program{}
	if len(files) == 0 {
		return prog, nil
	}
	cs := map[*syntax.File]*checker{}
	declarations := map[*syntax.File]map[string]ir.Declaration{}
	structDecls := map[*ir.Struct]*syntax.StructDecl{}
	funcDecls := map[*ir.Func]*syntax.FuncDecl{}
	methods := map[ir.Type]map[string]*ir.Func{}
	slots := map[*ir.Func][]paramSlot{}
	defaultActive := map[syntax.Expr]bool{}
	reserved := map[string]bool{}
	aliases := map[*ir.GroupDecl]*groupAlias{}
	for _, file := range files {
		m := &ir.Module{Path: file.Path}
		prog.Modules = append(prog.Modules, m)
		c := &checker{module: m, imports: map[string]bool{}, methods: methods, funcs: map[string]*ir.Func{}, fpos: map[string]syntax.Pos{}, depth: map[*ir.Var]int{}, structs: map[string]*ir.Struct{}, enums: map[string]*ir.Enum{}}
		c.defaultHelpers = map[syntax.Expr]*ir.Func{}
		c.aliases = map[string]*groupAlias{}
		c.aliasActive = map[string]bool{}
		c.slots = slots
		c.defaultActive = defaultActive
		c.reserved = reserved
		c.reserveSyntax(file)
		cs[file] = c
		declarations[file] = map[string]ir.Declaration{}
		for _, d := range file.Types {
			_, primitive := ir.Lookup(d.Name)
			if primitive || prelude[d.Name] || d.Name == "this" || declarations[file][d.Name] != nil {
				c.errf(d.Pos, "%s ya existe o está reservado", d.Name)
				continue
			}
			vis := visibility(d.Vis, "loc")
			if vis == "prv" {
				c.errf(d.Pos, "prv solo se usa en campos o métodos; usa loc")
			}
			decl := &ir.GroupDecl{Name: d.Name, Vis: vis, Module: m}
			a := &groupAlias{decl: decl, syntax: d.Type, owner: c}
			c.aliases[d.Name] = a
			aliases[decl] = a
			declarations[file][d.Name] = decl
		}
		for _, d := range file.Structs {
			_, primitive := ir.Lookup(d.Name)
			if primitive || prelude[d.Name] || d.Name == "this" || declarations[file][d.Name] != nil {
				c.errf(d.Pos, "%s ya existe o está reservado; usa otro nombre", d.Name)
				continue
			}
			vis := visibility(d.Vis, "loc")
			if vis == "prv" {
				c.errf(d.Pos, "prv solo se usa en campos o métodos; usa loc")
			}
			st := &ir.Struct{Name: d.Name, Vis: vis, Module: m}
			c.structs[d.Name] = st
			declarations[file][d.Name] = st
			structDecls[st] = d
			m.Structs = append(m.Structs, st)
			prog.Structs = append(prog.Structs, st)
		}
		c.enumHeaders(file, prog)
		for _, en := range m.Enums {
			declarations[file][en.Name] = en
		}
		for _, d := range file.Funcs {
			if d.Receiver != "" {
				continue
			}
			if c.aliases[d.Name] != nil {
				c.errf(d.Pos, "%s ya está reservado; usa otro nombre", d.Name)
				continue
			}
			_, primitive := ir.Lookup(d.Name)
			if primitive || prelude[d.Name] || d.Name == "this" || declarations[file][d.Name] != nil {
				c.errf(d.Pos, "%s ya existe o está reservado; usa otro nombre", d.Name)
				continue
			}
			vis := visibility(d.Vis, "loc")
			if vis == "prv" {
				c.errf(d.Pos, "prv solo se usa en campos o métodos; usa loc")
			}
			fn := &ir.Func{Name: d.Name, Vis: vis, Module: m, Ret: ir.Void}
			c.funcs[d.Name], c.fpos[d.Name], declarations[file][d.Name], funcDecls[fn] = fn, d.Pos, fn, d
			m.Funcs = append(m.Funcs, fn)
			prog.Funcs = append(prog.Funcs, fn)
		}
	}
	for _, file := range files {
		c := cs[file]
		for _, imp := range file.Imports {
			if imp.Target == nil {
				continue
			} // el driver informa errores de carga
			for _, name := range imp.Names {
				d := declarations[imp.Target][name.Name]
				if d == nil {
					c.errf(imp.Pos, "%s no existe en %s; revisa el nombre importado", name.Name, imp.Path)
					continue
				}
				if d.Visibility() != "itn" && d.Visibility() != "pub" {
					c.errf(imp.Pos, "%s es loc y no se puede importar; usa itn o pub", name.Name)
					continue
				}
				if name.Alias == "_" {
					c.module.Imports = append(c.module.Imports, ir.Import{Name: "_", Decl: d})
					continue
				}
				_, primitive := ir.Lookup(name.Alias)
				if declarations[file][name.Alias] != nil || c.imports[name.Alias] || primitive || prelude[name.Alias] || name.Alias == "this" {
					c.errf(imp.Pos, "%s ya existe en el módulo; renombra el import con as", name.Alias)
					continue
				}
				c.imports[name.Alias] = true
				c.module.Imports = append(c.module.Imports, ir.Import{Name: name.Alias, Decl: d})
				switch d := d.(type) {
				case *ir.GroupDecl:
					c.aliases[name.Alias] = aliases[d]
				case *ir.Struct:
					c.structs[name.Alias] = d
				case *ir.Enum:
					c.enums[name.Alias] = d
				case *ir.Func:
					c.funcs[name.Alias], c.fpos[name.Alias] = d, name.Pos
				}
			}
		}
	}
	for _, file := range files {
		c := cs[file]
		for _, st := range c.module.Structs {
			for _, d := range structDecls[st].Fields {
				if st.FieldByName(d.Name) != nil {
					c.errf(d.Pos, "campo %s repetido en %s", d.Name, st.Name)
					continue
				}
				t := c.resolveType(d.Type)
				if t.Kind() == ir.KGroup {
					c.errf(d.Pos, "un grupo no se guarda en campos; usa un struct")
					t = ir.Invalid
				}
				if d.Optional {
					t = ir.OptionalOf(t)
				}
				st.Fields = append(st.Fields, &ir.Field{Name: d.Name, Type: t, Fixed: d.Fixed, Optional: d.Optional, Vis: visibility(d.Vis, st.Vis)})
			}
			st.Small = true
			for _, f := range st.Fields {
				if !smallField(f.Type) {
					st.Small = false
				}
			}
		}
		for _, d := range file.Funcs {
			if d.Receiver == "" {
				continue
			}
			owner := c.ownerType(d.Receiver)
			if owner == nil {
				c.errf(d.Pos, "tipo desconocido %s", d.Receiver)
				continue
			}
			if owner.(ir.Declaration).DeclModule() != c.module {
				c.errf(d.Pos, "todavía no: métodos en tipos de otro archivo")
				continue
			}
			if en, ok := owner.(*ir.Enum); ok {
				if d.Associated && (d.Name == "values" || d.Name == "fromKey" || d.Name == "fromValue") {
					c.errf(d.Pos, "%s:%s ya está reservado por el enum; usa otro nombre", en.Name, d.Name)
					continue
				}
				if d.ReceiverMark != "" {
					c.errf(d.Pos, "los casos de %s se copian; quita la marca del receptor", en.Name)
				}
			}
			if methods[owner] == nil {
				methods[owner] = map[string]*ir.Func{}
			}
			if methods[owner][d.Name] != nil {
				c.errf(d.Pos, "%s ya existe en %s", d.Name, d.Receiver)
				continue
			}
			fn := &ir.Func{Name: d.Name, Owner: owner, Associated: d.Associated, Vis: visibility(d.Vis, owner.(ir.Declaration).Visibility()), Module: c.module, Ret: ir.Void}
			if !d.Associated {
				fn.Receiver = &ir.Var{Name: "this", Type: owner, Param: true, Mode: d.ReceiverMark}
			}
			methods[owner][d.Name], funcDecls[fn] = fn, d
			c.module.Funcs = append(c.module.Funcs, fn)
			prog.Funcs = append(prog.Funcs, fn)
		}
		for _, fn := range c.module.Funcs {
			d := funcDecls[fn]
			if d.Ret != nil {
				fn.Ret = c.resolveType(d.Ret)
			}
			c.signature(fn, d)
		}
	}
	for _, file := range files {
		c := cs[file]
		for _, d := range file.Types {
			a := c.aliases[d.Name]
			if a != nil && a.owner == c {
				t := c.resolveAlias(a)
				if t != ir.Invalid && t.Kind() != ir.KGroup {
					c.errf(d.Pos, "type necesita una forma de grupo: type %s = { campos }", d.Name)
				}
			}
		}
	}
	for _, file := range files {
		cs[file].enumDecls(file, prog)
	}
	for _, file := range files {
		c := cs[file]
		for _, d := range file.Types {
			a := c.aliases[d.Name]
			if a == nil || a.owner != c {
				continue
			}
			te, owner := c.groupSource(d.Type)
			g, ok := a.decl.Shape.(*ir.Group)
			if te != nil && ok {
				for i, f := range te.Fields {
					if f.Default != nil {
						x := c.defaultFrom(owner, nil, f.Default, g.Types[i])
						c.assignable(x, g.Types[i], f.Default.ExprPos())
					}
				}
			}
		}
	}
	// Una firma importada debe poder nombrar sus tipos desde el archivo que la usa.
	for _, file := range files {
		c := cs[file]
		for _, imp := range file.Imports {
			if imp.Target == nil {
				continue
			}
			for _, n := range imp.Names {
				if shape, ok := declarations[imp.Target][n.Name].(*ir.GroupDecl); ok && c.aliases[n.Alias] != nil {
					c.typeVisible(shape.Shape, imp.Pos)
				}
				if fn, ok := declarations[imp.Target][n.Name].(*ir.Func); ok && c.funcs[n.Alias] == fn {
					c.signatureVisible(fn, imp.Pos)
				}
			}
		}
	}

	// Los campos poseen sus valores: un ciclo no tiene tamaño finito.
	visiting, done := map[*ir.Struct]bool{}, map[*ir.Struct]bool{}
	var visit func(*ir.Struct)
	visit = func(st *ir.Struct) {
		if done[st] {
			return
		}
		visiting[st] = true
		for _, f := range st.Fields {
			if child, ok := layoutType(f.Type).(*ir.Struct); ok {
				if visiting[child] {
					for _, c := range cs {
						if c.module == st.Module {
							c.errf(structDecls[st].Pos, "%s contiene un ciclo de campos por valor; usa otro tipo", st.Name)
						}
					}
				} else {
					visit(child)
				}
			}
		}
		visiting[st], done[st] = false, true
	}
	for _, st := range prog.Structs {
		visit(st)
	}
	entry := cs[files[0]]
	for _, c := range cs {
		c.entry = entry.funcs["main"]
	}
	if main := entry.funcs["main"]; main == nil || main.Module != entry.module {
		entry.errf(syntax.Pos{Line: 1, Col: 1}, "falta main(): el programa arranca ahí")
	} else if d := funcDecls[main]; len(d.Params) > 0 || d.Ret != nil {
		entry.errf(d.Pos, "main() no recibe parámetros ni devuelve nada")
	}
	headerErrs := map[*checker][]syntax.Error{}
	for _, file := range files {
		c := cs[file]
		headerErrs[c] = append([]syntax.Error(nil), c.errs...)
	}
	for pass := 0; pass <= len(prog.Funcs); pass++ {
		changed := false
		for _, file := range files {
			c := cs[file]
			c.errs = append([]syntax.Error(nil), headerErrs[c]...)
			for _, fn := range c.module.Funcs {
				c.funcBody(fn, funcDecls[fn])
				if !fn.ValueOrError && valueOrError(fn) {
					fn.ValueOrError = true
					changed = true
				}
			}
		}
		if !changed {
			break
		}
	}
	for _, file := range files {
		prog.Funcs = append(prog.Funcs, cs[file].module.Defaults...)
	}
	var errs []syntax.Error
	for _, file := range files {
		errs = append(errs, cs[file].errs...)
	}
	sort.SliceStable(errs, func(i, j int) bool {
		a, b := errs[i], errs[j]
		if a.File != b.File {
			return a.File < b.File
		}
		return a.Pos.Line < b.Pos.Line || a.Pos.Line == b.Pos.Line && a.Pos.Col < b.Pos.Col
	})
	return prog, errs
}

func (c *checker) method(owner ir.Type, name string, associated bool) *ir.Func {
	if owner == nil {
		return nil
	}
	f := c.methods[owner][name]
	if f != nil && f.Associated == associated {
		return f
	}
	return nil
}

func (c *checker) memberVisible(vis string, owner ir.Type, p syntax.Pos, name string) bool {
	if vis == "prv" && (c.fn == nil || c.fn.Owner != owner) {
		c.errf(p, "%s es prv; úsalo solo dentro de los métodos de %s", name, owner.String())
		return false
	}
	if vis == "loc" && owner.(ir.Declaration).DeclModule() != c.module {
		c.errf(p, "%s es loc; usa itn o pub para acceder desde otro archivo", name)
		return false
	}
	return true
}

func (c *checker) typeVisible(t ir.Type, p syntax.Pos) bool {
	switch t := t.(type) {
	case *ir.Enum:
		if t.Module != c.module && t.Vis != "itn" && t.Vis != "pub" {
			c.errf(p, "el tipo %s es loc; usa itn o pub para exponerlo a otro archivo", t.Name)
			return false
		}
	case *ir.Struct:
		if t.Module != c.module && t.Vis != "itn" && t.Vis != "pub" {
			c.errf(p, "el tipo %s es loc; usa itn o pub para exponerlo a otro archivo", t.Name)
			return false
		}
	case *ir.Array:
		return c.typeVisible(t.Elem, p)
	case *ir.Optional:
		return c.typeVisible(t.Elem, p)
	case *ir.Group:
		for _, t := range t.Types {
			if !c.typeVisible(t, p) {
				return false
			}
		}
	case *ir.Tuple:
		for _, e := range t.Elems {
			if !c.typeVisible(e, p) {
				return false
			}
		}
	}
	return true
}
func (c *checker) signatureVisible(fn *ir.Func, p syntax.Pos) {
	c.typeVisible(fn.Ret, p)
	for _, param := range fn.Params {
		c.typeVisible(param.Type, p)
	}
}

func (c *checker) ownerType(name string) ir.Type {
	if st := c.structs[name]; st != nil {
		return st
	}
	if en := c.enums[name]; en != nil {
		return en
	}
	return nil
}
