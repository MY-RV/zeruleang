// Package check revisa el AST (tipos, nombres, movimientos) y lo baja a la IR.
package check

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

type varInfo struct {
	rename        string // origen de un posible renombre, hasta saber si se reasigna
	fixedNumber   *ir.Const
	pointerTarget fieldPlace // origen conocido para mem.bytes, sin préstamo al tomar @
	group         *ir.GroupValue
	v             *ir.Var
	pos           syntax.Pos
	fixed         bool
	used          bool
	depth         int // cuántos for la rodean
}

type scope struct {
	narrowed map[fieldPlace]*ir.Var
	parent   *scope
	vars     map[string]*varInfo
	locals   []*ir.Var
	errors   []*varInfo
}

const (
	unassigned initialization = 1 << iota
	assigned
)

type loopCtx struct {
	unreachable  bool
	result       *blockReturn
	cursorLoans  []loan
	lexicalDepth int
	out          *ir.Loop
	label        string
	depth        int
	breaks       []*flowState
	conts        []*flowState
	borrowed     *ir.Var
	borrowedPath string
	scope        *scope
}

type checker struct {
	hints         map[hintKey]ir.Type // respuestas de la consulta de tipo en curso
	file          *syntax.File
	editor        *editorFile
	cloning       syntax.Expr
	openGet       syntax.Expr // get que se abre en valor y error
	methodReturns map[*ir.Func][]returnedBorrow
	exprPositions map[ir.Expr]syntax.Pos
	sourcePrelude *sourcePrelude
	lockContracts *lockContracts
	functionContext
	selectionBodies    map[*syntax.Block]string
	autoCleanups       map[cleanupSite]bool
	unsafeUses         map[unsafeBlockSite]bool
	rustTypes          map[string]*ir.Struct
	paramUses          map[parameterUse]bool
	taskTypeParams     map[taskTypeParameter]string
	variadicRefs       *variadicReferences
	concreteTypes      map[string]ir.Type
	globals            map[string]*varInfo
	globalUses         map[globalSite]*unsafeFrame
	constants          map[string]*ir.Constant
	constantDecls      map[*ir.Constant]*constantInfo
	taskPositions      map[ir.Expr]syntax.Pos
	taskReturns        map[*ir.Func][]ir.Expr
	blockTasks         map[ir.Expr][]ir.Expr
	protocolUses       *protocolUses
	textableUses       ir.TextableUses
	waitedTaskParams   map[*ir.Func]map[int]bool
	taskEffectsChanged bool
	defaultHelpers     map[defaultHelperKey]*ir.Func
	aliasActive        map[string]bool
	reserved           map[string]bool
	aliases            map[string]*groupAlias
	slots              map[*ir.Func][]paramSlot
	serial             int
	defaultActive      map[syntax.Expr]bool
	entry              *ir.Func
	module             *ir.Module
	imports            map[string]ir.Declaration
	asm                *asmModuleState
	methods            map[ir.Type]map[string]*ir.Func
	viewCopies         map[viewCopySite]bool
	structs            map[string]*ir.Struct
	enums              map[string]*ir.Enum
	errs               []syntax.Error
	funcs              map[string]*ir.Func
	fpos               map[string]syntax.Pos
	conformanceActive  map[conformanceKey]bool
	methodAmbiguities  map[methodKey]bool
	pendingBounds      []typeBounds
	interfaces         map[string]*ir.Interface
	errorType          *ir.Interface
	integerList        *ir.TypeList
	atomicMethods      map[string]*ir.Func
	unionTypes         map[string]*ir.Union
	concreteChanged    bool
	visibleActive      map[ir.Type]bool
	headers            bool
	pending            []constraintCheck
	typeParams         map[string]*ir.TypeParam
	extensions         map[ir.Type]map[string]*ir.Func
	loose              []*looseExtension
	looseExts          map[looseKey]*ir.Func
	funcDecls          []*syntax.FuncDecl
}

// Check revisa un programa de un archivo.
func Check(f *syntax.File) (*ir.Program, []syntax.Error) { return CheckProgram([]*syntax.File{f}) }

func (c *checker) warnf(p syntax.Pos, f string, a ...any) {
	c.errs = append(c.errs, syntax.Error{Severity: syntax.Warning, File: c.module.Path, Pos: p, Msg: fmt.Sprintf(f, a...)})
}
func (c *checker) errf(p syntax.Pos, f string, a ...any) {
	msg := fmt.Sprintf(f, a...)
	if strings.Contains(msg, loosePrefix) {
		msg = looseName.ReplaceAllString(msg, "")
	}
	c.errs = append(c.errs, syntax.Error{File: c.module.Path, Pos: p, Msg: msg})
}

func (c *checker) lookup(name string) *varInfo {
	for s := c.scope; s != nil; s = s.parent {
		if v, ok := s.vars[name]; ok {
			return v
		}
	}
	return c.globals[name]
}

