package check

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func (p *programCheck) checkHeaders() {
	// Una interfaz de Extern puede usarse también como tipo de zerulean. Al
	// resolver esos usos ordinarios se conserva el trait correspondiente.
	for _, file := range p.files {
		c := p.checkers[file]
		for _, d := range file.Constants {
			if _, ts := c.externNew(d.Value); len(ts) == 1 {
				if i := c.interfaces[ts[0].Name]; i != nil {
					i.ExternOnly = true
				}
			}
		}
	}
	for _, file := range p.files {
		p.checkers[file].resolveBounds()
	}
	for _, file := range p.files {
		c := p.checkers[file]
		p.typeHeaders(c)
		p.methodHeaders(c)
	}
	p.checkLayouts()
	p.functionSignatures()
	p.registerLoose()
	p.importExtensions()
	p.checkConstraints()
	p.checkTypeDeclarations()
	p.checkFieldCycles()
	p.checkEntry()
}

func (p *programCheck) typeHeaders(c *checker) {
	for _, i := range c.module.Interfaces {
		if d := p.interfaceDecls[i]; d != nil {
			c.typeParams = map[string]*ir.TypeParam{}
			for _, param := range i.TypeParams {
				c.typeParams[param.Name] = param
			}
			c.interfaceSignatures(i, d)
			c.typeParams = nil
		}
	}
	for _, st := range c.module.Structs {
		c.typeParams = map[string]*ir.TypeParam{}
		for _, param := range st.TypeParams {
			c.typeParams[param.Name] = param
		}
		for _, te := range p.structDecls[st].Interfaces {
			t := c.resolveType(te)
			if i, ok := t.(*ir.Interface); ok {
				st.Interfaces = append(st.Interfaces, i)
			} else if t != ir.Invalid {
				c.errf(te.Pos, "%s is not an interface", te.Name)
			}
		}

		if ir.IsSystemMem(st) || ir.IsArenaMem(st) {
			c.nativeMemoryMethods(st)
		}
		for _, d := range p.structDecls[st].Fields {
			if st.FieldByName(d.Name) != nil {
				c.errf(d.Pos, "duplicate field %s in %s", d.Name, st.Name)
				continue
			}
			t := c.resolveType(d.Type)
			if containsActive(t) {
				c.errf(d.Pos, "ActiveLock and LockOptions cannot be stored in fields")
			}
			if containsKeys(t) {
				c.errf(d.Pos, "lock keys cannot be stored in fields; pass them as a parameter")
			}
			if containsToken(t) {
				c.errf(d.Pos, "lock token cannot be stored in a field; pass it as a parameter")
			}
			if containsStoredGroup(t) {
				c.errf(d.Pos, "an argument group cannot be stored in a field; use a struct")
				t = ir.Invalid
			}
			if d.Optional {
				t = ir.OptionalOf(t)
			}
			st.Fields = append(st.Fields, &ir.Field{Name: d.Name, Type: t, Fixed: d.Fixed, Optional: d.Optional, Vis: visibility(d.Vis, "loc")})
		}
	}
	c.typeParams = nil
}

