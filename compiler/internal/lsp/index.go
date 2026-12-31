package lsp

import (
	"fmt"
	"reflect"
	"slices"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/check"
	"github.com/my-rv/zeruleang/compiler/internal/driver"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
	"github.com/my-rv/zeruleang/compiler/stdlib"
)

// Symbols are tied to declarations, not just names: shadowing and two types with
// identically named members must never redirect a navigation request.
type symbol struct {
	name, signature, docs string
	loc                   location
	typ, ret, alias       *symbol
	owner                 *symbol
	fields                map[string]*symbol
	elem, item            *symbol
	arrayLen              string
	group                 bool
	waitOptions           bool
	associated            bool
	elems                 []*symbol
}
type binding struct {
	end int
	sym *symbol
}
type environment struct {
	parent *environment
	names  map[string]*symbol
}

func scope(parent *environment) *environment {
	return &environment{parent: parent, names: map[string]*symbol{}}
}
func (e *environment) get(name string) *symbol {
	for ; e != nil; e = e.parent {
		if s := e.names[name]; s != nil {
			return s
		}
	}
	return nil
}

type fileIndex struct {
	ast           *syntax.File
	src           string
	tokens        []syntax.Token
	global        *environment
	uses          map[int]binding
	methods       map[*symbol]map[string]*symbol
	funcs         map[*syntax.FuncDecl]*symbol
	types         *check.FileTypes
	embedded      bool
	nativeAliases map[string]string
	receivers     map[int]*symbol
}
type index struct {
	files      map[string]*fileIndex
	byAST      map[*syntax.File]*fileIndex
	arrays     map[*symbol]*symbol
	primitives map[string]*symbol
	native     map[*symbol]map[string]*symbol
	exports    map[string]*symbol
	checked    map[*check.EditorType]*symbol
}

