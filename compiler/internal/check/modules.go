package check

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
	"github.com/my-rv/zeruleang/compiler/stdlib"
)

func visibility(vis, fallback string) string {
	if vis == "" {
		return fallback
	}
	return vis
}

func (p *programCheck) registerTypes(c *checker, attrs map[*syntax.StructDecl]ir.StructAttrs) {
	file, m := c.file, c.module
	for _, d := range file.Types {
		_, primitive := ir.Lookup(d.Name)
		if primitive || prelude[d.Name] || d.Name == "this" || p.declarations[file][d.Name] != nil {
			c.errf(d.Pos, "%s already exists or is reserved", d.Name)
			continue
		}
		vis := visibility(d.Vis, "loc")
		if vis == "prv" {
			c.errf(d.Pos, "prv is only for fields or methods; use loc")
		}
		decl := &ir.GroupDecl{Name: d.Name, Vis: vis, Module: m}
		a := &groupAlias{decl: decl, syntax: d.Type, owner: c}
		c.aliases[d.Name] = a
		p.aliases[decl] = a
		p.declarations[file][d.Name] = decl
	}

	for _, d := range file.Interfaces {
		if p.declarations[file][d.Name] != nil || prelude[d.Name] || d.Name == "this" {
			c.errf(d.Pos, "%s already exists or is reserved; use another name", d.Name)
			continue
		}
		if _, ok := ir.Lookup(d.Name); ok {
			c.errf(d.Pos, "%s already exists or is reserved", d.Name)
			continue
		}
		i := &ir.Interface{Name: d.Name, Module: m, Vis: visibility(d.Vis, "loc"), Explicit: d.Explicit}
		if i.Vis == "prv" {
			c.errf(d.Pos, "prv is only for fields or methods; use loc")
		}
		i.TypeParams = c.makeTypeParams(d.TypeParams)
		c.typeParams = nil
		c.interfaces[d.Name] = i
		p.declarations[file][d.Name] = i
		p.interfaceDecls[i] = d
		m.Interfaces = append(m.Interfaces, i)
		p.prog.Interfaces = append(p.prog.Interfaces, i)
	}
	for _, d := range file.Structs {
		_, primitive := ir.Lookup(d.Name)
		if primitive || (prelude[d.Name] && file != p.preludeFile) || d.Name == "this" || p.declarations[file][d.Name] != nil {
			c.errf(d.Pos, "%s already exists or is reserved; use another name", d.Name)
			continue
		}
		vis := visibility(d.Vis, "loc")
		if vis == "prv" {
			c.errf(d.Pos, "prv is only for fields or methods; use loc")
		}
		st := &ir.Struct{COpaque: d.COpaque, Name: d.Name, Vis: vis, Module: m, Attrs: attrs[d], Protocols: map[string]*ir.Func{}}
		if d.RustPath != "" {
			if prior := c.rustTypes[d.RustPath]; prior != nil {
				if prior.RustPublic == "" && d.RustPublic != "" {
					prior.RustPublic = d.RustPublic
				}
				c.structs[d.Name], p.declarations[file][d.Name] = prior, prior
				continue
			}
			st.RustPath, st.RustPublic = d.RustPath, d.RustPublic
			c.rustTypes[d.RustPath] = st
		}
		st.TypeParams = c.makeTypeParams(d.TypeParams)
		c.typeParams = nil
		c.structs[d.Name] = st
		if file == p.preludeFile {
			p.library.structs[d.Name] = st
		}
		p.declarations[file][d.Name] = st
		p.structDecls[st] = d
		m.Structs = append(m.Structs, st)
		p.prog.Structs = append(p.prog.Structs, st)
		c.substructHeaders(st, d, p.prog, p.structDecls)
	}
	c.enumHeaders(file, p.prog)
	for _, en := range m.Enums {
		p.declarations[file][en.Name] = en
	}
}