// declare registra una variable. Sin shadowing: el nombre no puede existir en ningún
// scope de arriba ni en el módulo. Excepción: _nombre es re-inicializable.
func (c *checker) declare(name string, pos syntax.Pos, t ir.Type, fixed bool) *ir.Var {
	v := &ir.Var{Name: name, Type: t}
	if name == "_" {
		c.recordCleanup(t, pos)
		return v
	}
	if c.editor != nil {
		c.editor.declaration(pos, name, t)
	}
	_, primitive := ir.Lookup(name)
	switch old := c.lookup(name); {
	case c.imports[name] != nil:
		c.errf(pos, "%s already exists as an import; rename it with as", name)
	case old != nil && old.v.Global != nil:
		c.errf(pos, "%s already exists as a module variable; use another name", name)
	case old != nil && c.scope.vars[name] == old && old.fixed && strings.HasPrefix(name, "_"):
		c.errf(pos, "%s is fixed (!); use another name", name)
	case old != nil && strings.HasPrefix(name, "_") && c.scope.vars[name] != old:
		c.errf(pos, "%s already exists in an outer block (line %d); use another name", name, old.pos.Line)
	case old != nil && !strings.HasPrefix(name, "_"):
		c.errf(pos, "%s already exists (line %d); Zerulean forbids redeclaration and shadowing; use another name or _%s if it can be reinitialized", name, old.pos.Line, name)
	case c.constants[name] != nil:
		c.errf(pos, "%s already exists as a constant; use another name", name)
	case c.funcs[name] != nil:
		c.errf(pos, "%s already exists as a function (line %d)", name, c.fpos[name].Line)
	case c.interfaces[name] != nil:
		c.errf(pos, "%s already exists as an interface", name)
	case c.aliases[name] != nil:
		c.errf(pos, "%s already exists as an argument group shape", name)
	case c.enums[name] != nil:
		c.errf(pos, "%s already exists as an enum", name)
	case c.structs[name] != nil:
		c.errf(pos, "%s already exists as a struct", name)
	case name == "this" && c.fn != nil && c.fn.Loose && old == nil:
	case name == "this":
		c.errf(pos, "this is reserved for the method receiver")
	case prelude[name] || primitive:
		c.errf(pos, "%s is in the prelude; use another name", name)
	}
	info := &varInfo{v: v, pos: pos, fixed: fixed, depth: len(c.loops)}
	c.scope.vars[name] = info
	if name == "_err" {
		c.scope.errors = append(c.scope.errors, info)
	}
	c.scope.locals = append(c.scope.locals, v)
	c.depth[v] = len(c.loops)
	if len(c.blockScopes) > 0 {
		c.varScopes[v] = c.blockScopes[len(c.blockScopes)-1]
	}
	return v
}

func (c *checker) push() { c.scope = &scope{parent: c.scope, vars: map[string]*varInfo{}} }
func (c *checker) warnUnusedErrors() {
	for _, vi := range c.scope.errors {
		if !vi.used {
			c.warnf(vi.pos, "%s is unused; use _ to discard the value", vi.v.Name)
		}
	}
}
func (c *checker) pop() {
	c.warnUnusedErrors()
	c.checkCleanup(c.scope.parent)
	for _, v := range c.scope.locals {
		delete(c.st.optionTexts, v)
		delete(c.st.writtenPresence, v)
		delete(c.st.initialization, v)
		c.st.releaseLocal(v)
	}
	for _, v := range c.scope.vars {
		if v.rename != "" {
			c.warnf(v.pos, "%s just renames %s; use %s directly", v.v.Name, v.rename, v.rename)
		}
		c.st.releaseLocal(v.v)
	}
	c.scope = c.scope.parent
}

func (c *checker) checkCleanup(until *scope) {
	if c.st.dead {
		return
	}
	for s := c.scope; s != nil && s != until; s = s.parent {
		for _, info := range s.vars {
			if c.arrow != nil && c.arrow.outer[info.v] {
				continue
			}
			c.recordLocalCleanup(info.v, info.pos, true)
			for _, move := range c.st.holes[info.v] {
				c.checkCleanupMove(move)
			}
		}
	}
}

func valueOrError(f *ir.Func) bool {
	if !pairType(f.Ret) {
		return false
	}
	count, valid := 0, true
	ir.Walk(f.Body, func(node any) bool {
		switch v := node.(type) {
		case *ir.Arrow, *ir.Task, *ir.Generator:
			return false
		case *ir.Return:
			if v.Label == "" {
				count++
				valid = valid && verifiedPair(v.Value)
			}
		}
		return true
	})
	return valid && count > 0
}

func pairType(t ir.Type) bool {
	tuple, ok := t.(*ir.Tuple)
	if !ok || len(tuple.Elems) != 2 || tuple.Elems[0].Kind() != ir.KOptional {
		return false
	}
	err, ok := tuple.Elems[1].(*ir.Optional)
	return ok && ir.IsError(err.Elem)
}

func verifiedPair(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.ResultOpen:
		return pairType(x.Type())
	case *ir.BlockExpr:
		return x.ValueOrError
	case *ir.Switch:
		return x.ValueOrError
	case *ir.EnumLookup:
		return true
	case *ir.Call:
		return x.Func.ValueOrError
	case *ir.TupleValue:
		if x.ValueOrError {
			return true
		}
		if len(x.Elems) != 2 {
			return false
		}
		_, n0 := x.Elems[0].(*ir.Nil)
		_, n1 := x.Elems[1].(*ir.Nil)
		_, v0 := x.Elems[0].(*ir.Some)
		_, v1 := x.Elems[1].(*ir.Some)
		return n0 && v1 || v0 && n1
	}
	return false
}