func buildIndex(a driver.Analysis) *index {
	x := &index{arrays: map[*symbol]*symbol{}, files: map[string]*fileIndex{}, byAST: map[*syntax.File]*fileIndex{}, primitives: map[string]*symbol{}, native: map[*symbol]map[string]*symbol{}, checked: map[*check.EditorType]*symbol{}}
	for _, name := range strings.Fields("bool text utf8 utf16 utf32 byte rune i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64 Error Async Thread Array Iterator Iterable") {
		x.primitives[name] = &symbol{name: name, signature: name, fields: map[string]*symbol{}}
	}
	x.primitives["byte"] = x.primitives["u8"]
	x.primitives["text"] = x.primitives["utf8"]
	err := x.primitives["Error"]
	x.primitives["error"] = &symbol{name: "error", signature: "error(message: text): Error", ret: err}
	putMethod(x.native, err, "errmsg", &symbol{name: "errmsg", signature: "errmsg(): text", ret: x.primitives["text"]})
	x.integerBuiltins()
	x.rawTextBuiltins()
	x.moduleBuiltins()
	files := a.Files
	if a.Prelude != nil {
		files = append(slices.Clone(files), a.Prelude)
	}
	preludeScope := scope(nil)
	for _, f := range files {
		fi := &fileIndex{ast: f, src: a.Sources[f.Path], tokens: a.Tokens[f.Path], global: scope(preludeScope), uses: map[int]binding{}, methods: map[*symbol]map[string]*symbol{}, funcs: map[*syntax.FuncDecl]*symbol{}, types: a.Types[f.Path], embedded: f == a.Prelude}
		x.files[f.Path] = fi
		x.byAST[f] = fi
		for _, imp := range f.Imports {
			if imp.Extend || !stdlib.NativeModule(imp.Path) {
				continue
			}
			for _, n := range imp.Names {
				if n.Alias != n.Name && n.Alias != "_" && stdlib.ModuleOf(n.Name) == imp.Path {
					if fi.nativeAliases == nil {
						fi.nativeAliases = map[string]string{}
					}
					fi.nativeAliases[n.Alias] = n.Name
				}
			}
		}
		for _, d := range f.Structs {
			s := fi.declare(d.Pos, d.Name, "struct "+d.Name)
			fi.global.names[d.Name] = s
			x.fields(fi, s, d.Fields)
			if fi.embedded {
				if stdlib.ModuleOf(d.Name) != "" {
					x.handleSymbol(fi, d, s)
				} else {
					preludeScope.names[d.Name] = s
					x.primitives[d.Name] = s
				}
			}
		}
		for _, d := range f.Enums {
			s := fi.declare(d.Pos, d.Name, "enum "+d.Name)
			fi.global.names[d.Name] = s
			x.fields(fi, s, d.Fields)
			for _, c := range d.Cases {
				v := fi.declare(c.Pos, c.Name, d.Name+"."+c.Name)
				v.typ = s
				s.fields[c.Name] = v
			}
		}
		for _, d := range f.Interfaces {
			s := fi.declare(d.Pos, d.Name, "interface "+d.Name)
			fi.global.names[d.Name] = s
			for _, m := range d.Methods {
				v := fi.declare(m.Pos, m.Name, fi.functionSignature(m))
				s.fields[m.Name] = v
				fi.funcs[m] = v
			}
		}
		for _, d := range f.Types {
			fi.global.names[d.Name] = fi.declare(d.Pos, d.Name, "type "+d.Name+" = "+fi.typeText(d.Type))
		}
		for _, d := range f.Constants {
			fi.global.names[d.Name] = fi.declare(d.Pos, d.Name, d.Name+"!")
		}
		for _, d := range f.Funcs {
			p := d.Pos
			if d.Receiver != "" {
				p = fi.methodPos(d)
			}
			s := fi.declare(p, d.Name, fi.functionSignature(d))
			s.associated = d.Associated
			fi.funcs[d] = s
			if d.Receiver == "" {
				fi.global.names[d.Name] = s
			}
		}
	}
	// Resolve imports after all headers exist, including cycles and aliases.
	for pass := 0; pass <= len(a.Files); pass++ {
		for _, f := range files {
			fi := x.byAST[f]
			for _, imp := range f.Imports {
				other := x.byAST[imp.Target]
				if imp.Extend {
					continue
				}
				for _, n := range imp.Names {
					var s *symbol
					standard := imp.Path != "" && stdlib.ModuleOf(n.Name) == imp.Path
					if standard {
						s = x.exports[n.Name]
					} else if other != nil {
						s = other.global.get(n.Name)
					}
					if s != nil {
						// Sin declaración en zerulean o sin cabeceras de la VM,
						// navega al nombre importado en este archivo.
						if standard && s.loc.URI == "" || strings.HasPrefix(imp.Path, "c:") {
							local := *s
							local.alias = s
							local.loc = location{URI: pathURI(f.Path), Range: sourceSpan(fi.src, n.Pos, n.Name)}
							if !standard {
								local.docs = imp.Path
							}
							s = &local
						}
						if n.Alias != "_" && (!standard || fi.global.names[n.Alias] == nil) {
							fi.global.names[n.Alias] = s
						}
						fi.recordName(n.Pos, n.Name, s)
						if n.Alias != n.Name {
							fi.recordName(n.Pos, n.Alias, s)
						}
					}
				}
			}
		}
	}
	for _, f := range files {
		fi := x.byAST[f]
		for _, d := range f.Types {
			fi.global.get(d.Name).alias = x.typeSymbol(fi, d.Type, fi.global)
		}
	}
	for _, f := range files {
		fi := x.byAST[f]
		for _, d := range f.Structs {
			x.fieldTypes(fi, fi.global.get(d.Name), d.Fields)
		}
		for _, d := range f.Enums {
			x.fieldTypes(fi, fi.global.get(d.Name), d.Fields)
		}
		for _, d := range f.Interfaces {
			for _, m := range d.Methods {
				fi.funcs[m].ret = x.returnType(fi, m)
			}
		}
		for _, d := range f.Funcs {
			s := fi.funcs[d]
			s.ret = x.returnType(fi, d)
			if d.Receiver != "" {
				if f.Path == mathSourcePath && d.Receiver == "Math" {
					if free := fi.global.get(d.Name); free != nil {
						s.docs = free.docs
					}
				}
				owner := x.namedType(fi, d.Receiver, fi.global)
				if owner != nil {
					if d.Name == "[[]]" && d.ReceiverMark == "&" && fi.methods[owner][d.Name] != nil {
						continue
					}
					putMethod(fi.methods, owner, d.Name, s)
					nativeOwner := x.exports[owner.name] == owner && f.Path == stdlib.ModuleOf(owner.name)+".zr"
					if fi.embedded || owner.loc.URI == pathURI(f.Path) || nativeOwner {
						putMethod(x.native, owner, d.Name, s)
					}
				}
			}
		}
	}
	for _, f := range files {
		fi := x.byAST[f]
		for _, imp := range f.Imports {
			if !imp.Extend {
				continue
			}
			other := x.byAST[imp.Target]
			if other == nil {
				continue
			}
			for _, n := range imp.Names {
				for d, s := range other.funcs {
					if d.Name == n.Name && d.Receiver != "" {
						owner := x.namedType(other, d.Receiver, other.global)
						putMethod(fi.methods, owner, n.Alias, s)
						fi.recordName(n.Pos, n.Name, s)
						if n.Alias != n.Name {
							fi.recordName(n.Pos, n.Alias, s)
						}
					}
				}
			}
		}
	}
	for _, f := range files {
		x.noteShadows(x.byAST[f])
	}
	for _, f := range files {
		fi := x.byAST[f]
		for _, d := range f.Types {
			x.walkType(fi, d.Type, fi.global)
		}
		for _, d := range f.Structs {
			for _, t := range d.Interfaces {
				x.walkType(fi, t, fi.global)
			}
			for _, p := range d.TypeParams {
				x.walkGeneric(fi, p, fi.global)
			}
			for _, field := range d.Fields {
				x.walkType(fi, field.Type, fi.global)
			}
		}
		for _, d := range f.Enums {
			for _, field := range d.Fields {
				x.walkType(fi, field.Type, fi.global)
			}
			for _, c := range d.Cases {
				x.expr(fi, c.Value, fi.global)
			}
		}
		for _, d := range f.Interfaces {
			for _, m := range d.Methods {
				x.function(fi, m)
			}
		}
		for _, d := range f.Constants {
			v := x.expr(fi, d.Value, fi.global)
			s := fi.global.get(d.Name)
			s.typ = x.declType(fi, d.Pos, d.Name)
			if s.typ == nil {
				s.typ = valueType(v)
			}
			s.signature = d.Name + "!: " + symbolType(s.typ)
		}
		for _, d := range f.Funcs {
			x.function(fi, d)
		}
	}
	for _, fi := range x.files {
		fi.types = nil
	}
	x.checked = nil
	return x
}
func putMethod(m map[*symbol]map[string]*symbol, owner *symbol, name string, s *symbol) {
	if owner == nil {
		return
	}
	if m[owner] == nil {
		m[owner] = map[string]*symbol{}
	}
	m[owner][name] = s
}
func (fi *fileIndex) namePos(p syntax.Pos, name string) syntax.Pos {
	start := offset(fi.src, p)
	// En una interpolación el selector no tiene un token exterior propio.
	if strings.HasPrefix(fi.src[start:], "."+name) {
		p.Col++
		return p
	}
	for _, t := range fi.tokens {
		off := offset(fi.src, t.Pos)
		if off < start {
			continue
		}
		if t.Text == name {
			return t.Pos
		}
		if t.Kind == syntax.EOF {
			break
		}
	}
	return p
}
func (fi *fileIndex) methodPos(d *syntax.FuncDecl) syntax.Pos {
	p := d.Pos
	start := offset(fi.src, d.Pos)
	for _, t := range fi.tokens {
		if offset(fi.src, t.Pos) < start {
			continue
		}
		if t.Kind == syntax.LPAREN || t.Kind == syntax.EOF {
			break
		}
		if t.Text == d.Name || d.Protocol && strings.HasPrefix(fi.src[offset(fi.src, t.Pos):], d.Name) {
			p = t.Pos
		}
	}
	return p
}
func (fi *fileIndex) declare(p syntax.Pos, name, signature string) *symbol {
	p = fi.namePos(p, name)
	s := &symbol{name: name, signature: signature, docs: docComment(fi.src, p), fields: map[string]*symbol{}}
	if !fi.embedded {
		s.loc = location{URI: pathURI(fi.ast.Path), Range: sourceSpan(fi.src, p, name)}
	}
	fi.record(p, name, s)
	return s
}
func (fi *fileIndex) record(p syntax.Pos, name string, s *symbol) {
	if s != nil && (s.loc.URI != "" || s.docs != "") {
		off := offset(fi.src, p)
		fi.uses[off] = binding{end: off + len(name), sym: s}
	}
}
func (fi *fileIndex) recordName(p syntax.Pos, name string, s *symbol) {
	fi.record(fi.namePos(p, name), name, s)
}
func (x *index) fields(fi *fileIndex, s *symbol, fields []*syntax.FieldDecl) {
	for _, f := range fields {
		s.fields[f.Name] = fi.declare(f.Pos, f.Name, fi.fieldSignature(f))
		if f.Anonymous != nil {
			v := &symbol{name: s.name + "." + f.Name, fields: map[string]*symbol{}}
			s.fields[f.Name].typ = v
			x.fields(fi, v, f.Anonymous.Fields)
		}
	}
}
func (x *index) fieldTypes(fi *fileIndex, s *symbol, fields []*syntax.FieldDecl) {
	for _, f := range fields {
		v := s.fields[f.Name]
		if f.Anonymous != nil {
			x.fieldTypes(fi, v.typ, f.Anonymous.Fields)
		} else {
			v.typ = x.annotatedType(fi, f.Pos, f.Name, f.Type, fi.global)
		}
	}
}
func canonical(s *symbol) *symbol {
	seen := map[*symbol]bool{}
	for s != nil && s.alias != nil && !seen[s] {
		seen[s] = true
		s = s.alias
	}
	return s
}
func valueType(s *symbol) *symbol {
	if s == nil {
		return nil
	}
	if s.typ != nil {
		return canonical(s.typ)
	}
	return canonical(s)
}
func symbolType(s *symbol) string {
	if s == nil {
		return "?"
	}
	if s.elem != nil {
		return symbolType(s.elem) + "[" + s.arrayLen + "]"
	}
	if len(s.elems) > 0 {
		ts := []string{}
		for _, elem := range s.elems {
			ts = append(ts, symbolType(elem))
		}
		return "(" + strings.Join(ts, ", ") + ")"
	}
	return s.name
}
func (x *index) arrayType(elem *symbol) *symbol {
	if x.arrays[elem] == nil {
		x.arrays[elem] = &symbol{name: "array", elem: elem}
	}
	return x.arrays[elem]
}
func (x *index) namedType(fi *fileIndex, name string, e *environment) *symbol {
	if strings.HasSuffix(name, "[]") {
		return x.arrayType(x.namedType(fi, strings.TrimSuffix(name, "[]"), e))
	}
	if s := e.get(name); s != nil {
		return canonical(s)
	}
	return x.primitives[name]
}
func (x *index) typeSymbol(fi *fileIndex, t *syntax.TypeExpr, e *environment) *symbol {
	if t == nil {
		return nil
	}
	if len(t.Elems) > 0 {
		s := &symbol{}
		for _, t := range t.Elems {
			s.elems = append(s.elems, x.typeSymbol(fi, t, e))
		}
		return s
	}
	if t.Elem != nil {
		elem := x.typeSymbol(fi, t.Elem, e)
		if t.Len != nil {
			return &symbol{name: "array", elem: elem, arrayLen: arrayLengthText(t.Len)}
		}
		return x.arrayType(elem)
	}
	if t.Group {
		s := &symbol{name: fi.typeText(t), fields: map[string]*symbol{}, group: true}
		for _, f := range t.Fields {
			v := fi.declare(f.Pos, f.Name, f.Name+": "+fi.typeText(f.Type))
			v.typ = x.typeSymbol(fi, f.Type, e)
			s.fields[f.Name] = v
		}
		return s
	}
	s := x.namedType(fi, t.Name, e)
	if col := x.collectionType(fi, s, t.Args); col != nil {
		return col
	}
	if s == x.exports["Atomic"] && len(t.Args) == 1 {
		return x.atomicType(fi, t.Args[0], e)
	}
	return s
}
func (x *index) member(fi *fileIndex, owner *symbol, name string) *symbol {
	owner = valueType(owner)
	if owner == nil {
		return nil
	}
	for i, elem := range owner.elems {
		if fmt.Sprint(i) == name {
			return elem
		}
	}
	for shape := owner; shape != nil; shape = shape.owner {
		if s := shape.fields[name]; s != nil {
			return s
		}
	}
	return x.method(fi, owner, name)
}
func (x *index) method(fi *fileIndex, owner *symbol, name string) *symbol {
	for ; owner != nil; owner = owner.owner {
		if s := fi.methods[owner][name]; s != nil {
			return s
		}
		if owner.name == "array" {
			if s := fi.methods[x.arrayType(nil)][name]; s != nil {
				return s
			}
			if owner.elem == x.primitives["u8"] {
				return x.native[x.arrayType(owner.elem)][name]
			}
		}
		if s := x.native[owner][name]; s != nil {
			return s
		}
	}
	return nil
}
func (x *index) function(fi *fileIndex, d *syntax.FuncDecl) {
	e := scope(fi.global)
	if d.Receiver != "" {
		owner := x.namedType(fi, d.Receiver, e)
		fi.recordName(d.Pos, d.Receiver, owner)
		this := &symbol{name: "this", signature: "this: " + d.Receiver, typ: x.declType(fi, d.Pos, "this")}
		if this.typ == nil {
			this.typ = owner
		}
		if owner != nil {
			this.loc = owner.loc
		}
		e.names["this"] = this
		if owner != nil {
			for n, s := range owner.fields {
				e.names[n] = s
			}
		}
	}
	for _, tp := range d.TypeParams {
		x.walkGeneric(fi, tp, e)
	}
	for _, p := range d.Params {
		x.walkType(fi, p.Type, e)
		if p.Name != "" {
			s := fi.declare(p.Pos, p.Name, p.Name+": "+fi.typeText(p.Type))
			s.typ = x.annotatedType(fi, p.Pos, p.Name, p.Type, e)
			e.names[p.Name] = s
		} else if p.Type != nil {
			for _, field := range p.Type.Fields {
				s := fi.declare(field.Pos, field.Name, field.Name+": "+fi.typeText(field.Type))
				s.typ = x.annotatedType(fi, field.Pos, field.Name, field.Type, e)
				e.names[field.Name] = s
			}
		}
		x.expr(fi, p.Default, e)
	}
	x.walkType(fi, d.Ret, e)
	x.block(fi, d.Body, e)
}
func (x *index) walkType(fi *fileIndex, t *syntax.TypeExpr, e *environment) {
	if t == nil {
		return
	}
	if t.Name != "" {
		fi.recordName(t.Pos, t.Name, e.get(t.Name))
	}
	x.walkGeneric(fi, t, e)
}
func (x *index) block(fi *fileIndex, b *syntax.Block, e *environment) {
	if b == nil {
		return
	}
	x.rescue(fi, b.Rescue, x.blockBody(fi, b, e))
}
func (x *index) blockBody(fi *fileIndex, b *syntax.Block, e *environment) *environment {
	e = x.label(fi, b.Pos, b.Label, scope(e))
	for _, s := range b.Stmts {
		x.stmt(fi, s, e)
	}
	return e
}
func (x *index) label(fi *fileIndex, p syntax.Pos, name string, e *environment) *environment {
	if name == "" {
		return e
	}
	e = scope(e)
	off := offset(fi.src, p)
	if off < len(fi.src) && fi.src[off] == '{' {
		for i, t := range fi.tokens {
			if t.Pos != p || i == 0 {
				continue
			}
			if prev := fi.tokens[i-1]; prev.Kind == syntax.ELSE && prev.Label == name {
				off = offset(fi.src, prev.Pos)
				break
			}
			if i >= 2 && fi.tokens[i-2].Kind == syntax.HASH && fi.tokens[i-1].Text == name {
				off = offset(fi.src, fi.tokens[i-2].Pos)
				break
			}
		}
	}
	n := strings.Index(fi.src[off:], "#")
	if n < 0 {
		return e
	}
	off += n + 1
	p = syntaxPos(fi.src, off)
	s := fi.declare(p, name, "#"+name)
	e.names["#"+name] = s
	return e
}
func (x *index) labelUse(fi *fileIndex, p syntax.Pos, name string, e *environment) {
	if name == "" {
		return
	}
	off := offset(fi.src, p)
	n := strings.Index(fi.src[off:], "#")
	if n >= 0 {
		fi.record(syntaxPos(fi.src, off+n+1), name, e.get("#"+name))
	}
}
func syntaxPos(src string, off int) syntax.Pos {
	line := strings.Count(src[:off], "\n") + 1
	start := strings.LastIndex(src[:off], "\n") + 1
	return syntax.Pos{Line: line, Col: off - start + 1}
}
func (x *index) rescue(fi *fileIndex, r *syntax.Rescue, e *environment) {
	if r == nil {
		return
	}
	e = scope(e)
	if r.Name != "" {
		s := fi.declare(r.Pos, r.Name, r.Name+": Error")
		s.typ = x.declType(fi, r.Pos, r.Name)
		if s.typ == nil {
			s.typ = x.primitives["Error"]
		}
		e.names[r.Name] = s
	}
	x.block(fi, r.Body, e)
}
func (x *index) stmt(fi *fileIndex, node syntax.Stmt, e *environment) {
	switch n := node.(type) {
	case *syntax.DeclStmt:
		v := x.expr(fi, n.Value, e)
		x.walkType(fi, n.Type, e)
		s := fi.declare(n.Pos, n.Name, "")
		s.typ = x.annotatedType(fi, n.Pos, n.Name, n.Type, e)
		if s.typ == nil {
			s.typ = valueType(v)
		} else {
			s.typ = withTypeSource(s.typ, valueType(v))
		}
		s.signature = n.Name + ": " + symbolType(s.typ)
		if n.Type != nil {
			s.signature = n.Name + ": " + fi.typeText(n.Type)
		}
		e.names[n.Name] = s
	case *syntax.MultiStmt:
		v := valueType(x.expr(fi, n.Value, e))
		if len(n.Patterns) > 0 {
			x.tuplePatterns(fi, n.Patterns, v, n.Define, e)
			break
		}
		for i, t := range n.Names {
			if n.Define {
				s := fi.declare(t.Pos, t.Text, t.Text+": ?")
				from := v
				if v != nil && i < len(v.elems) {
					from = v.elems[i]
				}
				s.typ = x.declType(fi, t.Pos, t.Text)
				if s.typ == nil {
					s.typ = from
				} else {
					s.typ = withTypeSource(s.typ, from)
				}
				s.signature = t.Text + ": " + symbolType(s.typ)
				e.names[t.Text] = s
			} else {
				fi.record(t.Pos, t.Text, e.get(t.Text))
			}
		}
	case *syntax.Block:
		x.block(fi, n, e)
	case *syntax.ForStmt:
		loop := x.label(fi, n.Pos, n.Label, scope(e))
		x.walkType(fi, n.Type, loop)
		x.expr(fi, n.Cond, loop)
		iter := valueType(x.expr(fi, n.Iter, loop))
		if n.Value != nil {
			if iter != nil && iter.elem != nil {
				iter = iter.elem
			} else if iter != nil && iter.item != nil {
				iter = iter.item
			}
			x.tuplePattern(fi, n.Value, iter, true, loop)
		}
		if key := n.Key; key.Text != "" && key.Text != "_" {
			s := fi.declare(key.Pos, key.Text, key.Text+": usize")
			s.typ = x.primitives["usize"]
			loop.names[key.Text] = s
		}
		x.block(fi, n.Body, loop)
	case *syntax.IfStmt:
		branch := x.label(fi, n.Pos, n.Label, scope(e))
		x.walkType(fi, n.Type, branch)
		x.expr(fi, n.Cond, branch)
		x.block(fi, n.Then, branch)
		x.stmt(fi, n.Else, branch)
		x.rescue(fi, n.Rescue, branch)
	case *syntax.BranchStmt:
		x.labelUse(fi, n.Pos, n.Label, e)
	case *syntax.ReturnStmt:
		x.labelUse(fi, n.Pos, n.Label, e)
		x.expr(fi, n.Value, e)
	case *syntax.DeferStmt:
		x.labelUse(fi, n.Pos, n.Label, e)
		x.block(fi, n.Body, e)
	case *syntax.SwitchExpr:
		x.expr(fi, n, e)
	default:
		x.walkGeneric(fi, node, e)
	}
}
func (x *index) expr(fi *fileIndex, node syntax.Expr, e *environment) *symbol {
	if node == nil || reflect.ValueOf(node).IsNil() {
		return nil
	}
	t := x.exprType(fi, node)
	return withExprType(x.walkExpr(fi, node, e, t), t)
}