func (p *programCheck) registerValues(c *checker) {
	file, m := c.file, c.module
	for _, d := range file.Constants {
		_, primitive := ir.Lookup(d.Name)
		if primitive || prelude[d.Name] || d.Name == "this" || p.declarations[file][d.Name] != nil {
			c.errf(d.Pos, "%s already exists or is reserved; use another name", d.Name)
			continue
		}
		vis := visibility(d.Vis, "loc")
		if vis == "prv" {
			c.errf(d.Pos, "prv is only for fields or methods; use loc")
		}
		v := &ir.Constant{Name: d.Name, Module: m, Vis: vis, T: ir.Invalid}
		c.constants[d.Name], p.declarations[file][d.Name] = v, v
		c.constantDecls[v] = &constantInfo{owner: c, syntax: d}
	}
	for _, d := range file.Globals {
		_, primitive := ir.Lookup(d.Name)
		if primitive || prelude[d.Name] || d.Name == "this" || p.declarations[file][d.Name] != nil {
			c.errf(d.Pos, "%s already exists or is reserved; use another name", d.Name)
			continue
		}
		vis := visibility(d.Vis, "loc")
		if vis == "prv" {
			c.errf(d.Pos, "prv is only for fields or methods; use loc")
		}
		g := &ir.Global{Module: m, Vis: vis}
		g.Var = &ir.Var{Name: d.Name, Type: ir.Invalid, Global: g}
		c.globals[d.Name] = &varInfo{v: g.Var, pos: d.Pos}
		p.declarations[file][d.Name] = g
		m.Globals = append(m.Globals, g)
	}
	for _, d := range p.looseFuncs(c) {
		if d.Receiver != "" {
			continue
		}
		if c.aliases[d.Name] != nil {
			c.errf(d.Pos, "%s is already reserved; use another name", d.Name)
			continue
		}
		_, primitive := ir.Lookup(d.Name)
		if primitive || prelude[d.Name] || d.Name == "this" || p.declarations[file][d.Name] != nil {
			c.errf(d.Pos, "%s already exists or is reserved; use another name", d.Name)
			continue
		}
		vis := visibility(d.Vis, "loc")
		if vis == "prv" {
			c.errf(d.Pos, "prv is only for fields or methods; use loc")
		}
		fn := &ir.Func{Name: d.Name, Vis: vis, Module: m, Ret: ir.Void, Bridge: d.Bridge, Loose: strings.HasPrefix(d.Name, loosePrefix)}
		if d.Bridge != nil {
			fn.Waits = d.Bridge.Waits()
			fn.Body = &ir.Block{}
		}
		fn.TypeParams = c.makeFunctionTypeParams(d)
		c.typeParams = nil
		c.funcs[d.Name], c.fpos[d.Name], p.declarations[file][d.Name], p.funcDecls[fn] = fn, d.Pos, fn, d
		m.Funcs = append(m.Funcs, fn)
		p.prog.Funcs = append(p.prog.Funcs, fn)
	}
}

// Un nombre nativo sin declaración en la IR participa en las mismas
// comprobaciones de visibilidad y colisiones que los demás imports.
type nativeName string

func (n nativeName) DeclName() string     { return string(n) }
func (nativeName) DeclModule() *ir.Module { return nil }
func (nativeName) Visibility() string     { return "pub" }

func (c *checker) importedName(alias string) string {
	name, _ := c.imports[alias].(nativeName)
	return string(name)
}

func (p *programCheck) nativeExport(name string) ir.Declaration {
	if st := p.library.lookup(name); st != nil {
		return st
	}
	if t := timeExport(name); t != nil {
		return t
	}
	switch name {
	case "HashMap":
		return ir.HashMap
	case "HashSet":
		return ir.HashSet
	case "Atomic":
		return ir.Atomic
	case "CancelToken":
		return ir.CancelToken
	case "Asm":
		if p.asm == nil {
			p.asm = newAsmModule()
		}
		return p.asm.arch
	}
	return nativeName(name)
}

func (p *programCheck) resolveImports() {
	for _, file := range p.files {
		c := p.checkers[file]
		for _, imp := range file.Imports {
			standard := stdlib.NativeModule(imp.Path)
			if strings.HasPrefix(imp.Path, "zr:") && !standard && imp.Target == nil {
				c.errf(imp.Pos, "unknown standard module %s; check the import", imp.Path)
				continue
			}
			if imp.Extend || imp.Target == nil && !standard {
				continue
			}
			for _, name := range imp.Names {
				d := p.declarations[imp.Target][name.Name]
				if standard && stdlib.ModuleOf(name.Name) == imp.Path {
					d = p.nativeExport(name.Name)
				}
				if d == nil {
					c.errf(imp.Pos, "%s does not exist in %s; check the imported name", name.Name, imp.Path)
					continue
				}
				if d.Visibility() == "itn" && imp.Target.Package != file.Package {
					c.errf(imp.Pos, "%s is itn in the other package; use pub to export it", name.Name)
					continue
				}
				if d.Visibility() != "itn" && d.Visibility() != "pub" {
					c.errf(imp.Pos, "%s is loc and cannot be imported; use itn or pub", name.Name)
					continue
				}
				if name.Alias != "_" {
					_, primitive := ir.Lookup(name.Alias)
					if p.declarations[file][name.Alias] != nil || c.imports[name.Alias] != nil || primitive || prelude[name.Alias] || name.Alias == "this" {
						c.errf(imp.Pos, "%s already exists in the module; rename the import with as", name.Alias)
						continue
					}
					c.imports[name.Alias] = d
				}
				if _, ok := d.(nativeName); ok {
					continue
				}
				c.module.Imports = append(c.module.Imports, ir.Import{Name: name.Alias, Decl: d})
				if name.Alias == "_" {
					continue
				}
				switch d := d.(type) {
				case *ir.Constant:
					c.constants[name.Alias] = d
				case *ir.Global:
					c.globals[name.Alias] = &varInfo{v: d.Var, pos: name.Pos}
				case *ir.Interface:
					c.interfaces[name.Alias] = d
				case *ir.GroupDecl:
					c.aliases[name.Alias] = p.aliases[d]
				case *ir.Struct:
					c.structs[name.Alias] = d
					c.importSubstructs(name.Alias, d)
				case *ir.Enum:
					c.enums[name.Alias] = d
					if imp.Path == asmModule {
						c.asm = p.asm
					}
				case *ir.Func:
					c.funcs[name.Alias], c.fpos[name.Alias] = d, name.Pos
				}
			}
		}
	}
}