func (p *programCheck) methodHeaders(c *checker) {
	for _, d := range p.looseFuncs(c) {
		if d.Receiver == "" {
			continue
		}
		c.typeParams = map[string]*ir.TypeParam{}
		receiverParams := c.makeTypeParams(d.ReceiverParams)
		owner := c.ownerType(d.Receiver)
		if owner == nil {
			c.unknownType(d.Pos, d.Receiver)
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
			c.errf(d.Pos, "an extension cannot declare associated functions or protocols")
			continue
		}
		if extension {
			fallback = "itn"
		}
		table := p.methods
		key := owner
		// Lo que zr:time añade a sus tipos nativos viene con ellos.
		if extension && !(c.module.Package == "zr:time" && ir.IsTime(owner)) {
			table = c.extensions
			key = target
		}
		if en, ok := owner.(*ir.Enum); ok {
			if d.Associated && (d.Name == "values" || d.Name == "fromKey" || d.Name == "fromValue") {
				c.errf(d.Pos, "%s:%s is already reserved by the enum; use another name", en.Name, d.Name)
				continue
			}
			if d.ReceiverMark == "*" {
				c.errf(d.Pos, "cases of %s are copied; remove the receiver mark", en.Name)
			}
		}
		if table[key] == nil {
			table[key] = map[string]*ir.Func{}
		}
		if ir.IsError(owner) && p.methods[owner][d.Name] != nil {
			c.errf(d.Pos, "%s already exists in %s", d.Name, d.Receiver)
			continue
		}
		name := d.Name
		if name == "[[]]" && d.ReceiverMark == "&" {
			name = mutableIndex
		}
		if table[key][name] != nil {
			if d.Bridge != nil && table[key][name].Bridge != nil {
				continue
			}
			c.errf(d.Pos, "%s already exists in %s", d.Name, d.Receiver)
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
		table[key][name], p.funcDecls[fn] = fn, d
		if d.Protocol {
			if en, ok := owner.(*ir.Enum); ok {
				switch d.Name {
				case "[dispose]":
					en.Disposable = true
				case "[clone]":
					en.CloneMethod = fn
				}
			}
			if st, ok := owner.(*ir.Struct); ok {
				st.Protocols[name] = fn
			}
		}
		c.module.Funcs = append(c.module.Funcs, fn)
		p.prog.Funcs = append(p.prog.Funcs, fn)
	}
}

func (p *programCheck) checkLayouts() {
	// Los métodos de un enum pueden cambiar si un campo se copia.
	for _, st := range p.prog.Structs {
		st.Small = !ir.IsHandleType(st) && !ir.IsArenaMem(st) && st.RustPath == "" && st.Protocols["[dispose]"] == nil && ir.CloneProtocol(st) == nil
		st.CopyGeneric = st.Small && len(st.TypeParams) > 0
		for _, f := range st.Fields {
			st.Small = st.Small && smallField(f.Type)
			st.CopyGeneric = st.CopyGeneric && genericCopyField(f.Type)
		}
	}
	for _, file := range p.files {
		p.checkers[file].resolveBounds()
	}
	for _, fn := range p.prog.Funcs {
		if fn.ConditionalReceiver {
			inheritReceiverBounds(fn)
		}
	}
	for _, file := range p.files {
		c := p.checkers[file]
		for _, st := range c.module.Structs {
			c.validateStructLayout(st, p.structDecls[st].Pos)
		}
	}
}

func (p *programCheck) functionSignatures() {
	for _, file := range p.files {
		c := p.checkers[file]
		for _, fn := range c.module.Funcs {
			c.fn = fn
			c.typeParams = c.functionTypes(fn)
			d := p.funcDecls[fn]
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
}

func (p *programCheck) checkConstraints() {
	for _, file := range p.files {
		c := p.checkers[file]
		for _, fn := range c.module.Funcs {
			if fn.Name != "[iterator]" {
				continue
			}
			fn.IteratorNext = c.method(fn.Ret, "next", false)
			if c.iterElement(fn.Ret, false) == nil {
				c.errf(p.funcDecls[fn].Pos, "[iterator] must return an Iterator<T>; add %s to the return type", iteratorNextSignature)
			}
		}
	}
	ir.RefreshInstances()
	for _, file := range p.files {
		c := p.checkers[file]
		c.headers = false
		for _, pending := range c.pending {
			c.checkConstraints(pending.ps, pending.args, pending.pos)
		}
		c.pending = nil
	}
}

func (p *programCheck) checkTypeDeclarations() {
	for _, file := range p.files {
		c := p.checkers[file]
		for _, d := range file.Types {
			a := c.aliases[d.Name]
			if a != nil && a.owner == c {
				t := c.resolveAlias(a)
				if t != ir.Invalid && t.Kind() != ir.KGroup && t.Kind() != ir.KUnion && !strings.HasPrefix(file.Path, "c:") {
					c.errf(d.Pos, "type needs an argument group shape or a union: type %s = { fields } or A | B", d.Name)
				}
			}
		}
	}
	for _, file := range p.files {
		c := p.checkers[file]
		for _, st := range c.module.Structs {
			for _, i := range st.Interfaces {
				c.conforms(st, i, p.structDecls[st].Pos, true)
			}
		}
	}
	for _, file := range p.files {
		p.checkers[file].enumDecls(file, p.prog)
	}
	for _, file := range p.files {
		c := p.checkers[file]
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
	for _, file := range p.files {
		c := p.checkers[file]
		for _, imp := range file.Imports {
			if imp.Target == nil || imp.Extend {
				continue
			}
			for _, n := range imp.Names {
				if shape, ok := p.declarations[imp.Target][n.Name].(*ir.GroupDecl); ok && c.aliases[n.Alias] != nil {
					c.typeVisible(shape.Shape, imp.Pos)
				}
				if fn, ok := p.declarations[imp.Target][n.Name].(*ir.Func); ok && c.funcs[n.Alias] == fn {
					c.signatureVisible(fn, imp.Pos)
				}
			}
		}
	}
}

func (p *programCheck) checkFieldCycles() {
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
					for _, c := range p.checkers {
						if c.module == st.Module {
							decl := p.structDecls[st]
							if decl == nil && st.Base != nil {
								decl = p.structDecls[st.Base]
							}
							if decl == nil {
								continue
							}
							c.errf(decl.Pos, "%s contains a cycle of by-value fields; use another type", st.Name)
						}
					}
				} else {
					visit(child)
				}
			}
		}
		visiting[st], done[st] = false, true
	}
	for _, st := range p.prog.Structs {
		visit(st)
	}
}

func (p *programCheck) checkEntry() {
	entry := p.checkers[p.files[0]]
	for _, c := range p.checkers {
		c.entry = entry.funcs["main"]
	}
	if main := entry.funcs["main"]; main == nil || main.Module != entry.module {
		entry.errf(syntax.Pos{Line: 1, Col: 1}, "missing main(): it is the program entry point")
	} else if d := p.funcDecls[main]; len(d.Params) > 0 || d.Ret != nil && main.Ret != ir.I32 || len(d.TypeParams) > 0 {
		entry.errf(d.Pos, "main() takes no parameters or types, and can only return an i32, the exit code; read the arguments with stdp.args()")
	} else if main.UnsafeLevel != ir.UnsafeNone {
		entry.errf(p.funcDecls[main].Pos, "main() cannot be marked unsafe because it is the program entry point")
	}
}