func (x *index) walkExpr(fi *fileIndex, node syntax.Expr, e *environment, checked *symbol) *symbol {
	infer := checked == nil
	switch n := node.(type) {
	case *syntax.TypeExpr:
		x.walkType(fi, n, e)
		return x.typeSymbol(fi, n, e)
	case *syntax.Ident:
		s := e.get(n.Name)
		fi.record(n.Pos, n.Name, s)
		if s != nil {
			return s
		}
		s = x.primitives[n.Name]
		if n.Name == "Text" {
			fi.record(n.Pos, n.Name, s)
		}
		return s
	case *syntax.IntLit:
		if !infer {
			return nil
		}
		typ := n.Suffix
		if typ == "" {
			typ = "i32"
		}
		return x.primitives[typ]
	case *syntax.FloatLit:
		if !infer {
			return nil
		}
		typ := n.Suffix
		if typ == "" {
			typ = "f64"
		}
		return x.primitives[typ]
	case *syntax.BoolLit:
		return x.primitives["bool"]
	case *syntax.RuneLit:
		return x.primitives["rune"]
	case *syntax.StringLit:
		for _, p := range n.Parts {
			x.expr(fi, p.Expr, e)
		}
		return x.primitives["text"]
	case *syntax.Selector:
		owner := x.expr(fi, n.X, e)
		if fi.receivers == nil {
			fi.receivers = map[int]*symbol{}
		}
		fi.receivers[offset(fi.src, n.Pos)] = owner
		s := x.member(fi, owner, n.Name)
		if shape := valueType(owner); s != nil && shape != nil && shape.owner != nil && (shape.owner == x.exports["HashMap"] || shape.owner == x.exports["HashSet"]) {
			// Los métodos nativos llevan al import local, igual que el tipo.
			for _, local := range fi.global.names {
				if canonical(local) == shape.owner {
					bound := *s
					bound.loc = local.loc
					s = &bound
					break
				}
			}
		}
		if shape := valueType(owner); shape != nil && len(shape.elems) > 0 && s != nil {
			loc := owner.loc
			s = &symbol{name: n.Name, typ: s, signature: n.Name + ": " + symbolType(s), loc: loc}
			fi.record(n.Pos, n.Name, s)
			return s
		}
		fi.recordName(n.Pos, n.Name, s)
		return s
	case *syntax.Call:
		// Las palabras ref, iref y vref no tienen un selector escrito.
		var f *symbol
		if !n.HandleWord {
			f = x.expr(fi, n.Fun, e)
		}
		if sel, ok := n.Fun.(*syntax.Selector); ok && !n.HandleWord {
			owner := valueType(x.expr(fi, sel.X, e))
			if method := x.method(fi, owner, sel.Name); method != nil {
				f = method
				fi.recordName(sel.Pos, sel.Name, f)
			}
		}
		waitOptionUses(fi, n, f)
		var firstArg *symbol
		for i, arg := range n.Args {
			v := x.expr(fi, arg, e)
			if infer && i == 0 {
				firstArg = valueType(v)
			}
		}
		if f == x.primitives["Text"].fields["repair"] && len(n.Args) == 1 {
			return x.textRepairResult(firstArg, checked)
		}
		if !infer {
			if f != nil && f.ret != nil && (checked.group || len(checked.elems) > 0) {
				return f.ret
			}
			return nil
		}
		if receipt := x.taskReceipt(n, f, firstArg); receipt != nil {
			return receipt
		}
		if f != nil {
			if f.alias != nil && f.alias.ret != nil {
				return f.alias.ret
			}
			if f.ret != nil {
				return f.ret
			}
			if f.typ != nil {
				return f.typ
			}
		}
		return nil
	case *syntax.StructLit:
		s := e.get(n.Name)
		fi.recordName(n.Pos, n.Name, s)
		for _, t := range n.TypeArgs {
			x.walkType(fi, t, e)
		}
		for _, f := range n.Fields {
			fi.recordName(f.Pos, f.Name, x.member(fi, s, f.Name))
			x.expr(fi, f.Value, e)
		}
		return s
	case *syntax.Paren:
		return x.expr(fi, n.X, e)
	case *syntax.Unary:
		return x.expr(fi, n.X, e)
	case *syntax.CloneExpr:
		typ := x.expr(fi, n.X, e)
		fi.record(n.Pos, "clone", x.member(fi, typ, "[clone]"))
		return typ
	case *syntax.TypeApply:
		v := x.expr(fi, n.X, e)
		for _, t := range n.Args {
			x.walkType(fi, t, e)
		}
		if v == x.native[x.exports["Extern"]]["new"] && len(n.Args) == 1 {
			return &symbol{ret: x.typeSymbol(fi, n.Args[0], e)}
		}
		if col := x.collectionType(fi, canonical(v), n.Args); col != nil {
			return col
		}
		if canonical(v) == x.exports["Atomic"] && len(n.Args) == 1 {
			return x.atomicType(fi, n.Args[0], e)
		}
		return v
	case *syntax.Binary:
		a := x.expr(fi, n.X, e)
		b := x.expr(fi, n.Y, e)
		if !infer {
			return nil
		}
		switch n.Op {
		case syntax.EQL, syntax.IDENTICAL, syntax.NEQ, syntax.LSS, syntax.LEQ, syntax.GTR, syntax.GEQ, syntax.LAND, syntax.LOR:
			return x.primitives["bool"]
		case syntax.SUB:
			if x.isMoment(valueType(a)) && x.isMoment(valueType(b)) {
				return x.exports["Time"]
			}
		}
		return a
	case *syntax.Ternary:
		x.expr(fi, n.Cond, e)
		a := x.expr(fi, n.A, e)
		x.expr(fi, n.B, e)
		return a
	case *syntax.Index:
		a := valueType(x.expr(fi, n.X, e))
		x.expr(fi, n.At, e)
		for _, v := range n.More {
			x.expr(fi, v, e)
		}
		if !infer {
			return nil
		}
		if a != nil && a.elem != nil {
			at := n.At
			for {
				p, ok := at.(*syntax.Paren)
				if !ok {
					break
				}
				at = p.X
			}
			if _, ok := at.(*syntax.RangeExpr); ok {
				return x.arrayType(a.elem)
			}
			return a.elem
		}
		if method := x.member(fi, a, "[[]]"); method != nil {
			return method.ret
		}
		return a
	case *syntax.Spread:
		return x.expr(fi, n.X, e)
	case *syntax.ArrayType:
		elem := x.expr(fi, n.Elem, e)
		if infer {
			return x.arrayType(valueType(elem))
		}
	case *syntax.TupleExpr:
		if !infer {
			for _, elem := range n.Elems {
				x.expr(fi, elem, e)
			}
			return nil
		}
		tuple := &symbol{}
		for _, elem := range n.Elems {
			tuple.elems = append(tuple.elems, valueType(x.expr(fi, elem, e)))
		}
		return tuple
	case *syntax.ArrayLit:
		var elem *symbol
		for _, v := range n.Elems {
			s := x.expr(fi, v, e)
			if infer && elem == nil {
				elem = valueType(s)
			}
		}
		if infer {
			return x.arrayType(elem)
		}
	case *syntax.AsExpr:
		x.expr(fi, n.X, e)
		x.walkType(fi, n.Target, e)
		if !infer {
			return nil
		}
		target := x.typeSymbol(fi, n.Target, e)
		switch target {
		case x.primitives["text"], x.primitives["utf16"], x.primitives["utf32"]:
			return &symbol{elems: []*symbol{
				{name: fi.typeText(n.Target) + "?", alias: target},
				x.textErrorOptional(),
			}}
		}
		return target
	case *syntax.BlockExpr:
		x.block(fi, n.Body, e)
	case *syntax.IfExpr:
		x.stmt(fi, n.If, e)
	case *syntax.ForExpr:
		x.stmt(fi, n.For, e)
	case *syntax.Arrow:
		inner := scope(e)
		for _, p := range n.Params {
			x.walkType(fi, p.Type, inner)
			s := fi.declare(p.Pos, p.Name, p.Name+": "+fi.typeText(p.Type))
			s.typ = x.annotatedType(fi, p.Pos, p.Name, p.Type, inner)
			inner.names[p.Name] = s
		}
		x.walkType(fi, n.Ret, inner)
		x.block(fi, n.Body, inner)
		x.expr(fi, n.Value, inner)
	case *syntax.SwitchExpr:
		inner := x.label(fi, n.Pos, n.Label, scope(e))
		x.expr(fi, n.Subject, inner)
		x.walkType(fi, n.Type, inner)
		for _, b := range n.Branches {
			branch := scope(inner)
			for _, k := range b.Keys {
				if t, ok := k.(*syntax.TypeExpr); ok {
					x.walkType(fi, t, branch)
				} else {
					x.expr(fi, k, branch)
				}
			}
			x.expr(fi, b.Value, branch)
			x.block(fi, b.Body, branch)
		}
		x.rescue(fi, n.Rescue, inner)
	case *syntax.CheckedExpr:
		inner := x.label(fi, n.Pos, n.Label, scope(e))
		x.walkType(fi, n.Type, inner)
		x.expr(fi, n.Call, inner)
		x.block(fi, n.Body, inner)
	case *syntax.UnsafeExpr:
		x.expr(fi, n.Config, e)
		x.block(fi, n.Body, e)
	case *syntax.LockExpr:
		x.lock(fi, n, e)
	case *syntax.TaskExpr:
		inner := x.label(fi, n.Pos, n.Label, scope(e))
		x.walkType(fi, n.Type, inner)
		x.expr(fi, n.Options, inner)
		x.expr(fi, n.Value, inner)
		x.expr(fi, n.Call, inner)
		x.stmt(fi, n.Target, inner)
		x.block(fi, n.Body, inner)
		x.rescue(fi, n.Rescue, inner)
		return x.primitives["Async"]
	default:
		x.walkGeneric(fi, node, e)
	}
	return nil
}