func (p *programCheck) importExtensions() {
	for _, file := range p.files {
		c := p.checkers[file]
		for _, imp := range file.Imports {
			if !imp.Extend || imp.Target == nil {
				continue
			}
			target := p.checkers[imp.Target]
			for _, n := range imp.Names {
				found := c.importLoose(target, n)
				for owner, ms := range target.extensions {
					if n.Owner != "" {
						break
					}
					fn := ms[n.Name]
					if fn == nil || fn.Module != target.module {
						continue
					}
					found = true
					if fn.Vis != "itn" && fn.Vis != "pub" {
						c.errf(n.Pos, "extension %s is loc; use itn or pub", n.Name)
						continue
					}
					if fn.Vis == "itn" && fn.Module.Package != c.module.Package {
						c.errf(n.Pos, "extension %s is itn in the other package; use pub to export it", n.Name)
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
					if builtinReceiverMethod(owner, n.Alias) || p.methods[base][n.Alias] != nil {
						c.warnf(n.Pos, "%s already has its own %s, which shadows this extension; to use it, rename it with as", owner, n.Alias)
						continue
					}
					if c.extensions[owner][n.Alias] != nil {
						c.errf(n.Pos, "the extension %s collides with another one; rename it with as", n.Alias)
						continue
					}
					if c.extensionNameOverlaps(fn, n.Alias) {
						c.errf(n.Pos, "multiple %s extensions match the same type; rename one with as", n.Alias)
						continue
					}
					if c.extensions[owner] == nil {
						c.extensions[owner] = map[string]*ir.Func{}
					}
					c.extensions[owner][n.Alias] = fn
				}
				if !found {
					c.errf(n.Pos, "%s is not an extension of %s; use import for declarations", n.Name, imp.Path)
				}
			}
		}
	}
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
	probe := c.constraintProbe()
	probe.checkConstraints(fn.ReceiverParams, args, syntax.Pos{})
	return len(probe.errs) == 0
}

func (c *checker) method(owner ir.Type, name string, associated bool) *ir.Func {
	if fn := ir.CollectionMethod(owner, name, associated); fn != nil {
		return fn
	}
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
	// El método propio tapa a las extensiones con su nombre.
	own := f != nil || !associated && builtinReceiverMethod(owner, name)
	if !associated && !own && c.extensions[base][name] != nil {
		f = c.extensions[base][name]
	}
	if !associated && !own {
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
	if !associated && !own {
		return c.interfaceExtension(owner, name)
	}
	return nil
}

func (c *checker) memberVisible(vis string, owner ir.Type, p syntax.Pos, name string) bool {
	// El cuerpo genérico ya se revisó, y quien llamó puede usar su propio tipo.
	if c.fn != nil && c.fn.Concrete {
		return true
	}
	if vis == "prv" && (c.fn == nil || !sameOwner(c.fn.Owner, owner) || c.fn.Extension) {
		c.errf(p, "%s is prv; use it only inside methods of %s", name, owner.String())
		return false
	}
	if decl, ok := owner.(ir.Declaration); vis == "loc" && ok && decl.DeclModule() != c.module {
		c.errf(p, "%s is loc; use itn or pub to access it from another file", name)
		return false
	}
	if decl, ok := owner.(ir.Declaration); vis == "itn" && ok && decl.DeclModule().Package != c.module.Package {
		c.errf(p, "%s is itn in the other package; use pub to export it", name)
		return false
	}
	return true
}

func (c *checker) typeVisible(t ir.Type, p syntax.Pos) bool {
	if decl, ok := t.(ir.Declaration); ok && decl.Visibility() == "itn" && decl.DeclModule().Package != c.module.Package {
		c.errf(p, "type %s is itn in the other package; use pub to export it", decl.DeclName())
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
			c.errf(p, "type %s is loc; use itn or pub to expose it to another file", t.Name)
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
			c.errf(p, "type %s is loc; use itn or pub to expose it to another file", t.Name)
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
			c.errf(p, "type %s is loc; use itn or pub to expose it to another file", t.Name)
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
	if t, ok := c.imports[name].(*ir.TimeType); ok {
		return t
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
