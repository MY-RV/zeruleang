package check

import (
	"maps"
	"slices"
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
	return CheckProgramWithPrelude(files, nil)
}

// CheckProgramWithPrelude revisa el preludio junto con los demás módulos.
func CheckProgramWithPrelude(files []*syntax.File, preludeFile *syntax.File) (*ir.Program, []syntax.Error) {
	prog := &ir.Program{}
	if len(files) == 0 {
		return prog, nil
	}
	library := &sourcePrelude{structs: map[string]*ir.Struct{}}
	if preludeFile != nil {
		files = append(slices.Clone(files), preludeFile)
	}
	integer := ir.IntegerList()
	contracts := &lockContracts{program: prog}
	prog.Error = preludeError()
	prog.Interfaces = append(prog.Interfaces, prog.Error)
	taskReturns := map[*ir.Func][]ir.Expr{}
	cs := map[*syntax.File]*checker{}
	rustTypes := map[string]*ir.Struct{}
	declarations := map[*syntax.File]map[string]ir.Declaration{}
	structDecls := map[*ir.Struct]*syntax.StructDecl{}
	funcDecls := map[*ir.Func]*syntax.FuncDecl{}
	references := &variadicReferences{decls: funcDecls, owners: map[*ir.Module]*checker{}, cache: map[variadicReferenceKey]*ir.Func{}}
	methods := map[ir.Type]map[string]*ir.Func{prog.Error: {}}
	for _, fn := range prog.Error.Methods {
		methods[prog.Error][fn.Name] = fn
	}
	slots := map[*ir.Func][]paramSlot{}
	defaultActive := map[syntax.Expr]bool{}
	reserved := map[string]bool{}
	aliases := map[*ir.GroupDecl]*groupAlias{}
	unionTypes := map[string]*ir.Union{}
	constantDecls := map[*ir.Constant]*constantInfo{}
	interfaceDecls := map[*ir.Interface]*syntax.InterfaceDecl{}
	paramUses := map[parameterUse]bool{}
	taskTypeParams := map[taskTypeParameter]string{}
	viewCopies := map[viewCopySite]bool{}
	unsafeUses := map[unsafeBlockSite]bool{}
	waitedTaskParams := map[*ir.Func]map[int]bool{}
	var asm *asmModuleState
	for _, file := range files {
		if file == preludeFile && !mentionsPrelude(file, reserved) {
			// Los módulos de usuario ya pasaron por reserveSyntax.
			files = files[:len(files)-1]
			preludeFile = nil
			break
		}
		if file == preludeFile && !reserved["Box"] && !reserved["zr.Box"] {
			// Usar una manija no requiere las funciones ni el entorno de Box.
			selected := *file
			selected.Structs = slices.DeleteFunc(slices.Clone(file.Structs), func(s *syntax.StructDecl) bool { return s.Name == "Box" })
			selected.Funcs = slices.DeleteFunc(slices.Clone(file.Funcs), func(f *syntax.FuncDecl) bool { return f.Receiver == "Box" })
			file, preludeFile = &selected, &selected
			files[len(files)-1] = file
		}
		m := &ir.Module{Path: file.Path, Package: file.Package}
		prog.Modules = append(prog.Modules, m)
		c := &checker{taskReturns: taskReturns, module: m, imports: map[string]bool{}, methods: methods, funcs: map[string]*ir.Func{}, fpos: map[string]syntax.Pos{}, structs: map[string]*ir.Struct{}, enums: map[string]*ir.Enum{}}
		if file != preludeFile {
			c.sourcePrelude = library
		}
		c.depth = map[*ir.Var]int{}
		c.rustTypes = rustTypes
		c.variadicRefs = references
		c.paramUses = paramUses
		c.taskTypeParams = taskTypeParams
		c.viewCopies = viewCopies
		c.unsafeUses = unsafeUses
		c.waitedTaskParams = waitedTaskParams
		references.owners[m] = c
		c.globals = map[string]*varInfo{}
		c.globalUses = map[globalSite]*unsafeFrame{}
		c.constants = map[string]*ir.Constant{}
		c.constantDecls = constantDecls
		c.interfaces = map[string]*ir.Interface{}
		c.errorType = prog.Error
		c.lockContracts = contracts
		c.integerList = integer
		c.unionTypes = unionTypes
		c.defaultHelpers = map[defaultHelperKey]*ir.Func{}
		c.stringableUses = map[stringableUse]bool{}
		c.aliases = map[string]*groupAlias{}
		c.aliasActive = map[string]bool{}
		c.slots = slots
		c.defaultActive = defaultActive
		c.reserved = reserved
		c.headers = true
		c.extensions = map[ir.Type]map[string]*ir.Func{}
		c.typeParams = map[string]*ir.TypeParam{}
		attrs := c.checkFileAttrs(file)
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

		for _, d := range file.Interfaces {
			if declarations[file][d.Name] != nil || prelude[d.Name] || d.Name == "this" {
				c.errf(d.Pos, "%s ya existe o está reservado; usa otro nombre", d.Name)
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
			i.TypeParams = c.makeTypeParams(d.TypeParams)
			c.typeParams = nil
			c.interfaces[d.Name] = i
			declarations[file][d.Name] = i
			interfaceDecls[i] = d
			m.Interfaces = append(m.Interfaces, i)
			prog.Interfaces = append(prog.Interfaces, i)
		}
		for _, d := range file.Structs {
			_, primitive := ir.Lookup(d.Name)
			if primitive || (prelude[d.Name] && file != preludeFile) || d.Name == "this" || declarations[file][d.Name] != nil {
				c.errf(d.Pos, "%s ya existe o está reservado; usa otro nombre", d.Name)
				continue
			}
			vis := visibility(d.Vis, "loc")
			if vis == "prv" {
				c.errf(d.Pos, "prv solo se usa en campos o métodos; usa loc")
			}
			st := &ir.Struct{COpaque: d.COpaque, Name: d.Name, Vis: vis, Module: m, Attrs: attrs[d], Protocols: map[string]*ir.Func{}}
			if d.RustPath != "" {
				if prior := rustTypes[d.RustPath]; prior != nil {
					if prior.RustPublic == "" && d.RustPublic != "" {
						prior.RustPublic = d.RustPublic
					}
					c.structs[d.Name], declarations[file][d.Name] = prior, prior
					continue
				}
				st.RustPath, st.RustPublic = d.RustPath, d.RustPublic
				rustTypes[d.RustPath] = st
			}
			st.TypeParams = c.makeTypeParams(d.TypeParams)
			c.typeParams = nil
			c.structs[d.Name] = st
			if file == preludeFile {
				library.structs[d.Name] = st
			}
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
			if primitive || prelude[d.Name] || d.Name == "this" || declarations[file][d.Name] != nil {
				c.errf(d.Pos, "%s ya existe o está reservado; usa otro nombre", d.Name)
				continue
			}
			vis := visibility(d.Vis, "loc")
			if vis == "prv" {
				c.errf(d.Pos, "prv solo se usa en campos o métodos; usa loc")
			}
			v := &ir.Constant{Name: d.Name, Module: m, Vis: vis, T: ir.Invalid}
			c.constants[d.Name], declarations[file][d.Name] = v, v
			constantDecls[v] = &constantInfo{owner: c, syntax: d}
		}
		for _, d := range file.Globals {
			_, primitive := ir.Lookup(d.Name)
			if primitive || prelude[d.Name] || d.Name == "this" || declarations[file][d.Name] != nil {
				c.errf(d.Pos, "%s ya existe o está reservado; usa otro nombre", d.Name)
				continue
			}
			vis := visibility(d.Vis, "loc")
			if vis == "prv" {
				c.errf(d.Pos, "prv solo se usa en campos o métodos; usa loc")
			}
			g := &ir.Global{Module: m, Vis: vis}
			g.Var = &ir.Var{Name: d.Name, Type: ir.Invalid, Global: g}
			c.globals[d.Name] = &varInfo{v: g.Var, pos: d.Pos}
			declarations[file][d.Name] = g
			m.Globals = append(m.Globals, g)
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
			fn := &ir.Func{Name: d.Name, Vis: vis, Module: m, Ret: ir.Void, Bridge: d.Bridge}
			if d.Bridge != nil {
				fn.Waits = d.Bridge.Waits()
				fn.Body = &ir.Block{}
			}
			fn.TypeParams = c.makeFunctionTypeParams(d)
			c.typeParams = nil
			c.funcs[d.Name], c.fpos[d.Name], declarations[file][d.Name], funcDecls[fn] = fn, d.Pos, fn, d
			m.Funcs = append(m.Funcs, fn)
			prog.Funcs = append(prog.Funcs, fn)
		}
	}
	for _, file := range files {
		c := cs[file]
		for _, imp := range file.Imports {
			standard := imp.Path == timeModule || imp.Path == syncModule || imp.Path == asmModule
			if strings.HasPrefix(imp.Path, "zr:") && !standard && imp.Target == nil {
				c.errf(imp.Pos, "módulo estándar desconocido %s; revisa el import", imp.Path)
				continue
			}
			if imp.Extend || imp.Target == nil && !standard {
				continue
			}
			for _, name := range imp.Names {
				d := declarations[imp.Target][name.Name]
				if imp.Path == timeModule {
					d = timeExport(name.Name)
				} else if imp.Path == syncModule && name.Name == "Atomic" {
					d = ir.Atomic
				} else if imp.Path == asmModule && name.Name == "Asm" {
					if asm == nil {
						asm = newAsmModule()
					}
					d = asm.arch
				}
				if d == nil {
					c.errf(imp.Pos, "%s no existe en %s; revisa el nombre importado", name.Name, imp.Path)
					continue
				}
				if d.Visibility() == "itn" && imp.Target.Package != file.Package {
					c.errf(imp.Pos, "%s es itn del otro paquete; usa pub para exportarlo", name.Name)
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
				case *ir.Constant:
					c.constants[name.Alias] = d
				case *ir.Global:
					c.globals[name.Alias] = &varInfo{v: d.Var, pos: name.Pos}
				case *ir.Interface:
					c.interfaces[name.Alias] = d
				case *ir.GroupDecl:
					c.aliases[name.Alias] = aliases[d]
				case *ir.Struct:
					c.structs[name.Alias] = d
					c.importSubstructs(name.Alias, d)
				case *ir.Enum:
					c.enums[name.Alias] = d
					if imp.Path == asmModule {
						c.asm = asm
					}
				case *ir.Func:
					c.funcs[name.Alias], c.fpos[name.Alias] = d, name.Pos
				case *ir.TimeType:
					if c.timeImports == nil {
						c.timeImports = map[string]*ir.TimeType{}
					}
					c.timeImports[name.Alias] = d
				}
			}
		}
	}
	// Una interfaz de Extern puede usarse también como tipo de zerulean. Al
	// resolver esos usos ordinarios se conserva el trait correspondiente.
	for _, file := range files {
		c := cs[file]
		for _, d := range file.Constants {
			if _, ts := c.externNew(d.Value); len(ts) == 1 {
				if i := c.interfaces[ts[0].Name]; i != nil {
					i.ExternOnly = true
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
			if d := interfaceDecls[i]; d != nil {
				c.typeParams = map[string]*ir.TypeParam{}
				for _, p := range i.TypeParams {
					c.typeParams[p.Name] = p
				}
				c.interfaceSignatures(i, d)
				c.typeParams = nil
			}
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

			if ir.IsSystemMem(st) || ir.IsArenaMem(st) {
				c.nativeMemoryMethods(st)
			}
			for _, d := range structDecls[st].Fields {
				if st.FieldByName(d.Name) != nil {
					c.errf(d.Pos, "campo %s repetido en %s", d.Name, st.Name)
					continue
				}
				t := c.resolveType(d.Type)
				if containsActive(t) {
					c.errf(d.Pos, "ActiveLock y LockOptions no se guardan en campos")
				}
				if containsKeys(t) {
					c.errf(d.Pos, "las llaves de lock no se guardan en campos; pásalas como parámetro")
				}
				if containsToken(t) {
					c.errf(d.Pos, "el token de lock no se guarda en campos; pásalo como parámetro")
				}
				if containsStoredGroup(t) {
					c.errf(d.Pos, "un space no se guarda en campos; usa un struct")
					t = ir.Invalid
				}
				if d.Optional {
					t = ir.OptionalOf(t)
				}
				st.Fields = append(st.Fields, &ir.Field{Name: d.Name, Type: t, Fixed: d.Fixed, Optional: d.Optional, Vis: visibility(d.Vis, "loc")})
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
			c.useAsmEnum(owner)
			target, receiverParams, conditional := c.receiverTarget(d, owner, receiverParams)
			if target == ir.Invalid {
				continue
			}
			extension := true
			fallback := "loc"
			if decl, ok := owner.(ir.Declaration); ok {
				extension = decl.DeclModule() != c.module
			}
			if d.Bridge != nil {
				extension = false
			}
			if owner.Kind() == ir.KInterface {
				extension = true
			}
			if (extension || conditional) && (d.Associated || d.Protocol) {
				c.errf(d.Pos, "una extensión no declara métodos asociados ni protocolos")
				continue
			}
			if extension {
				fallback = "itn"
			}
			table := methods
			key := owner
			if extension {
				table = c.extensions
				key = target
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
			if table[key] == nil {
				table[key] = map[string]*ir.Func{}
			}
			if ir.IsError(owner) && methods[owner][d.Name] != nil {
				c.errf(d.Pos, "%s ya existe en %s", d.Name, d.Receiver)
				continue
			}
			if table[key][d.Name] != nil {
				if d.Bridge != nil && table[key][d.Name].Bridge != nil {
					continue
				}
				c.errf(d.Pos, "%s ya existe en %s", d.Name, d.Receiver)
				continue
			}
			fn := &ir.Func{ReceiverParams: receiverParams, Name: d.Name, Owner: target, Associated: d.Associated, Vis: visibility(d.Vis, fallback), Module: c.module, Ret: ir.Void, Extension: extension, ConditionalReceiver: conditional, Protocol: d.Protocol}
			fn.Bridge = d.Bridge
			if d.Bridge != nil {
				fn.Waits = d.Bridge.Waits()
				fn.Body = &ir.Block{}
			}
			c.typeParams = c.functionTypes(fn)
			fn.TypeParams = c.makeFunctionTypeParams(d)
			if !d.Associated {
				fn.Receiver = &ir.Var{Name: "this", Type: selfType(target), Param: true, Mode: d.ReceiverMark}
			}
			table[key][d.Name], funcDecls[fn] = fn, d
			if d.Protocol {
				if en, ok := owner.(*ir.Enum); ok && d.Name == "[dispose]" {
					en.Disposable = true
				}
				if st, ok := owner.(*ir.Struct); ok {
					st.Protocols[d.Name] = fn
				}
			}
			c.module.Funcs = append(c.module.Funcs, fn)
			prog.Funcs = append(prog.Funcs, fn)
		}
	}
	// The enum methods can change whether a field is copyable.
	for _, st := range prog.Structs {
		st.Small = !ir.IsHandleType(st) && !ir.IsArenaMem(st) && st.RustPath == "" && st.Protocols["[dispose]"] == nil
		st.CopyGeneric = st.Small && len(st.TypeParams) > 0
		for _, f := range st.Fields {
			st.Small = st.Small && smallField(f.Type)
			st.CopyGeneric = st.CopyGeneric && genericCopyField(f.Type)
		}
	}
	for _, file := range files {
		cs[file].resolveBounds()
	}
	for _, fn := range prog.Funcs {
		if fn.ConditionalReceiver {
			inheritReceiverBounds(fn)
		}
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
				fn.Ret = c.resolveReturnType(fn, d.Ret)
			}
			c.signature(fn, d)
			if elem := ir.NextElement(fn); elem != nil {
				if st, ok := fn.Owner.(*ir.Struct); ok {
					st.IteratorElem = elem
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
					if fn.Vis == "itn" && fn.Module.Package != c.module.Package {
						c.errf(n.Pos, "la extensión %s es itn del otro paquete; usa pub para exportarla", n.Name)
						continue
					}
					c.signatureVisible(fn, n.Pos)
					if n.Alias == "_" {
						continue
					}
					base := owner
					if st, ok := owner.(*ir.Struct); ok && st.Base != nil {
						base = st.Base
					}
					if builtinReceiverMethod(owner, n.Alias) || methods[base][n.Alias] != nil || c.extensions[owner][n.Alias] != nil {
						c.errf(n.Pos, "la extensión %s choca con otro método; renómbrala con as", n.Alias)
						continue
					}
					if c.extensionNameOverlaps(fn, n.Alias) {
						c.errf(n.Pos, "más de una extensión %s coincide para el mismo tipo; renombra una con as", n.Alias)
						continue
					}
					if c.extensions[owner] == nil {
						c.extensions[owner] = map[string]*ir.Func{}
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
				c.errf(funcDecls[fn].Pos, "[iterator] debe devolver un Iterator<T>; agrega %s al tipo devuelto", iteratorNextSignature)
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
				if t != ir.Invalid && t.Kind() != ir.KGroup && t.Kind() != ir.KUnion && !strings.HasPrefix(file.Path, "c:") {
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
	} else if main.UnsafeLevel != ir.UnsafeNone {
		entry.errf(funcDecls[main].Pos, "main() no se marca unsafe: el programa arranca ahí")
	}
	for _, file := range files {
		for _, d := range file.Constants {
			cs[file].bindExtern(d, prog, interfaceDecls)
		}
	}
	for _, file := range files {
		c := cs[file]
		for _, d := range file.Constants {
			if constant := c.constants[d.Name]; constant != nil {
				c.resolveConstant(constant)
			}
		}
		for _, d := range file.Globals {
			if g := c.globals[d.Name]; g != nil && g.v.Global.Value == nil {
				c.resolveGlobal(g.v.Global, d)
			}
		}
	}
	for _, file := range files {
		c := cs[file]
		for _, info := range c.globals {
			if info.v.Global.Module != c.module {
				c.typeVisible(info.v.Type, info.pos)
			}
		}
	}
	headerErrs := map[*checker][]syntax.Error{}
	headerUnsafeUses := maps.Clone(unsafeUses)
	for _, file := range files {
		c := cs[file]
		headerErrs[c] = append([]syntax.Error(nil), c.errs...)
	}
	for {
		clear(unsafeUses)
		maps.Copy(unsafeUses, headerUnsafeUses)
		previousUses, previousViews, previousTransfers := len(paramUses), len(viewCopies), len(taskTypeParams)
		changed := false
		for _, file := range files {
			c := cs[file]
			c.errs = append([]syntax.Error(nil), headerErrs[c]...)
			c.concreteChanged = false
			c.taskEffectsChanged = false
			c.taskPositions = map[ir.Expr]syntax.Pos{}
			c.autoCleanups = map[cleanupSite]bool{}
			for _, fn := range c.module.Funcs {
				if fn.Bridge != nil {
					continue
				}
				c.funcBody(fn, funcDecls[fn])
				if !fn.ValueOrError && valueOrError(fn) {
					fn.ValueOrError = true
					changed = true
				}
			}
			if c.concreteChanged || c.taskEffectsChanged {
				changed = true
			}
		}
		for i := 0; i < len(references.helpers); i++ {
			helper := references.helpers[i]
			inner := *helper.owner
			inner.errs = nil
			inner.concreteTypes = helper.types
			inner.concreteChanged = false
			inner.taskEffectsChanged = false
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
			changed = changed || inner.concreteChanged || inner.taskEffectsChanged
			for task, pos := range inner.taskPositions {
				helper.owner.taskPositions[task] = pos
			}
		}
		if !changed && len(paramUses) == previousUses && len(viewCopies) == previousViews && len(taskTypeParams) == previousTransfers {
			break
		}
	}
	for _, helper := range references.helpers {
		helper.owner.module.Funcs = append(helper.owner.module.Funcs, helper.fn)
		prog.Funcs = append(prog.Funcs, helper.fn)
		funcDecls[helper.fn] = helper.decl
	}
	for _, iface := range prog.Interfaces {
		for _, instance := range iface.Instances {
			if len(instance.Implementors) > 0 {
				prog.Interfaces = append(prog.Interfaces, instance)
			}
		}
	}
	// Once return origins stabilize, report copies made by the concrete
	// interface adapters at the method that requires them.
	for _, iface := range prog.Interfaces {
		warned := map[*ir.Func]bool{}
		for _, owner := range iface.Implementors {
			for i, method := range iface.MethodSets[owner] {
				want := iface.Methods[i].ReturnBorrow
				origin := methodOrigin(method)
				// Conformance may have cached a specialized method before its
				// body had a stable set of return origins.
				method.ReturnBorrow = origin.ReturnBorrow
				if want != nil && method.ReturnBorrow.ForSignature(want) != method.ReturnBorrow && !warned[origin] {
					warned[origin] = true
					if d := funcDecls[origin]; d != nil {
						references.owners[origin.Module].warnf(d.Pos, "el resultado de %s se clona porque no proviene del préstamo de la interfaz %s; usa el método concreto para conservar la vista", method.Name, iface.Name)
					}
				}
			}
		}
	}
	for _, file := range files {
		prog.Funcs = append(prog.Funcs, cs[file].module.Defaults...)
	}
	ir.InferWaits(prog)
	lists := []*ir.TypeList{integer}
	for _, union := range unionTypes {
		if union.TypeList != nil {
			lists = append(lists, union.TypeList)
		}
	}
	finishTypeListMethods(lists, references)
	cleanupWaits, blockingWaits := ir.BlockingWaits(prog)
	cleanups := cleanupBindings(prog)
	cleanupEffects := map[*ir.Block][]cleanupSite{}
	for _, file := range files {
		cs[file].checkAutomaticCleanups(cleanups, cleanupWaits, cleanupEffects)
	}
	var threadSources *threadBoundSources
	for _, file := range files {
		c := cs[file]
		if len(c.taskPositions) > 0 {
			if threadSources == nil {
				threadSources = newThreadBoundSources(prog, methods)
				threadSources.cleanups = cleanupEffects
				threadSources.cleanupTypes = cleanups
			}
			for _, fn := range c.module.Funcs {
				c.checkThreadBoundValues(threadSources, fn)
			}
		}
		c.taskWarnings(c.module.Funcs)
	}
	if threadSources != nil && slices.ContainsFunc(prog.Modules, func(m *ir.Module) bool { return len(m.Globals) > 0 }) {
		shared := threadSources.sharedGlobals(prog)
		for _, file := range files {
			cs[file].checkGlobals(shared)
		}
	}
	for _, file := range files {
		cs[file].checkLockWaits(blockingWaits)
	}
	for _, file := range files {
		c := cs[file]
		for use := range c.stringableUses {
			if ir.FuncWaits(use.method) {
				c.errf(use.pos, "todavía no: [text] que espera mediante Stringable; usa el tipo concreto")
			}
		}
		for _, fn := range c.module.Funcs {
			if fn.Bridge != nil {
				continue
			}
			if fn.Name == "[dispose]" {
				_, receipt := fn.Ret.(*ir.Async)
				fn.ExplicitCleanupOnly = receipt || cleanupWaits[fn]
			} else if fn.Waits && (fn.Protocol && fn.Name != "[call]" && fn.Name != "[text]" || fn.Name == "next" && fn.Owner != nil && !fn.ConditionalReceiver) {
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
				case *ir.Task:
					if value.Direct != nil && value.Direct.MemoryBorrow != nil {
						c.errf(c.taskPositions[value], "la tarea no puede devolver un dueño que presta su memoria")
					}
					if value.Direct != nil && value.Direct.CursorBorrow != nil {
						c.errf(c.taskPositions[value], "la tarea no puede devolver un iterador con un préstamo de sus argumentos; recórrelo dentro de la tarea")
					}
				case *ir.TaskUntil:
					c.untilWaits(value.Condition, c.taskPositions[value], blockingWaits)
				case *ir.FuncRef:
					if value.RustCallback && value.Awaitable {
						for _, p := range value.Func.Params {
							if p.Mode != "*" && (!ir.IsPrimitive(p.Type) || ir.IsText(p.Type)) {
								c.errf(syntax.Pos{Line: value.Line, Col: value.Col}, "guardar este callback que espera conservaría un argumento prestado; pásalo directamente por nombre")
								break
							}
						}
					} else if !value.RustCallback && methodOrigin(value.Func).Waits {
						c.errf(syntax.Pos{Line: value.Line, Col: value.Col}, "todavía no: valor de función que espera; llama la función por su nombre")
					}
				}
				return true
			})
		}
	}
	errs := unusedUnsafeWarnings(unsafeUses)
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
	if preludeFile != nil && !library.used {
		// Una coincidencia de nombre (por ejemplo, un campo llamado Box) pudo
		// activar el preludio. Sus pasadas de inferencia no deben alterar el Rust.
		return CheckProgram(files[:len(files)-1])
	}
	if asm != nil {
		asm.finish(prog)
	}
	return prog, errs
}

func builtinReceiverMethod(owner ir.Type, name string) bool {
	family, _ := lookupBuiltinMethod(owner, name)
	return family.isArray() || family == builtinNumber || family == builtinText || family == builtinTime || family == builtinPointer || family == builtinUninit
}

func (c *checker) extensionNameOverlaps(fn *ir.Func, name string) bool {
	for _, methods := range c.extensions {
		if other := methods[name]; other != nil && (c.receiverMatches(fn, other.Owner) || c.receiverMatches(other, fn.Owner)) {
			return true
		}
	}
	return false
}

func (c *checker) receiverMatches(fn *ir.Func, owner ir.Type) bool {
	if fn.Owner == owner {
		return true
	}
	// Different interface contracts can only be compared once the concrete
	// receiver is known, when resolving a call.
	if len(fn.ReceiverParams) == 0 || owner.Kind() == ir.KInterface {
		return false
	}
	sub := receiverSubstitution(fn.Owner, owner, fn.ReceiverParams)
	if sub == nil {
		return false
	}
	args := make([]ir.Type, 0, len(fn.ReceiverParams))
	for _, p := range fn.ReceiverParams {
		args = append(args, sub[p])
	}
	if len(freeTypeParams(args)) != 0 {
		return true
	}
	probe := *c
	probe.headers, probe.errs = false, nil
	probe.stringableUses = map[stringableUse]bool{}
	probe.checkConstraints(fn.ReceiverParams, args, syntax.Pos{})
	return len(probe.errs) == 0
}

func (c *checker) method(owner ir.Type, name string, associated bool) *ir.Func {
	if !associated {
		if i, ok := owner.(*ir.Interface); ok {
			c.interfaceMethods(i)
		}
		if tp, ok := owner.(*ir.TypeParam); ok {
			for _, b := range tp.Constraints {
				if b.Interface != nil {
					if f := c.constraintMethod(tp, b.Interface, name); f != nil {
						return f
					}
					continue
				}
				if f := constraintBuiltinMethod(tp, b, name); f != nil {
					return f
				}
			}
			if f := c.typeListMethod(tp, name); f != nil {
				return f
			}
		}
		if name == "dispose" && builtinDispose(owner) {
			return &ir.Func{Name: "[dispose]", Owner: owner, Module: c.module, Vis: "pub", Ret: ir.Void,
				Receiver: &ir.Var{Name: "this", Type: owner, Param: true, Mode: "*"}}
		}
		if f := iteratorBuiltinMethod(owner, name); f != nil {
			return f
		}
	}
	if owner == nil {
		return nil
	}
	base := owner
	if st, ok := owner.(*ir.Struct); ok && st.Base != nil {
		base = st.Base
	}
	if name == "dispose" && !associated && c.methods[base]["[dispose]"] != nil {
		name = "[dispose]"
	}
	f := c.methods[base][name]
	if f != nil && f.ConditionalReceiver {
		if associated {
			f = nil
		} else {
			f = c.conditionalMethod(f, owner)
		}
	}
	if !associated && c.extensions[base][name] != nil {
		f = c.extensions[base][name]
	}
	if !associated {
		var generic *ir.Func
		for target, ms := range c.extensions {
			ext := ms[name]
			if ext == nil || len(ext.ReceiverParams) == 0 && !ext.ConditionalReceiver {
				continue
			}
			var candidate *ir.Func
			if ext.ConditionalReceiver {
				candidate = c.conditionalMethod(ext, owner)
			} else {
				sub := receiverSubstitution(target, owner, ext.ReceiverParams)
				if sub != nil {
					candidate = c.specialize(ext, sub)
				}
			}
			if candidate == nil {
				continue
			}
			if f != nil && f != ext || generic != nil {
				if !ext.ConditionalReceiver && !c.receiverMatches(ext, owner) {
					continue
				}
				if f == nil && !generic.ConditionalReceiver && !c.receiverMatches(methodOrigin(generic), owner) {
					generic = candidate
					continue
				}
				if c.methodAmbiguities == nil {
					c.methodAmbiguities = map[methodKey]bool{}
				}
				c.methodAmbiguities[methodKey{owner, name}] = true
				return nil
			}
			generic = candidate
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
	if f != nil && !f.ConditionalReceiver && owner != base {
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
	case *ir.Exclusive:
		return c.typeVisible(t.Elem, p)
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
			if b.List != nil {
				for _, member := range b.List.Members {
					c.typeVisible(member, p)
				}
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
		for _, a := range t.Args {
			if !c.typeVisible(a, p) {
				return false
			}
		}
		if t.Base != nil && t.LockArg == nil {
			return c.typeVisible(t.Base, p)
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
	case *ir.Yield:
		return c.typeVisible(t.Elem, p)
	case *ir.Async:
		return c.typeVisible(t.Elem, p)
	case *ir.Pointer:
		return c.typeVisible(t.Elem, p)
	case *ir.Array:
		return c.typeVisible(t.Elem, p)
	case *ir.Optional:
		return c.typeVisible(t.Elem, p)
	case *ir.Result:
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
	if fn.ConditionalReceiver {
		for _, tp := range methodOrigin(fn).ReceiverParams {
			c.typeVisible(tp, p)
		}
	}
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
	if name == "Error" {
		return c.errorType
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
	if st := c.namedStruct(name); st != nil {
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
	case *ir.Result:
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
		if ir.IsHandleType(t) {
			return nil // su contenido va aparte
		}
		return []*ir.Struct{t}
	}
	return nil
}