func (x *index) isMoment(s *symbol) bool {
	return s == x.exports["Instant"] || s == x.exports["DateTime"]
}

// Walk child AST values for containers without bindings. Scope-producing nodes
// are handled explicitly above; reflection avoids silently missing new containers.
func (x *index) walkGeneric(fi *fileIndex, node any, e *environment) {
	v := reflect.ValueOf(node)
	if !v.IsValid() {
		return
	}
	if v.Kind() == reflect.Pointer {
		if v.IsNil() {
			return
		}
		v = v.Elem()
	}
	if v.Kind() != reflect.Struct {
		return
	}
	for i := 0; i < v.NumField(); i++ {
		x.walkValue(fi, v.Field(i), e)
	}
}
func (x *index) walkValue(fi *fileIndex, v reflect.Value, e *environment) {
	if !v.IsValid() || !v.CanInterface() {
		return
	}
	if (v.Kind() == reflect.Pointer || v.Kind() == reflect.Interface || v.Kind() == reflect.Slice) && v.IsNil() {
		return
	}
	if n, ok := v.Interface().(syntax.Expr); ok {
		x.expr(fi, n, e)
		return
	}
	if n, ok := v.Interface().(syntax.Stmt); ok {
		x.stmt(fi, n, e)
		return
	}
	switch n := v.Interface().(type) {
	case *syntax.TypeExpr:
		x.walkType(fi, n, e)
		return
	case *syntax.Rescue:
		x.rescue(fi, n, e)
		return
	case *syntax.File:
		return
	}
	switch v.Kind() {
	case reflect.Interface, reflect.Pointer:
		x.walkValue(fi, v.Elem(), e)
	case reflect.Slice:
		for i := 0; i < v.Len(); i++ {
			x.walkValue(fi, v.Index(i), e)
		}
	case reflect.Struct:
		for i := 0; i < v.NumField(); i++ {
			x.walkValue(fi, v.Field(i), e)
		}
	}
}
func docComment(src string, p syntax.Pos) string {
	lines := strings.Split(src, "\n")
	i := p.Line - 2
	var docs []string
	for i >= 0 {
		line := strings.TrimSpace(lines[i])
		if !strings.HasPrefix(line, "//") {
			break
		}
		docs = append(docs, strings.TrimSpace(strings.TrimPrefix(line, "//")))
		i--
	}
	for a, b := 0, len(docs)-1; a < b; a, b = a+1, b-1 {
		docs[a], docs[b] = docs[b], docs[a]
	}
	return strings.Join(docs, "\n")
}
func (fi *fileIndex) functionSignature(d *syntax.FuncDecl) string {
	sig := d.Name
	if d.Receiver != "" {
		sep := "."
		if d.Associated {
			sep = ":"
		}
		receiver := fi.languageName(d.Receiver)
		if d.Name == "[clone]" && len(d.ReceiverArgs) > 0 {
			var args []string
			for _, arg := range d.ReceiverArgs {
				args = append(args, fi.typeText(arg.Type))
			}
			receiver += "<" + strings.Join(args, ", ") + ">"
		}
		sig = d.ReceiverMark + receiver + sep + sig
	}
	if len(d.ReceiverParams) > 0 {
		var ts []string
		for _, t := range d.ReceiverParams {
			ts = append(ts, t.Name)
		}
		sig = "<" + strings.Join(ts, ", ") + ">" + sig
	}
	if len(d.TypeParams) > 0 {
		var ts []string
		for _, t := range d.TypeParams {
			ts = append(ts, t.Name)
		}
		sig += "<" + strings.Join(ts, ", ") + ">"
	}
	var ps []string
	for _, p := range d.Params {
		v := fi.typeText(p.Type)
		if p.Name != "" {
			name := p.Name
			if p.Variadic {
				name = "..." + name
			}
			if p.Optional {
				name += "?"
			}
			v = name + ": " + v
		}
		ps = append(ps, v)
	}
	sig += "(" + strings.Join(ps, ", ") + ")"
	if d.Ret != nil {
		sig += ": " + fi.typeText(d.Ret)
	}
	if d.UnsafeLevel == syntax.UnsafeUnstructured {
		return `unsafe({ level: "unstructured" }) ` + sig
	}
	if d.Unsafe {
		return "unsafe " + sig
	}
	return sig
}
func (fi *fileIndex) fieldSignature(f *syntax.FieldDecl) string {
	name := f.Name
	if f.Fixed {
		name += "!"
	}
	if f.Optional {
		name += "?"
	}
	t := fi.typeText(f.Type)
	if f.Anonymous != nil {
		var fields []string
		for _, child := range f.Anonymous.Fields {
			fields = append(fields, fi.fieldSignature(child))
		}
		t = "{ " + strings.Join(fields, ", ") + " }"
	}
	return name + ": " + t
}
func arrayLengthText(length syntax.Expr) string {
	switch n := length.(type) {
	case *syntax.IntLit:
		return n.Text + n.Suffix
	case *syntax.Ident:
		return n.Name
	}
	return ""
}

