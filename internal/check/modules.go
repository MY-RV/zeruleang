package check

import (
	"sort"
	"strings"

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
	return CheckProgramWithExternals(files, nil)
}

func CheckProgramWithExternals(files []*syntax.File, external map[string]*ir.ExternalModule) (*ir.Program, []syntax.Error) {
	prog := &ir.Program{}
	if len(files) == 0 {
		return prog, nil
	}
	cs := map[*syntax.File]*checker{}
	declarations := map[*syntax.File]map[string]ir.Declaration{}
	structDecls := map[*ir.Struct]*syntax.StructDecl{}
	funcDecls := map[*ir.Func]*syntax.FuncDecl{}
	references := &variadicReferences{decls: funcDecls, owners: map[*ir.Module]*checker{}, cache: map[variadicReferenceKey]*ir.Func{}}
	methods := map[ir.Type]map[string]*ir.Func{}
	slots := map[*ir.Func][]paramSlot{}
	defaultActive := map[syntax.Expr]bool{}
	reserved := map[string]bool{}
	aliases := map[*ir.GroupDecl]*groupAlias{}
	unionTypes := map[string]*ir.Union{}
	constantDecls := map[*ir.ExternalConstant]*constantInfo{}
	interfaceDecls := map[*ir.Interface]*syntax.InterfaceDecl{}
	for _, file := range files {
		m := &ir.Module{Path: file.Path, Package: file.Package, Positions: map[ir.Stmt]ir.SourcePos{}}
		prog.Modules = append(prog.Modules, m)
		c := &checker{module: m, imports: map[string]bool{}, methods: methods, funcs: map[string]*ir.Func{}, fpos: map[string]syntax.Pos{}, depth: map[*ir.Var]int{}, structs: map[string]*ir.Struct{}, enums: map[string]*ir.Enum{}}
		c.variadicRefs = references
		references.owners[m] = c
		c.constants = map[string]*ir.ExternalConstant{}
		c.constantDecls = constantDecls
		c.interfaces = map[string]*ir.Interface{}
		c.unionTypes = unionTypes
		c.defaultHelpers = map[syntax.Expr]*ir.Func{}
		c.aliases = map[string]*groupAlias{}
		c.aliasActive = map[string]bool{}
		c.slots = slots
		c.defaultActive = defaultActive
		c.reserved = reserved
		c.headers = true
		c.extensions = map[ir.Type]map[string]*ir.Func{}
		c.typeParams = map[string]*ir.TypeParam{}
		c.reserveSyntax(file)
		cs[file] = c
		declarations[file] = map[string]ir.Declaration{}
		for _, d := range file.Types {
			_, primitive := ir.Lookup(d.Name)
			if primitive || prelude[d.Name] || d.Name == "this" || d.Name == "Self" || declarations[file][d.Name] != nil {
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

		for _, d := range file.Interfaces {
			if declarations[file][d.Name] != nil || prelude[d.Name] && !builtinConstraintName(d.Name) || d.Name == "Self" || d.Name == "this" {
				c.errf(d.Pos, "%s ya existe o está reservado", d.Name)
				continue
			}
			if _, ok := ir.Lookup(d.Name); ok {
				c.errf(d.Pos, "%s ya existe o está reservado", d.Name)
				continue
			}
			i := &ir.Interface{Name: d.Name, Module: m, Vis: visibility(d.Vis, "loc"), Explicit: d.Explicit}
			if i.Vis == "prv" {
				c.errf(d.Pos, "prv solo se usa en campos o métodos; usa loc")
			}
			c.interfaces[d.Name] = i
			declarations[file][d.Name] = i
			interfaceDecls[i] = d
			m.Interfaces = append(m.Interfaces, i)
			prog.Interfaces = append(prog.Interfaces, i)
		}
		for _, d := range file.Structs {
			_, primitive := ir.Lookup(d.Name)
			if primitive || prelude[d.Name] || d.Name == "this" || d.Name == "Self" || declarations[file][d.Name] != nil {
				c.errf(d.Pos, "%s ya existe o está reservado; usa otro nombre", d.Name)
				continue
			}
			vis := visibility(d.Vis, "loc")
			if vis == "prv" {
				c.errf(d.Pos, "prv solo se usa en campos o métodos; usa loc")
			}
			st := &ir.Struct{Name: d.Name, Vis: vis, Module: m, Protocols: map[string]*ir.Func{}}
			st.TypeParams = c.makeTypeParams(d.TypeParams)
			c.typeParams = nil
			c.structs[d.Name] = st
			declarations[file][d.Name] = st
			structDecls[st] = d
			m.Structs = append(m.Structs, st)
			prog.Structs = append(prog.Structs, st)
			c.substructHeaders(st, d, prog, structDecls)
		}
		c.enumHeaders(file, prog)
		for _, en := range m.Enums {
			declarations[file][en.Name] = en
		}

		for _, d := range file.Constants {
			_, primitive := ir.Lookup(d.Name)
			if primitive || prelude[d.Name] || d.Name == "this" || d.Name == "Self" || declarations[file][d.Name] != nil {
				c.errf(d.Pos, "%s ya existe o está reservado; usa otro nombre", d.Name)
				continue
			}
			vis := visibility(d.Vis, "loc")
			if vis == "prv" {
				c.errf(d.Pos, "prv solo se usa en campos o métodos; usa loc")
			}
			v := &ir.ExternalConstant{Name: d.Name, Module: m, Vis: vis, T: ir.Invalid}
			c.constants[d.Name], declarations[file][d.Name] = v, v
			constantDecls[v] = &constantInfo{owner: c, syntax: d}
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
			if primitive || prelude[d.Name] || d.Name == "this" || d.Name == "Self" || declarations[file][d.Name] != nil {
				c.errf(d.Pos, "%s ya existe o está reservado; usa otro nombre", d.Name)
				continue
			}
			vis := visibility(d.Vis, "loc")
			if vis == "prv" {
				c.errf(d.Pos, "prv solo se usa en campos o métodos; usa loc")
			}
			fn := &ir.Func{Name: d.Name, Vis: vis, Module: m, Ret: ir.Void}
			fn.TypeParams = c.makeTypeParams(d.TypeParams)
			c.typeParams = nil
			c.funcs[d.Name], c.fpos[d.Name], declarations[file][d.Name], funcDecls[fn] = fn, d.Pos, fn, d
			m.Funcs = append(m.Funcs, fn)
			prog.Funcs = append(prog.Funcs, fn)
		}
	}
	for _, file := range files {
		c := cs[file]
		for _, imp := range file.Imports {
			if strings.HasPrefix(imp.Path, "zr:") {
				c.standardImport(imp, declarations[file])
				continue
			}
			if imp.Extend {
				continue
			}
			ext := external[imp.Path]
			if imp.Target == nil && ext == nil {
				continue
			} // el driver informa errores de carga
			if ext != nil {
				for owner, set := range ext.Methods {
					if methods[owner] == nil {
						methods[owner] = map[string]*ir.Func{}
					}
					for name, fn := range set {
						methods[owner][name] = fn
						for _, p := range fn.Params {
							if len(slots[fn]) < len(fn.Params) {
								slots[fn] = append(slots[fn], paramSlot{vars: []*ir.Var{p}})
							}
						}
					}
				}
			}
			for _, name := range imp.Names {
				d := declarations[imp.Target][name.Name]
				if ext != nil {
					d = ext.Declarations[name.Name]
				}
				if d == nil {
					c.errf(imp.Pos, "%s no existe en %s; revisa el nombre importado", name.Name, imp.Path)
					continue
				}
				if d.Visibility() == "itn" && imp.Target != nil && imp.Target.Package != file.Package {
					c.errf(imp.Pos, "%s es itn del otro paquete; usa pub para exportarlo", name.Name)
					continue
				}
				if d.Visibility() != "itn" && d.Visibility() != "pub" {
					c.errf(imp.Pos, "%s es loc y no se puede importar; usa itn o pub", name.Name)
					continue
				}
				if ext != nil {
					if fn, ok := d.(*ir.Func); ok && slots[fn] == nil {
						for _, p := range fn.Params {
							slots[fn] = append(slots[fn], paramSlot{vars: []*ir.Var{p}})
						}
					}
					for owner, set := range ext.TraitMethods[d] {
						if c.extensions[owner] == nil {
							c.extensions[owner] = map[string]*ir.Func{}
						}
						for n, fn := range set {
							if old := c.extensions[owner][n]; old != nil && old != fn && c.methods[owner][n] == nil {
								c.errf(imp.Pos, "más de un método externo %s aplica a %s; importa solo un trait", n, owner)
								continue
							}
							c.extensions[owner][n] = fn
							if slots[fn] == nil {
								for _, p := range fn.Params {
									slots[fn] = append(slots[fn], paramSlot{vars: []*ir.Var{p}})
								}
							}
						}
					}
				}
				if name.Alias == "_" {
					c.module.Imports = append(c.module.Imports, ir.Import{Name: "_", Decl: d})
					continue
				}
				_, primitive := ir.Lookup(name.Alias)
				_, ifaceImport := d.(*ir.Interface)
				if declarations[file][name.Alias] != nil || c.imports[name.Alias] || primitive || prelude[name.Alias] && !(ifaceImport && builtinConstraintName(name.Alias)) || name.Alias == "this" || name.Alias == "Self" {
					c.errf(imp.Pos, "%s ya existe en el módulo; renombra el import con as", name.Alias)
					continue
				}
				c.imports[name.Alias] = true
				c.module.Imports = append(c.module.Imports, ir.Import{Name: name.Alias, Decl: d})
				switch d := d.(type) {
				case *ir.ExternalConstant:
					c.constants[name.Alias] = d
				case *ir.ExternalTrait: // Its methods are available only in this module.
				case *ir.Interface:
					c.interfaces[name.Alias] = d
				case *ir.GroupDecl:
					c.aliases[name.Alias] = aliases[d]
				case *ir.Struct:
					c.structs[name.Alias] = d
					c.importSubstructs(name.Alias, d)
				case *ir.Enum:
					c.enums[name.Alias] = d
				case *ir.Func:
					c.funcs[name.Alias], c.fpos[name.Alias] = d, name.Pos
				}
			}
		}
	}
	for _, file := range files {
		cs[file].resolveBounds()
	}
	for _, file := range files {
		c := cs[file]

		for _, i := range c.module.Interfaces {
			c.interfaceSignatures(i, interfaceDecls[i])
		}
		for _, st := range c.module.Structs {
			c.typeParams = map[string]*ir.TypeParam{}
			for _, p := range st.TypeParams {
				c.typeParams[p.Name] = p
			}
			for _, te := range structDecls[st].Interfaces {
				if i, ok := c.resolveType(te).(*ir.Interface); ok {
					st.Interfaces = append(st.Interfaces, i)
				} else {
					c.errf(te.Pos, "%s no es una interface", te.Name)
				}
			}

			for _, d := range structDecls[st].Fields {
				if st.FieldByName(d.Name) != nil {
					c.errf(d.Pos, "campo %s repetido en %s", d.Name, st.Name)
					continue
				}
				t := c.resolveType(d.Type)
				if t.Kind() == ir.KGroup {
					c.errf(d.Pos, "un space no se guarda en campos; usa un struct")
					t = ir.Invalid
				}
				if d.Optional {
					t = ir.OptionalOf(t)
				}
				st.Fields = append(st.Fields, &ir.Field{Name: d.Name, Type: t, Fixed: d.Fixed, Optional: d.Optional, Vis: visibility(d.Vis, st.Vis)})
			}
			st.Small = true
			st.CopyGeneric = len(st.TypeParams) > 0
			for _, f := range st.Fields {
				if !smallField(f.Type) {
					st.Small = false
				}
				if !genericCopyField(f.Type) {
					st.CopyGeneric = false
				}
			}
		}
		c.typeParams = nil
		for _, d := range file.Funcs {
			if d.Receiver == "" {
				continue
			}
			c.typeParams = map[string]*ir.TypeParam{}
			receiverParams := c.makeTypeParams(d.ReceiverParams)
			owner := c.ownerType(d.Receiver)
			if owner == nil {
				c.errf(d.Pos, "tipo desconocido %s", d.Receiver)
				continue
			}
			if st, ok := owner.(*ir.Struct); ok && len(d.ReceiverArgs) > 0 {
				valid := len(d.ReceiverArgs) == len(st.TypeParams)
				if valid {
					for i, a := range d.ReceiverArgs {
						if a.Name != st.TypeParams[i].Name || len(a.Args) > 0 {
							valid = false
						}
					}
				}
				if !valid {
					c.errf(d.Pos, "todavía no: especializar el receptor; usa los parámetros de %s", st.Name)
					continue
				}
			}
			extension := true
			fallback := "itn"
			if decl, ok := owner.(ir.Declaration); ok {
				extension = decl.DeclModule() != c.module
				fallback = decl.Visibility()
			}
			if owner.Kind() == ir.KInterface {
				extension = true
			}
			if extension && !strings.HasSuffix(file.Path, ".ext.zr") {
				c.errf(d.Pos, "las extensiones van en un archivo .ext.zr")
			}
			if extension && (d.Associated || d.Protocol) {
				c.errf(d.Pos, "una extensión no declara métodos asociados ni protocolos")
				continue
			}
			if extension {
				fallback = "itn"
			}
			table := methods
			if extension {
				table = c.extensions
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
			if table[owner] == nil {
				table[owner] = map[string]*ir.Func{}
			}
			if table[owner][d.Name] != nil {
				c.errf(d.Pos, "%s ya existe en %s", d.Name, d.Receiver)
				continue
			}
			fn := &ir.Func{ReceiverParams: receiverParams, Name: d.Name, Owner: owner, Associated: d.Associated, Vis: visibility(d.Vis, fallback), Module: c.module, Ret: ir.Void, Extension: extension, Protocol: d.Protocol}
			c.typeParams = c.functionTypes(fn)
			fn.TypeParams = c.makeTypeParams(d.TypeParams)
			if !d.Associated {
				fn.Receiver = &ir.Var{Name: "this", Type: selfType(owner), Param: true, Mode: d.ReceiverMark}
			}
			table[owner][d.Name], funcDecls[fn] = fn, d
			if d.Protocol {
				if st, ok := owner.(*ir.Struct); ok {
					if d.Name == "[dispose]" {
						st.Small = false
						st.CopyGeneric = false
					}
					st.Protocols[d.Name] = fn
				}
			}
			c.module.Funcs = append(c.module.Funcs, fn)
			prog.Funcs = append(prog.Funcs, fn)
		}
	}
	for _, file := range files {
		cs[file].resolveBounds()
	}
	for _, file := range files {
		c := cs[file]
		for _, st := range c.module.Structs {
			c.validateStructLayout(st, structDecls[st].Pos)
		}
	}

	for _, file := range files {
		c := cs[file]
		for _, fn := range c.module.Funcs {
			c.fn = fn
			c.typeParams = c.functionTypes(fn)
			d := funcDecls[fn]
			if d.Ret != nil {
				fn.Ret = c.resolveType(d.Ret)
			}
			c.signature(fn, d)
			if fn.Name == "next" && len(fn.Params) == 0 {
				if opt, ok := fn.Ret.(*ir.Optional); ok {
					if st, ok := fn.Owner.(*ir.Struct); ok {
						st.IteratorElem = opt.Elem
					}
				}
			}
			if fn.Protocol {
				c.protocolSignature(fn, d.Pos)
			}
		}
		c.fn = nil
		c.typeParams = nil
	}
	for _, file := range files {
		c := cs[file]
		for _, imp := range file.Imports {
			if !imp.Extend || imp.Target == nil {
				continue
			}
			target := cs[imp.Target]
			for _, n := range imp.Names {
				found := false
				for owner, ms := range target.extensions {
					fn := ms[n.Name]
					if fn == nil || fn.Module != target.module {
						continue
					}
					found = true
					if fn.Vis != "itn" && fn.Vis != "pub" {
						c.errf(n.Pos, "la extensión %s es loc; usa itn o pub", n.Name)
						continue
					}
					c.signatureVisible(fn, n.Pos)
					if c.extensions[owner] == nil {
						c.extensions[owner] = map[string]*ir.Func{}
					}
					if n.Alias == "_" {
						continue
					}
					if c.extensions[owner][n.Alias] != nil || methods[owner][n.Alias] != nil {
						c.errf(n.Pos, "la extensión %s choca con otro método; renómbrala con as", n.Alias)
						continue
					}
					c.extensions[owner][n.Alias] = fn
				}
				if !found {
					c.errf(n.Pos, "%s no es una extensión de %s; usa import para declaraciones", n.Name, imp.Path)
				}
			}
		}
	}

	for _, file := range files {
		c := cs[file]
		for _, fn := range c.module.Funcs {
			if fn.Name == "[iterator]" && c.iterElement(fn.Ret, false) == nil {
				c.errf(funcDecls[fn].Pos, "[iterator] debe devolver un Iterator<T>; agrega next(): T? al retorno")
			}
		}
	}
	ir.RefreshInstances()
	for _, file := range files {
		c := cs[file]
		c.headers = false
		for _, p := range c.pending {
			c.checkConstraints(p.ps, p.args, p.pos)
		}
		c.pending = nil
	}

	for _, file := range files {
		c := cs[file]
		for _, d := range file.Types {
			a := c.aliases[d.Name]
			if a != nil && a.owner == c {
				t := c.resolveAlias(a)
				if t != ir.Invalid && t.Kind() != ir.KGroup && t.Kind() != ir.KUnion {
					c.errf(d.Pos, "type necesita una forma de space o una unión: type %s = { campos } o A | B", d.Name)
				}
			}
		}
	}
	for _, file := range files {
		c := cs[file]
		for _, st := range c.module.Structs {
			for _, i := range st.Interfaces {
				c.conforms(st, i, structDecls[st].Pos, true)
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
			if imp.Target == nil || imp.Extend {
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
			for _, child := range layoutStructs(f.Type) {
				if visiting[child] {
					for _, c := range cs {
						if c.module == st.Module {
							decl := structDecls[st]
							if decl == nil && st.Base != nil {
								decl = structDecls[st.Base]
							}
							if decl == nil {
								continue
							}
							c.errf(decl.Pos, "%s contiene un ciclo de campos por valor; usa otro tipo", st.Name)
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
	} else if d := funcDecls[main]; len(d.Params) > 0 || d.Ret != nil || len(d.TypeParams) > 0 {
		entry.errf(d.Pos, "main() no recibe parámetros ni tipos ni devuelve nada")
	}
	for _, file := range files {
		for _, d := range file.Constants {
			if constant := cs[file].constants[d.Name]; constant != nil {
				cs[file].resolveConstant(constant)
			}
		}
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
			c.concreteChanged = false
			c.taskPositions = map[ir.Expr]syntax.Pos{}
			for _, fn := range c.module.Funcs {
				c.funcBody(fn, funcDecls[fn])
				if !fn.ValueOrError && valueOrError(fn) {
					fn.ValueOrError = true
					changed = true
				}
			}
			if c.concreteChanged {
				changed = true
			}
		}
		for i := 0; i < len(references.helpers); i++ {
			helper := references.helpers[i]
			inner := *helper.owner
			inner.errs = nil
			inner.concreteTypes = helper.types
			inner.concreteChanged = false
			inner.funcBody(helper.fn, helper.decl)
			for _, diagnostic := range inner.errs {
				duplicate := false
				for _, prior := range helper.owner.errs {
					duplicate = duplicate || prior == diagnostic
				}
				if !duplicate {
					helper.owner.errs = append(helper.owner.errs, diagnostic)
				}
			}
			if !helper.fn.ValueOrError && valueOrError(helper.fn) {
				helper.fn.ValueOrError = true
				changed = true
			}
			changed = changed || inner.concreteChanged
			for task, pos := range inner.taskPositions {
				helper.owner.taskPositions[task] = pos
			}
		}
		if !changed {
			break
		}
	}
	for _, helper := range references.helpers {
		helper.owner.module.Funcs = append(helper.owner.module.Funcs, helper.fn)
		prog.Funcs = append(prog.Funcs, helper.fn)
		funcDecls[helper.fn] = helper.decl
	}
	for _, file := range files {
		prog.Funcs = append(prog.Funcs, cs[file].module.Defaults...)
	}
	for _, file := range files {
		cs[file].taskWarnings(cs[file].module.Funcs)
	}
	ir.InferWaits(prog)
	for _, file := range files {
		cs[file].checkSharedWaits()
	}
	for _, file := range files {
		c := cs[file]
		for _, fn := range c.module.Funcs {
			if fn.Waits && (fn.Protocol || fn.Name == "next" && fn.Owner != nil) {
				c.errf(funcDecls[fn].Pos, "todavía no: este protocolo espera; espera primero en una función normal")
			}
			if fn.Waits && fn.Owner != nil {
				for _, iface := range prog.Interfaces {
					for _, methods := range iface.MethodSets {
						for _, method := range methods {
							for method.Origin != nil {
								method = method.Origin
							}
							if method == fn {
								c.errf(funcDecls[fn].Pos, "todavía no: métodos que esperan mediante interfaces; usa el tipo concreto sin interface")
							}
						}
					}
				}
			}
			ir.Walk(fn.Body, func(node any) bool {
				switch value := node.(type) {
				case *ir.TaskCall:
					if value.Call != nil && value.Call.Func.CursorBorrow != nil {
						c.errf(c.taskPositions[value], "la tarea no puede devolver un iterador con un préstamo de sus argumentos; recórrelo dentro de la tarea")
					}
				case *ir.Arrow:
					if ir.Waits(value.Func.Body) {
						c.errf(syntax.Pos{Line: value.Line, Col: value.Col}, "todavía no: arrow que espera; usa una función nombrada con async")
					}
				case *ir.FuncRef:
					if ir.FuncWaits(value.Func) {
						c.errf(syntax.Pos{Line: value.Line, Col: value.Col}, "todavía no: valor de función que espera; llama la función por su nombre")
					}
				}
				if d, ok := node.(*ir.Defer); ok && ir.Waits(d.Body) {
					c.errf(funcDecls[fn].Pos, "todavía no: defer que espera; espera antes de registrar la limpieza")
				}
				return true
			})
		}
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
	for _, file := range files {
		prog.Unions = append(prog.Unions, cs[file].module.Unions...)
	}
	return prog, errs
}

func (c *checker) method(owner ir.Type, name string, associated bool) *ir.Func {
	if !associated {
		if tp, ok := owner.(*ir.TypeParam); ok {
			for _, b := range tp.Constraints {
				if b.Interface != nil {
					if f := c.constraintMethod(tp, b.Interface, name); f != nil {
						return f
					}
					continue
				}
				ret := ir.Type(nil)
				mode := ""
				if b.Name == "Iterable" && name == "[iterator]" {
					ret = ir.IteratorOf(b.Elem, false)
				}
				if b.Name == "Iterator" && name == "next" {
					ret = ir.OptionalOf(b.Elem)
					mode = "&"
				}
				if ret != nil {
					return &ir.Func{Name: name, Owner: owner, Vis: "pub", Ret: ret, Receiver: &ir.Var{Name: "this", Type: owner, Param: true, Mode: mode, Generic: true}}
				}
			}
		}
		if it, ok := owner.(*ir.Iterator); ok {
			ret := ir.Type(nil)
			mode := ""
			if name == "next" && !it.Iterable {
				ret = ir.OptionalOf(it.Elem)
				if !it.Waiting {
					mode = "&"
				}
			}
			if name == "[iterator]" && it.Iterable {
				ret = ir.IteratorOf(it.Elem, false)
			}
			if ret != nil {
				f := &ir.Func{Name: name, Owner: owner, Vis: "pub", Ret: ret, Waits: it.Waiting, Receiver: &ir.Var{Name: "this", Type: owner, Param: true, Mode: mode}}
				return f
			}
		}
	}
	if owner == nil {
		return nil
	}
	base := owner
	if st, ok := owner.(*ir.Struct); ok && st.Base != nil {
		base = st.Base
	}
	f := c.methods[base][name]
	if !associated && c.extensions[base][name] != nil {
		ext := c.extensions[base][name]
		if f == nil || !ext.External {
			f = ext
		}
	}
	if !associated {
		var generic *ir.Func
		for target, ms := range c.extensions {
			ext := ms[name]
			if ext == nil || len(ext.ReceiverParams) == 0 {
				continue
			}
			sub := map[*ir.TypeParam]ir.Type{}
			inferType(target, owner, sub)
			if ir.Substitute(target, sub) != owner {
				continue
			}
			complete := true
			for _, p := range ext.ReceiverParams {
				if sub[p] == nil {
					complete = false
				}
			}
			if !complete {
				continue
			}
			if f != nil && f != ext || generic != nil {
				if c.methodAmbiguities == nil {
					c.methodAmbiguities = map[methodKey]bool{}
				}
				c.methodAmbiguities[methodKey{owner, name}] = true
				return nil
			}
			generic = c.specialize(ext, sub)
		}
		if generic != nil {
			key := methodKey{owner, name}
			if c.interfaceExtension(owner, name) != nil || c.methodAmbiguities[key] {
				c.methodAmbiguities[key] = true
				return nil
			}
			return generic
		}
	}
	if f != nil && owner != base {
		return c.specializeOwner(f, owner)
	}
	if f != nil && f.Associated == associated {
		return f
	}
	if !associated {
		return c.interfaceExtension(owner, name)
	}
	return nil
}

func (c *checker) memberVisible(vis string, owner ir.Type, p syntax.Pos, name string) bool {
	if vis == "prv" && (c.fn == nil || !sameOwner(c.fn.Owner, owner) || c.fn.Extension) {
		c.errf(p, "%s es prv; úsalo solo dentro de los métodos de %s", name, owner.String())
		return false
	}
	if decl, ok := owner.(ir.Declaration); vis == "loc" && ok && decl.DeclModule() != c.module {
		c.errf(p, "%s es loc; usa itn o pub para acceder desde otro archivo", name)
		return false
	}
	if decl, ok := owner.(ir.Declaration); vis == "itn" && ok && decl.DeclModule().Package != c.module.Package {
		c.errf(p, "%s es itn del otro paquete; usa pub para exportarlo", name)
		return false
	}
	return true
}

func (c *checker) typeVisible(t ir.Type, p syntax.Pos) bool {
	if decl, ok := t.(ir.Declaration); ok && decl.Visibility() == "itn" && decl.DeclModule().Package != c.module.Package {
		c.errf(p, "el tipo %s es itn del otro paquete; usa pub para exportarlo", decl.DeclName())
		return false
	}
	if c.visibleActive == nil {
		c.visibleActive = map[ir.Type]bool{}
	}
	if c.visibleActive[t] {
		return true
	}
	c.visibleActive[t] = true
	defer delete(c.visibleActive, t)
	switch t := t.(type) {
	case *ir.Function:
		if !c.typeVisible(t.Ret, p) {
			return false
		}
		for _, v := range t.Params {
			if !c.typeVisible(v.Type, p) {
				return false
			}
		}
	case *ir.TypeParam:
		for _, b := range t.Constraints {
			if b.Interface != nil {
				c.typeVisible(b.Interface, p)
			}
			if b.Elem != nil {
				c.typeVisible(b.Elem, p)
			}
		}
	case *ir.Interface:
		if t.Module != c.module && t.Vis != "itn" && t.Vis != "pub" {
			c.errf(p, "el tipo %s es loc; usa itn o pub para exponerlo a otro archivo", t.Name)
			return false
		}
		for _, m := range t.Methods {
			c.signatureVisible(m, p)
		}
	case *ir.Union:
		for _, m := range t.Members {
			if !c.typeVisible(m.Type, p) {
				return false
			}
		}
	case *ir.Enum:
		if t.Module != c.module && t.Vis != "itn" && t.Vis != "pub" {
			c.errf(p, "el tipo %s es loc; usa itn o pub para exponerlo a otro archivo", t.Name)
			return false
		}
	case *ir.Iterator:
		return c.typeVisible(t.Elem, p)
	case *ir.Struct:
		for _, a := range t.Args {
			if !c.typeVisible(a, p) {
				return false
			}
		}
		if t.Module != c.module && t.Vis != "itn" && t.Vis != "pub" {
			c.errf(p, "el tipo %s es loc; usa itn o pub para exponerlo a otro archivo", t.Name)
			return false
		}
	case *ir.Sync:
		return c.typeVisible(t.Elem, p)
	case *ir.Async:
		return c.typeVisible(t.Elem, p)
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
	for _, tp := range fn.TypeParams {
		c.typeVisible(tp, p)
	}
	c.typeVisible(fn.Ret, p)
	for _, param := range fn.Params {
		c.typeVisible(param.Type, p)
	}
}

func (c *checker) ownerType(name string) ir.Type {
	if strings.HasSuffix(name, "[]") {
		if elem := c.ownerType(strings.TrimSuffix(name, "[]")); elem != nil {
			return ir.ArrayOf(elem)
		}
		return nil
	}
	if t := c.typeParams[name]; t != nil {
		return t
	}
	if i := c.interfaces[name]; i != nil {
		return i
	}
	if t, ok := ir.Lookup(name); ok {
		return t
	}
	if st := c.structs[name]; st != nil {
		return st
	}
	if en := c.enums[name]; en != nil {
		return en
	}
	return nil
}

func layoutStructs(t ir.Type) []*ir.Struct {
	switch t := t.(type) {
	case *ir.Optional:
		return layoutStructs(t.Elem)
	case *ir.Union:
		var out []*ir.Struct
		for _, m := range t.Members {
			if m.Literal == nil {
				out = append(out, layoutStructs(m.Type)...)
			}
		}
		return out
	case *ir.Struct:
		return []*ir.Struct{t}
	}
	return nil
}
