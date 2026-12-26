package check

import (
	"maps"
	"slices"
	"sort"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// CheckProgram registra todos los módulos antes de resolver firmas o cuerpos:
// los ciclos de imports no cambian la disponibilidad de los nombres.
func CheckProgram(files []*syntax.File) (*ir.Program, []syntax.Error) {
	return CheckProgramWithPrelude(files, nil)
}

// editor es nil cuando nadie pide los tipos.
func checkProgram(files []*syntax.File, preludeFile *syntax.File, editor *editorTypes) (*ir.Program, []syntax.Error) {
	prog := &ir.Program{Stringable: ir.StringableUses{}, Dispatch: ir.Dispatch{}}
	if len(files) == 0 {
		return prog, nil
	}
	p := &programCheck{files: files, preludeFile: preludeFile, prog: prog, editor: editor}
	p.prepare()
	p.resolveImports()
	p.checkHeaders()
	p.checkInitializers()
	p.stabilizeEffects()
	p.finalChecks()
	return p.result()
}

// Estado común a todos los módulos durante la revisión.
type programCheck struct {
	files       []*syntax.File
	preludeFile *syntax.File
	library     *sourcePrelude
	prog        *ir.Program
	editor      *editorTypes
	checkers    map[*syntax.File]*checker
	asm         *asmModuleState

	declarations   map[*syntax.File]map[string]ir.Declaration
	structDecls    map[*ir.Struct]*syntax.StructDecl
	funcDecls      map[*ir.Func]*syntax.FuncDecl
	interfaceDecls map[*ir.Interface]*syntax.InterfaceDecl
	aliases        map[*ir.GroupDecl]*groupAlias
	methods        map[ir.Type]map[string]*ir.Func
	integer        *ir.TypeList
	unionTypes     map[string]*ir.Union
	lists          []*ir.TypeList

	references     *variadicReferences
	uses           *protocolUses
	paramUses      map[parameterUse]bool
	taskTypeParams map[taskTypeParameter]string
	viewCopies     map[viewCopySite]bool
	unsafeUses     map[unsafeBlockSite]bool
	cleanupWaits   map[*ir.Func]bool
	blockingWaits  func(any) bool
}

func (p *programCheck) prepare() {
	p.library = &sourcePrelude{structs: map[string]*ir.Struct{}}
	if p.preludeFile != nil {
		p.files = append(slices.Clone(p.files), p.preludeFile)
	}
	p.uses = &protocolUses{concrete: map[*ir.Func]bool{}, synchronous: map[protocolSite]bool{}}
	p.integer = ir.IntegerList()
	contracts := &lockContracts{program: p.prog}
	p.prog.Error = preludeError()
	p.prog.Interfaces = append(p.prog.Interfaces, p.prog.Error)
	taskReturns := map[*ir.Func][]ir.Expr{}
	p.checkers = map[*syntax.File]*checker{}
	rustTypes := map[string]*ir.Struct{}
	p.declarations = map[*syntax.File]map[string]ir.Declaration{}
	p.structDecls = map[*ir.Struct]*syntax.StructDecl{}
	p.funcDecls = map[*ir.Func]*syntax.FuncDecl{}
	p.references = &variadicReferences{decls: p.funcDecls, owners: map[*ir.Module]*checker{}, cache: map[variadicReferenceKey]*ir.Func{}}
	p.methods = map[ir.Type]map[string]*ir.Func{p.prog.Error: {}}
	for _, fn := range p.prog.Error.Methods {
		p.methods[p.prog.Error][fn.Name] = fn
	}
	slots := map[*ir.Func][]paramSlot{}
	defaultActive := map[syntax.Expr]bool{}
	reserved := map[string]bool{}
	p.aliases = map[*ir.GroupDecl]*groupAlias{}
	p.unionTypes = map[string]*ir.Union{}
	constantDecls := map[*ir.Constant]*constantInfo{}
	p.interfaceDecls = map[*ir.Interface]*syntax.InterfaceDecl{}
	p.paramUses = map[parameterUse]bool{}
	p.taskTypeParams = map[taskTypeParameter]string{}
	p.viewCopies = map[viewCopySite]bool{}
	p.unsafeUses = map[unsafeBlockSite]bool{}
	waitedTaskParams := map[*ir.Func]map[int]bool{}
	for _, file := range p.files {
		if file == p.preludeFile && !mentionsPrelude(file, reserved) {
			// Los módulos de usuario ya pasaron por reserveSyntax.
			p.files = p.files[:len(p.files)-1]
			p.preludeFile = nil
			break
		}
		if file == p.preludeFile && !reserved["Box"] && !reserved["zr.Box"] {
			// Usar una manija no requiere las funciones ni el entorno de Box.
			selected := *file
			selected.Structs = slices.DeleteFunc(slices.Clone(file.Structs), func(s *syntax.StructDecl) bool { return s.Name == "Box" })
			selected.Funcs = slices.DeleteFunc(slices.Clone(file.Funcs), func(f *syntax.FuncDecl) bool { return f.Receiver == "Box" })
			file, p.preludeFile = &selected, &selected
			p.files[len(p.files)-1] = file
		}
		m := &ir.Module{Path: file.Path, Package: file.Package}
		p.prog.Modules = append(p.prog.Modules, m)
		c := p.editor.attach(&checker{file: file, methodReturns: map[*ir.Func][]returnedBorrow{}, taskReturns: taskReturns, module: m, imports: map[string]bool{}, methods: p.methods, funcs: map[string]*ir.Func{}, fpos: map[string]syntax.Pos{}, structs: map[string]*ir.Struct{}, enums: map[string]*ir.Enum{}})
		if file != p.preludeFile {
			c.sourcePrelude = p.library
		}
		c.depth = map[*ir.Var]int{}
		c.rustTypes = rustTypes
		c.variadicRefs = p.references
		c.paramUses = p.paramUses
		c.taskTypeParams = p.taskTypeParams
		c.viewCopies = p.viewCopies
		c.unsafeUses = p.unsafeUses
		c.waitedTaskParams = waitedTaskParams
		p.references.owners[m] = c
		c.globals = map[string]*varInfo{}
		c.globalUses = map[globalSite]*unsafeFrame{}
		c.constants = map[string]*ir.Constant{}
		c.constantDecls = constantDecls
		c.interfaces = map[string]*ir.Interface{}
		c.errorType = p.prog.Error
		c.lockContracts = contracts
		c.integerList = p.integer
		c.unionTypes = p.unionTypes
		c.defaultHelpers = map[defaultHelperKey]*ir.Func{}
		c.stringableUses = p.prog.Stringable
		c.protocolUses = p.uses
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
		p.checkers[file] = c
		p.declarations[file] = map[string]ir.Declaration{}
		p.registerTypes(c, attrs)
		p.registerValues(c)
	}
}

func (p *programCheck) checkInitializers() {
	for _, file := range p.files {
		for _, d := range file.Constants {
			p.checkers[file].bindExtern(d, p.prog, p.interfaceDecls)
		}
	}
	for _, file := range p.files {
		c := p.checkers[file]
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
	for _, file := range p.files {
		c := p.checkers[file]
		for _, info := range c.globals {
			if info.v.Global.Module != c.module {
				c.typeVisible(info.v.Type, info.pos)
			}
		}
	}
	p.lists = []*ir.TypeList{p.integer}
	for _, union := range p.unionTypes {
		if union.TypeList != nil {
			p.lists = append(p.lists, union.TypeList)
		}
	}
}

func (p *programCheck) stabilizeEffects() {
	headerErrs := map[*checker][]syntax.Error{}
	headerUnsafeUses := maps.Clone(p.unsafeUses)
	for _, file := range p.files {
		c := p.checkers[file]
		headerErrs[c] = append([]syntax.Error(nil), c.errs...)
	}

	// Cada vuelta restaura los diagnósticos y usos de unsafe de las cabeceras.
	// Reinicia las marcas de cambio, las posiciones de tareas y las limpiezas.
	// Conserva los efectos inferidos, los usos de parámetros, las copias de
	// vistas y las transferencias de tareas para la siguiente vuelta.
	for {
		clear(p.unsafeUses)
		maps.Copy(p.unsafeUses, headerUnsafeUses)
		previousUses, previousViews, previousTransfers := len(p.paramUses), len(p.viewCopies), len(p.taskTypeParams)
		changed := p.checkBodies(headerErrs)
		if p.checkVariadicBodies() {
			changed = true
		}
		if !changed && len(p.paramUses) == previousUses && len(p.viewCopies) == previousViews && len(p.taskTypeParams) == previousTransfers {
			snapshot := *p.prog
			p.cleanupWaits, p.blockingWaits = inferProtocolWaits(&snapshot, p.references, p.lists)
			if p.uses.update(p.cleanupWaits) {
				// La próxima pasada vuelve a decidir qué adquisiciones suspenden
				// después de estabilizar las esperas externas.
				for _, f := range snapshot.Funcs {
					f.LockWait = false
				}
				continue
			}
			*p.prog = snapshot
			break
		}
	}
}

func (p *programCheck) checkBodies(headerErrs map[*checker][]syntax.Error) bool {
	changed := false
	for _, file := range p.files {
		c := p.checkers[file]
		c.errs = append([]syntax.Error(nil), headerErrs[c]...)
		c.concreteChanged = false
		c.taskEffectsChanged = false
		c.taskPositions = map[ir.Expr]syntax.Pos{}
		c.autoCleanups = map[cleanupSite]bool{}
		for _, fn := range c.module.Funcs {
			if fn.Bridge != nil || fn.IsMathDeclaration() {
				continue
			}
			c.funcBody(fn, p.funcDecls[fn])
			if !fn.ValueOrError && valueOrError(fn) {
				fn.ValueOrError = true
				changed = true
			}
		}
		if c.concreteChanged || c.taskEffectsChanged {
			changed = true
		}
	}
	return changed
}

func (p *programCheck) checkVariadicBodies() bool {
	changed := false
	for i := 0; i < len(p.references.helpers); i++ {
		helper := p.references.helpers[i]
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
	return changed
}

func (p *programCheck) finalChecks() {
	for _, helper := range p.references.helpers {
		helper.owner.module.Funcs = append(helper.owner.module.Funcs, helper.fn)
		p.funcDecls[helper.fn] = helper.decl
	}
	p.uses.check(p.references, p.cleanupWaits)
	p.checkInterfaceCopies()
	finishTypeListMethods(p.lists, p.references)
	p.checkCleanupsAndTasks()
	p.checkWaits()
}

func (p *programCheck) checkInterfaceCopies() {
	// Con los retornos estables, señalar las copias en el método que las exige.
	for _, iface := range p.prog.Interfaces {
		reported := map[*ir.Func]bool{}
		for _, owner := range iface.Implementors {
			for i, method := range iface.MethodSets[owner] {
				want := iface.Methods[i].ReturnBorrow
				origin := methodOrigin(method)
				// El método pudo especializarse antes de fijar el origen del retorno.
				method.ReturnBorrow = origin.ReturnBorrow
				if method.ReturnBorrow.ForSignature(want) != method.ReturnBorrow && !reported[origin] {
					reported[origin] = true
					if d := p.funcDecls[origin]; d != nil {
						p.references.owners[origin.Module].interfaceCloneError(origin, want, iface.Name)
					}
				}
			}
		}
	}
}

func (p *programCheck) checkCleanupsAndTasks() {
	cleanups := cleanupBindings(p.prog)
	cleanupEffects := map[*ir.Block][]cleanupSite{}
	for _, file := range p.files {
		p.checkers[file].checkAutomaticCleanups(cleanups, p.cleanupWaits, cleanupEffects)
	}
	var threadSources *threadBoundSources
	for _, file := range p.files {
		c := p.checkers[file]
		if len(c.taskPositions) > 0 {
			if threadSources == nil {
				threadSources = newThreadBoundSources(p.prog, p.methods)
				threadSources.cleanups = cleanupEffects
				threadSources.cleanupTypes = cleanups
			}
			for _, fn := range c.module.Funcs {
				c.checkThreadBoundValues(threadSources, fn)
			}
		}
		c.taskWarnings(c.module.Funcs)
	}
	if threadSources != nil && slices.ContainsFunc(p.prog.Modules, func(m *ir.Module) bool { return len(m.Globals) > 0 }) {
		shared := threadSources.sharedGlobals(p.prog)
		for _, file := range p.files {
			p.checkers[file].checkGlobals(shared)
		}
	}
}

func (p *programCheck) checkWaits() {
	for _, file := range p.files {
		p.checkers[file].checkLockWaits(p.blockingWaits)
	}
	for _, file := range p.files {
		c := p.checkers[file]
		for _, fn := range c.module.Funcs {
			if fn.Bridge != nil {
				continue
			}
			if fn.Name == "[dispose]" {
				_, receipt := fn.Ret.(*ir.Async)
				fn.ExplicitCleanupOnly = receipt || p.cleanupWaits[fn]
			} else if fn.Waits && fn.Name == "[lock]" {
				c.errf(p.funcDecls[fn].Pos, "[lock] no puede esperar mientras toma el permiso; espera antes de llamar a lock")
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
					c.untilWaits(value.Condition, c.taskPositions[value], p.blockingWaits)
				case *ir.FuncRef:
					if value.RustCallback && value.Awaitable {
						for _, param := range value.Func.Params {
							if param.Mode != "*" && (!ir.IsPrimitive(param.Type) || ir.IsText(param.Type)) {
								c.errf(syntax.Pos{Line: value.Line, Col: value.Col}, "guardar este callback que espera conservaría un argumento prestado; pásalo directamente por nombre")
								break
							}
						}
					}
				}
				return true
			})
		}
	}
}

func (p *programCheck) result() (*ir.Program, []syntax.Error) {
	errs := unusedUnsafeWarnings(p.unsafeUses)
	for _, file := range p.files {
		errs = append(errs, p.checkers[file].errs...)
	}
	sort.SliceStable(errs, func(i, j int) bool {
		a, b := errs[i], errs[j]
		if a.File != b.File {
			return a.File < b.File
		}
		return a.Pos.Line < b.Pos.Line || a.Pos.Line == b.Pos.Line && a.Pos.Col < b.Pos.Col
	})
	for _, file := range p.files {
		p.prog.Unions = append(p.prog.Unions, p.checkers[file].module.Unions...)
	}
	if p.preludeFile != nil && !p.library.used {
		// Una coincidencia de nombre (por ejemplo, un campo llamado Box) pudo
		// activar el preludio. Sus pasadas de inferencia no deben alterar el Rust.
		return checkProgram(p.files[:len(p.files)-1], nil, p.editor.reset())
	}
	if p.asm != nil {
		p.asm.finish(p.prog)
	}
	return p.prog, errs
}