func (fi *fileIndex) typeText(t *syntax.TypeExpr) string {
	if t == nil {
		return "?"
	}
	s := fi.languageName(t.Name)
	switch {
	case t.Pointer != nil:
		s = "@" + fi.typeText(t.Pointer)
	case t.Elem != nil:
		s = fi.typeText(t.Elem) + "[" + arrayLengthText(t.Len) + "]"
	case t.Group:
		var fs []string
		for _, f := range t.Fields {
			fs = append(fs, f.Name+": "+fi.typeText(f.Type))
		}
		s = "{ " + strings.Join(fs, ", ") + " }"
	case len(t.Union) > 0:
		var ts []string
		for _, v := range t.Union {
			ts = append(ts, fi.typeText(v))
		}
		s = strings.Join(ts, " | ")
	case len(t.Elems) > 0:
		var ts []string
		for _, v := range t.Elems {
			ts = append(ts, fi.typeText(v))
		}
		s = "(" + strings.Join(ts, ", ") + ")"
	case t.Function:
		var ps []string
		for _, p := range t.Params {
			v := fi.typeText(p.Type)
			if p.Name != "" {
				name := p.Name
				if p.Variadic {
					name = "..." + name
				}
				v = name + ": " + v
			}
			ps = append(ps, v)
		}
		s = "(" + strings.Join(ps, ", ") + ") => " + fi.typeText(t.Ret)
	}
	if len(t.Args) > 0 {
		var args []string
		for _, a := range t.Args {
			args = append(args, fi.typeText(a))
		}
		s += "<" + strings.Join(args, ", ") + ">"
	}
	if t.Optional {
		s += "?"
	}
	return t.Mark + s
}
func (x *index) lookup(path string, p position) (*symbol, span, string) {
	fi := x.files[path]
	if fi == nil {
		return nil, span{}, ""
	}
	off := byteOffset(fi.src, p)
	for start, b := range fi.uses {
		if off >= start && off < b.end {
			return b.sym, span{Start: protocolPos(fi.src, start), End: protocolPos(fi.src, b.end)}, fi.src[start:min(b.end, len(fi.src))]
		}
	}
	for _, t := range fi.tokens {
		start := offset(fi.src, t.Pos)
		end := start + len(t.Text)
		if t.Kind == syntax.STRING || t.Kind == syntax.RUNE || t.Kind == syntax.INT || t.Kind == syntax.FLOAT || t.Text == "" {
			continue
		}
		if off >= start && off < end {
			return nil, span{Start: protocolPos(fi.src, start), End: protocolPos(fi.src, end)}, t.Text
		}
	}
	return nil, span{}, ""
}

