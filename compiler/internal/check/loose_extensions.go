package check

import (
	"fmt"
	"regexp"
	"slices"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Una extensión de Iterable<T> no tiene un tipo dueño, y una función asociada
// declarada fuera del archivo de su tipo tampoco. Las dos son funciones libres
// con un nombre interno, que solo se llaman con la forma de un método.
type looseExtension struct {
	owner string // el nombre escrito antes de : o de .
	name  string
	decl  *syntax.FuncDecl
	fn    *ir.Func
}

type looseKey struct {
	owner ir.Type // nil para Iterable<T>
	name  string
}

const loosePrefix = "__zr_ext_"

var looseName = regexp.MustCompile(loosePrefix + `\d+_`)

// looseFuncs separa esas extensiones sin cambiar el árbol del archivo, que el
// editor también lee.
func (p *programCheck) looseFuncs(c *checker) []*syntax.FuncDecl {
	if c.funcDecls != nil {
		return c.funcDecls
	}
	out := make([]*syntax.FuncDecl, 0, len(c.file.Funcs))
	for _, d := range c.file.Funcs {
		iterable := d.Receiver == "Iterable" && !d.Associated && !c.userName(d.Receiver)
		if !iterable && !(d.Associated && !d.Protocol && c.foreignOwner(d.Receiver)) {
			out = append(out, d)
			continue
		}
		free := *d
		free.Receiver, free.ReceiverMark, free.ReceiverParams, free.ReceiverArgs = "", "", nil, nil
		free.Associated = false
		free.Name = fmt.Sprintf("%s%d_%s", loosePrefix, len(c.loose), d.Name)
		free.Vis = visibility(d.Vis, "itn")
		if iterable && !c.iterableDecl(d, &free) {
			continue
		}
		c.loose = append(c.loose, &looseExtension{owner: d.Receiver, name: d.Name, decl: &free})
		out = append(out, &free)
	}
	c.funcDecls = out
	return out
}

// foreignOwner dice si el tipo se declaró en otro archivo o es del lenguaje.
func (c *checker) foreignOwner(name string) bool {
	if name == "" {
		return false
	}
	if _, ok := ir.Lookup(name); ok {
		return true
	}
	if c.importsName(name) {
		return true
	}
	return prelude[name] && !c.userName(name)
}

// Los imports todavía no están resueltos cuando se separan las funciones.
func (c *checker) importsName(name string) bool {
	return slices.ContainsFunc(c.file.Imports, func(imp *syntax.ImportDecl) bool {
		return !imp.Extend && slices.ContainsFunc(imp.Names, func(n syntax.ImportName) bool { return n.Alias == name })
	})
}

func (c *checker) iterableDecl(d, free *syntax.FuncDecl) bool {
	if len(d.ReceiverArgs) != 1 {
		c.errf(d.Pos, "an extension of Iterable says what it goes over; use Iterable<T>.%s", d.Name)
		return false
	}
	if d.Protocol {
		c.errf(d.Pos, "an extension declares no protocols")
		return false
	}
	params := slices.Clone(d.ReceiverParams)
	arg := d.ReceiverArgs[0]
	name := receiverParamName(arg.Type)
	declared := slices.ContainsFunc(params, func(p *syntax.TypeParam) bool { return p.Name == name })
	_, primitive := ir.Lookup(name)
	if len(arg.Constraints) > 0 || name != "" && !declared && !primitive && !prelude[name] && !c.userName(name) && !c.importsName(name) {
		params = append(params, &syntax.TypeParam{Pos: arg.Type.Pos, Name: name, Constraints: arg.Constraints})
	}
	self := "Iterable_" + d.Name
	params = append(params, &syntax.TypeParam{Pos: d.Pos, Name: self, Constraints: []*syntax.TypeExpr{
		{Pos: arg.Type.Pos, Name: "Iterable", Args: []*syntax.TypeExpr{arg.Type}}}})
	free.TypeParams = append(params, d.TypeParams...)
	free.Params = append([]*syntax.Param{{Pos: d.Pos, Name: "this", Type: &syntax.TypeExpr{Pos: d.Pos, Name: self, Mark: d.ReceiverMark}}}, d.Params...)
	return true
}

func (p *programCheck) registerLoose() {
	for _, file := range p.files {
		c := p.checkers[file]
		for _, ext := range c.loose {
			ext.fn = c.funcs[ext.decl.Name]
			if ext.fn == nil {
				continue
			}
			key := looseKey{name: ext.name}
			if ext.owner != "Iterable" || c.userName("Iterable") {
				if key.owner = c.looseOwner(ext.owner); key.owner == nil {
					c.unknownType(ext.decl.Pos, ext.owner)
					continue
				}
			}
			c.addLoose(key, ext.fn, ext.name, ext.decl.Pos)
		}
	}
}

func (c *checker) looseOwner(name string) ir.Type {
	return c.ownerType(name)
}

func (c *checker) addLoose(key looseKey, fn *ir.Func, name string, pos syntax.Pos) {
	if prior := c.looseExts[key]; prior != nil && prior != fn {
		c.errf(pos, "multiple %s extensions match the same type; rename one with as", name)
		return
	}
	if key.owner != nil && c.ownAssociated(key.owner, name) {
		c.warnf(pos, "%s already has its own %s, which shadows this extension", key.owner, name)
		return
	}
	if c.looseExts == nil {
		c.looseExts = map[looseKey]*ir.Func{}
	}
	c.looseExts[key] = fn
}

func (c *checker) ownAssociated(owner ir.Type, name string) bool {
	if t, ok := owner.(*ir.TimeType); ok {
		if ir.IsMoment(t) {
			return name == "now" || t == ir.DateTime && (name == "from" || name == "parse" || name == "fromMillis")
		}
		return slices.ContainsFunc(ir.TimeUnits[:], func(u ir.TimeUnit) bool { return u.Constructor == name })
	}
	return c.method(owner, name, true) != nil
}

// importLoose trae una extensión suelta. Devuelve false si el archivo no la tiene.
func (c *checker) importLoose(target *checker, n syntax.ImportName) bool {
	found := false
	for _, ext := range target.loose {
		if ext.name != n.Name || n.Owner != "" && n.Owner != ext.owner || n.Owner == "" && ext.owner != "Iterable" || ext.fn == nil {
			continue
		}
		found = true
		if ext.fn.Vis != "itn" && ext.fn.Vis != "pub" {
			c.errf(n.Pos, "extension %s is loc; use itn or pub", n.Name)
			continue
		}
		if ext.fn.Vis == "itn" && ext.fn.Module.Package != c.module.Package {
			c.errf(n.Pos, "extension %s is itn in the other package; use pub to export it", n.Name)
			continue
		}
		if n.Alias == "_" {
			continue
		}
		key := looseKey{name: n.Alias}
		if ext.owner != "Iterable" {
			key.owner = target.looseOwner(ext.owner)
		}
		c.addLoose(key, ext.fn, n.Alias, n.Pos)
	}
	return found
}

// looseCall devuelve la función suelta que nombra una llamada, si el tipo no
// tiene un método propio con ese nombre. El receptor pasa como argumento.
func (c *checker) looseCall(e *syntax.Call, f *syntax.Selector) (*ir.Func, *syntax.Call) {
	if len(c.looseExts) == 0 || f.Optional || f.Protocol {
		return nil, nil
	}
	if f.Associated {
		id, ok := unparen(f.X).(*syntax.Ident)
		if !ok {
			return nil, nil
		}
		owner := c.looseOwner(id.Name)
		if owner == nil {
			return nil, nil
		}
		return c.looseExts[looseKey{owner, f.Name}], e
	}
	fn := c.looseExts[looseKey{name: f.Name}]
	if fn == nil {
		return nil, nil
	}
	t := c.typeHint(f.X)
	if t == nil || t == ir.Invalid || builtinReceiverMethod(t, f.Name) || c.method(t, f.Name, false) != nil {
		return nil, nil
	}
	elem := c.iterElement(t, true)
	if elem == nil {
		return nil, nil
	}
	pattern := fn.Params[0].Type.(*ir.TypeParam)
	for _, b := range pattern.Constraints {
		sub := map[*ir.TypeParam]ir.Type{}
		inferType(b.Elem, elem, sub)
		if ir.Substitute(b.Elem, sub) != elem {
			return nil, nil
		}
	}
	call := *e
	call.Args = append([]syntax.Expr{f.X}, e.Args...)
	return fn, &call
}