func (x *index) tuplePatterns(fi *fileIndex, ps []*syntax.TuplePattern, value *symbol, define bool, e *environment) {
	for i, p := range ps {
		var t *symbol
		if value != nil && i < len(value.elems) {
			t = value.elems[i]
		}
		x.tuplePattern(fi, p, t, define, e)
	}
}

func (x *index) tuplePattern(fi *fileIndex, p *syntax.TuplePattern, t *symbol, define bool, e *environment) {
	if len(p.Elems) > 0 {
		x.tuplePatterns(fi, p.Elems, t, define, e)
		return
	}
	name := p.Name
	if name.Text == "_" {
		return
	}
	if !define {
		fi.record(name.Pos, name.Text, e.get(name.Text))
		return
	}
	if checked := x.declType(fi, name.Pos, name.Text); checked != nil {
		t = withTypeSource(checked, t)
	}
	s := fi.declare(name.Pos, name.Text, name.Text+": "+symbolType(t))
	s.typ = t
	e.names[name.Text] = s
}

// noteShadows avisa en un método propio qué extensión de Iterable<T> tapa.
func (x *index) noteShadows(fi *fileIndex) {
	extensions := map[string]string{}
	for _, name := range []string{"get", "contains", "indexOf", "map", "filter", "toSorted"} {
		extensions[name] = "zerulean"
	}
	loose := func(d *syntax.FuncDecl) bool { return d.Receiver == "Iterable" && !d.Associated }
	for _, d := range fi.ast.Funcs {
		if loose(d) {
			extensions[d.Name] = "this file"
		}
	}
	for _, imp := range fi.ast.Imports {
		if !imp.Extend || imp.Target == nil {
			continue
		}
		for _, n := range imp.Names {
			for _, d := range imp.Target.Funcs {
				if d.Name == n.Name && n.Owner == "" && loose(d) {
					extensions[n.Alias] = imp.Path
				}
			}
		}
	}
	for _, d := range fi.ast.Funcs {
		from, s := extensions[d.Name], fi.funcs[d]
		if from == "" || s == nil || d.Receiver == "" || d.Receiver == "Iterable" || d.Associated {
			continue
		}
		methods := fi.methods[x.namedType(fi, d.Receiver, fi.global)]
		if methods["[iterator]"] == nil && methods["next"] == nil {
			continue
		}
		if s.docs != "" {
			s.docs += "\n\n"
		}
		s.docs += "Shadows `Iterable<T>." + d.Name + "`, from " + from + "."
	}
}
