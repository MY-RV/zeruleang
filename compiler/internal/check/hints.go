package check

import (
	"fmt"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Sugerencias de tipo para inferencia sin evaluar expresiones.

type hintKey struct {
	e     syntax.Expr
	scope *scope
}

// typeHint solo consulta tipos conocidos; no evalúa ni consume expresiones.
// Mientras dura una consulta recuerda lo que ya respondió: una cadena como
// a.f().g().h() pregunta varias veces por su receptor, y sin esa memoria el
// trabajo se multiplicaría en cada eslabón.
func (c *checker) typeHint(e syntax.Expr) ir.Type {
	key := hintKey{e, c.scope}
	if c.hints == nil {
		c.hints = map[hintKey]ir.Type{}
		defer func() { c.hints = nil }()
	} else if t, ok := c.hints[key]; ok {
		return t
	}
	t := c.computeHint(e)
	c.hints[key] = t
	return t
}

func (c *checker) computeHint(e syntax.Expr) ir.Type {
	if key, ok := c.syntaxFieldPlace(e); ok {
		if v := c.narrowed(key); v != nil {
			return v.Type
		}
	}
	if checked, ok := e.(*syntax.Checked); ok {
		return checked.X.(ir.Expr).Type()
	}
	if t := c.enumHint(e); t != nil {
		return t
	}
	switch e := unparen(e).(type) {
	case *syntax.TaskExpr:
		if e.Value != nil {
			return ir.AsyncOf(c.typeHint(e.Value))
		}
		if e.Call != nil {
			return ir.AsyncOf(c.typeHint(e.Call))
		}
		switch target := e.Target.(type) {
		case *syntax.SwitchExpr:
			return ir.AsyncOf(c.switchHint(target))
		case *syntax.IfStmt:
			return ir.AsyncOf(c.ifHint(target))
		case *syntax.ForStmt:
			return ir.AsyncOf(ir.Void)
		}
		return ir.AsyncOf(c.switchHint(&syntax.SwitchExpr{Label: e.Label, Branches: []*syntax.SwitchBranch{{Body: e.Body}}}))
	case *syntax.AsExpr:
		return ir.ResultOf(c.resolveType(e.Target))
	case *syntax.CheckedExpr:
		if e.Type != nil {
			return ir.ResultOf(c.resolveType(e.Type))
		}
		if e.Call != nil {
			return ir.ResultOf(c.typeHint(e.Call))
		}
		t := c.switchHint(&syntax.SwitchExpr{Label: e.Label, Branches: []*syntax.SwitchBranch{{Body: e.Body}}})
		return ir.ResultOf(t)
	case *syntax.UnsafeExpr:
		return c.switchHint(&syntax.SwitchExpr{Branches: []*syntax.SwitchBranch{{Body: e.Body}}})
	case *syntax.LockExpr:
		if e.Type != nil {
			return ir.ResultOf(c.resolveType(e.Type))
		}
		t := c.switchHint(&syntax.SwitchExpr{Label: e.Label, Branches: []*syntax.SwitchBranch{{Body: e.Body}}})
		if t != ir.Invalid && syntaxFalls(e.Body) {
			t = optionalValue(t)
		}
		return ir.ResultOf(t)
	case *syntax.IntLit:
		if e.Suffix != "" {
			t, _ := ir.Lookup(e.Suffix)
			return t
		}
		return ir.I32
	case *syntax.FloatLit:
		if e.Suffix != "" {
			t, _ := ir.Lookup(e.Suffix)
			return t
		}
		return ir.F64
	case *syntax.RaiseExpr:
		return ir.Never
	case *syntax.IfExpr:
		if e.If.Type != nil {
			return c.resolveType(e.If.Type)
		}
		t := c.ifHint(e.If)
		if t != ir.Invalid && syntaxFalls(e.If) {
			t = optionalValue(t)
		}
		return t
	case *syntax.ForExpr:
		if e.For.Type != nil {
			return c.resolveType(e.For.Type)
		}
		t := c.switchHint(&syntax.SwitchExpr{Label: e.For.Label, Branches: []*syntax.SwitchBranch{{Body: &syntax.Block{Stmts: []syntax.Stmt{e.For}}}}})
		if t != ir.Invalid && syntaxFalls(e.For) {
			t = optionalValue(t)
		}
		return t
	case *syntax.BlockExpr:
		t := c.switchHint(&syntax.SwitchExpr{Label: e.Body.Label, Branches: []*syntax.SwitchBranch{{Body: e.Body}}})
		if t != ir.Invalid && syntaxFalls(e.Body) {
			t = optionalValue(t)
		}
		return t
	case *syntax.RuneLit:
		return ir.Rune
	case *syntax.StringLit:
		return ir.String
	case *syntax.BoolLit:
		return ir.Bool
	case *syntax.Arrow:
		if e.Ret != nil {
			var ps []*ir.Var
			for _, p := range e.Params {
				if p.Type == nil {
					return ir.Invalid
				}
				t := c.paramType(p.Type)
				ps = append(ps, &ir.Var{Type: t, Mode: parameterMode(t, p.Type.Mark)})
			}
			return c.functionType(ps, e.Ret, "")
		}
		return ir.Invalid
	case *syntax.Ident:
		if d := c.constants[e.Name]; d != nil {
			if d.Value == nil && c.constantDecls[d] != nil {
				c.resolveConstant(d)
			}
			return d.T
		}
		if fn := c.funcs[e.Name]; fn != nil {
			if len(fn.TypeParams) > 0 {
				return ir.Invalid
			}
			return ir.FunctionWithResult(fn.Params, fn.Ret, "", fn.ReturnBorrow != nil && fn.ReturnBorrow.Fields == nil)
		}
		if c.fn != nil && c.fn.Receiver != nil {
			if st, ok := c.fn.Owner.(*ir.Struct); ok {
				if f := st.FieldByName(e.Name); f != nil && c.lookup(e.Name) == nil {
					return ir.ProjectedType(f.Type)
				}
			}
		}
		if v := c.lookup(e.Name); v != nil {
			return c.refineLocal(v.v).Type()
		}
	case *syntax.Call:
		if c.languageName(e.Fun) == "error" {
			return c.errorType
		}
		if sel, ok := e.Fun.(*syntax.Selector); ok && !sel.Associated && c.languageName(sel.X) == "stdi" && sel.Name == "line" {
			return ir.OptionalOf(ir.String)
		}
		if sel, ok := e.Fun.(*syntax.Selector); ok && !sel.Associated && c.languageName(sel.X) == "stdp" {
			return (&ir.ProcessCall{Name: sel.Name}).Type()
		}
		if t := c.yieldCallHint(e); t != nil {
			return t
		}
		if ft, ok := c.typeHint(e.Fun).(*ir.Function); ok {
			return ft.Ret
		}
		fun := e.Fun
		var explicit []*syntax.TypeExpr
		if app, ok := fun.(*syntax.TypeApply); ok {
			fun = app.X
			explicit = app.Args
		}
		if f, ok := fun.(*syntax.Selector); ok {
			if fn, ok := c.externMethod(f); ok && fn != nil {
				return fn.Ret
			}
			if f.Optional {
				return c.optionalCallHint(e, f, explicit)
			}
			if f.Associated && f.Name == "new" {
				if base, args := c.handleOwner(e, f); base != nil && len(e.Args) == 1 {
					if len(args) == 1 {
						probe := c.typeProbe()
						return ir.Instantiate(base, []ir.Type{probe.resolveType(args[0])})
					}
					elem := c.typeHint(e.Args[0])
					if e.HandleWord && base.Name == "Ref" && ir.HandleName(elem) == "Ref" {
						return elem
					}
					if base.Name == "VRef" {
						if name := ir.HandleName(elem); name != "IRef" && name != "Ref" {
							return ir.Invalid
						}
						elem = elem.(*ir.Struct).Args[0]
					}
					if elem == ir.Invalid {
						return ir.Invalid
					}
					return ir.Instantiate(base, []ir.Type{elem})
				}
				if te := arrayTypeExpr(f.X); te != nil && f.Name == "new" && ir.IsCollection(c.structs[te.Name]) {
					return c.typeProbe().resolveType(te)
				}
				if te := c.atomicOwner(f.X); te != nil && len(te.Args) == 1 {
					probe := c.typeProbe()
					return probe.resolveType(te)
				}
			}
			if t := c.timeCallHint(f); t != nil {
				return t
			}
			if f.Associated && c.asmOwner(f.X) {
				if t := c.asmHint(f, explicit); t != nil {
					return t
				}
			}
			if a, ok := c.typeHint(f.X).(*ir.Async); ok && !f.Associated {
				if family, method := lookupBuiltinMethod(a, f.Name); family == builtinAsync {
					if field, ok := unparen(f.X).(*syntax.Selector); ok && field.Name == "v" && ir.HandleName(c.typeHint(field.X)) == "IRef" {
						return ir.ResultOf(c.sharedResult(a.Elem))
					}
					return method.returnType(a)
				}
			}
			if c.languageName(f.X) == "Async" && f.Associated && len(e.Args) == 1 {
				if arr, ok := c.typeHint(e.Args[0]).(*ir.Array); ok {
					if a, ok := arr.Elem.(*ir.Async); ok {
						if method := builtinTaskCombiners[f.Name]; method.result != nil {
							return ir.AsyncOf(method.result(a.Elem))
						}
					}
				}
			}
			var fn *ir.Func
			if loose, call := c.looseCall(e, f); loose != nil {
				return c.hintCall(loose, explicit, call.Args)
			}
			if te := c.arrayConstructor(f); te != nil {
				return c.resolveType(te)
			}
			if f.Associated {
				if name := c.languageName(f.X); f.Name == "join" && len(e.Args) == 2 && (name == "Text" || name == "Array") {
					if name == "Text" {
						return ir.String
					}
					if a, ok := c.typeHint(e.Args[0]).(*ir.Array); ok {
						return a.Elem
					}
					return ir.Invalid
				}
				if c.languageName(f.X) == "Text" {
					input := ir.Type(ir.Invalid)
					if len(e.Args) == 1 {
						input = c.typeHint(e.Args[0])
					}
					return c.textNamespaceType(f.Name, input)
				}
				if id, ok := f.X.(*syntax.Ident); ok {
					owner := c.ownerType(id.Name)
					if owner == ir.CancelToken && f.Name == "new" {
						return owner
					}
					fn = c.method(owner, f.Name, true)
				}
			} else if st := c.typeHint(f.X); st != ir.Invalid {
				if ir.IsFiltered(st) && f.Name == "len" {
					return ir.Usize
				}
				if memoryMethod(st, f.Name) {
					return c.memHint(e, f, st, explicit)
				}
				if st == ir.CancelToken {
					if t := cancelResult(f.Name); t != nil {
						return t
					}
				}
				if ir.IsAtomic(st) {
					if t := c.atomicResult(st, f.Name); t != nil {
						return t
					}
				}
				family, method := lookupBuiltinMethod(st, f.Name)
				if family.isArray() {
					return method.result(st)
				}
				if c.iterableExtension(st, f.Name) {
					return c.iterableHint(e, f, st)
				}
				if family == builtinText || family == builtinTime || family == builtinPointer || family == builtinUninit {
					return method.result(st)
				}
				fn = c.method(st, f.Name, false)
				if fn == nil && family == builtinNumber {
					return method.result(st)
				}
			}
			if fn != nil {
				return c.hintCall(fn, explicit, e.Args)
			}
			if !f.Associated {
				if fn := c.method(c.typeHint(f), "[call]", false); fn != nil {
					return c.hintCall(fn, explicit, e.Args)
				}
			}
		}
		if f, ok := fun.(*syntax.Ident); ok {

			if c.fn != nil && c.fn.Receiver != nil {
				if fn := c.method(c.fn.Owner, f.Name, false); fn != nil {
					return c.hintCall(fn, explicit, e.Args)
				}
			}
			if fn := c.funcs[f.Name]; fn != nil {
				return c.hintCall(fn, explicit, e.Args)
			}
			if vi := c.lookup(f.Name); vi != nil {
				if fn := c.method(vi.v.Type, "[call]", false); fn != nil {
					return c.hintCall(fn, explicit, e.Args)
				}
			}
		}
	case *syntax.Unary:
		n := "[-u]"
		if e.Op == syntax.TILDE {
			n = "[~]"
		}
		if e.Op == syntax.NOT {
			n = "[!]"
		}
		x := c.typeHint(e.X)
		if fn := c.method(x, n, false); fn != nil {
			return fn.Ret
		}
		return x
	case *syntax.Binary:
		if e.Op == syntax.COALESCE {
			if _, nilLeft := unparen(e.X).(*syntax.NilLit); nilLeft {
				return c.typeHint(e.Y)
			}
		}
		// Se pregunta una sola vez por cada lado: en a + b + c + …, repetir
		// la pregunta duplicaría el trabajo en cada término.
		left := c.typeHint(e.X)
		if fn := c.method(left, operatorProtocol[binOps[e.Op]], false); fn != nil {
			return fn.Ret
		}
		switch e.Op {
		case syntax.SHL, syntax.SHR:
			return left
		case syntax.EQL, syntax.IDENTICAL, syntax.NEQ, syntax.LSS, syntax.LEQ, syntax.GTR, syntax.GEQ, syntax.LAND, syntax.LOR:
			return ir.Bool
		}
		right := c.typeHint(e.Y)
		if isUntyped(e.X) && !isUntyped(e.Y) || isTextLiteral(e.X) && !isTextLiteral(e.Y) && ir.IsText(right) {
			return right
		}
		if ir.IsTime(left) || ir.IsTime(right) {
			return timeBinaryType(binOps[e.Op], left, right)
		}
		if !isUntyped(e.Y) && ir.CanWiden(left, right) {
			return right
		}
		return left
	case *syntax.Ternary:
		if isUntyped(e.A) && !isUntyped(e.B) {
			return c.typeHint(e.B)
		}
		if isTextLiteral(e.A) && !isTextLiteral(e.B) {
			if b := c.typeHint(e.B); ir.IsText(b) {
				return b
			}
		}
		return c.typeHint(e.A)
	case *syntax.StructLit:
		if st := c.namedStruct(e.Name); st != nil {
			if len(st.TypeParams) > 0 {
				var ts []ir.Type
				if len(e.TypeArgs) > 0 {
					for _, a := range e.TypeArgs {
						ts = append(ts, c.valueTypeArg(a))
					}
				} else {
					sub := map[*ir.TypeParam]ir.Type{}
					for _, f := range e.Fields {
						if field := st.FieldByName(f.Name); field != nil {
							c.inferStructField(field.Type, f.Value, sub)
						}
					}
					for _, p := range st.TypeParams {
						t := sub[p]
						if t == nil {
							return ir.Invalid
						}
						ts = append(ts, t)
					}
				}
				if len(ts) == len(st.TypeParams) {
					return ir.Instantiate(st, ts)
				}
				return ir.Invalid
			}
			return st
		}
	case *syntax.Selector:
		if t := limitType(e); t != nil {
			return t
		}
		if e.Optional {
			t := c.typeHint(e.X)
			if o, ok := t.(*ir.Optional); ok {
				t = o.Elem
			}
			if st, ok := t.(*ir.Struct); ok {
				if f := st.FieldByName(e.Name); f != nil {
					return ir.OptionalOf(ir.ProjectedType(f.Type))
				}
			}
			if _, ok := t.(*ir.Array); ok && e.Name == "len" {
				return ir.OptionalOf(ir.I32)
			}
			return ir.Invalid
		}
		if tuple, ok := c.typeHint(e.X).(*ir.Tuple); ok {
			for i, t := range tuple.Elems {
				if fmt.Sprint(i) == e.Name {
					return t
				}
			}
		}
		if g, ok := c.typeHint(e.X).(*ir.Group); ok {
			for i, n := range g.Names {
				if n == e.Name {
					return g.Types[i]
				}
			}
		}
		if st, ok := c.typeHint(e.X).(*ir.Struct); ok {
			if f := st.FieldByName(e.Name); f != nil {
				t := ir.ProjectedType(f.Type)
				if o, ok := t.(*ir.Optional); ok {
					if key, ok := c.syntaxFieldPlace(e); ok && c.st.fields[key] {
						return o.Elem
					}
				}
				return t
			}
		}
		if e.Name == "len" && c.typeHint(e.X).Kind() == ir.KArray {
			return ir.I32
		}
	case *syntax.TupleExpr:
		ts := []ir.Type{}
		for _, v := range e.Elems {
			ts = append(ts, c.typeHint(v))
		}
		return ir.TupleOf(ts...)
	case *syntax.AddressExpr:
		if t := c.typeHint(e.X); t != ir.Invalid {
			return ir.AddressType(t)
		}
	case *syntax.DerefExpr:
		if t, ok := c.typeHint(e.X).(*ir.Pointer); ok {
			return t.Elem
		}
	case *syntax.CloneExpr:
		return c.typeHint(e.X)
	case *syntax.Index:
		t := c.typeHint(e.X)
		if _, ok := unparen(e.At).(*syntax.RangeExpr); ok {
			if a, ok := t.(*ir.Array); ok && a.Len != nil {
				return ir.ArrayOf(a.Elem)
			}
			return t
		}
		if fn := c.indexMethod(e, t); fn != nil {
			return fn.Ret
		}
		if ir.IsText(t) {
			return ir.TextUnit(t)
		} else if t == ir.TextRunes {
			return ir.Rune
		}
		if ir.IsFiltered(t) {
			return ir.CollectionElement(t)
		}
		if a, ok := t.(*ir.Array); ok {
			elem := ir.ProjectedType(a.Elem)
			if o, ok := elem.(*ir.Optional); ok {
				if key, stable := c.readIndexPlace(e); stable && c.st.fields[key] {
					return o.Elem
				}
			}
			return elem
		}
	case *syntax.ArrayLit:
		t := ir.Invalid
		for _, elem := range e.Elems {
			hint := c.typeHint(elem)
			if t == ir.Invalid {
				t = hint
			}
			if len(e.Elems) > 0 && (isUntyped(e.Elems[0]) && ir.IsNumeric(hint) || isTextLiteral(e.Elems[0]) && ir.IsText(hint)) && !isUntyped(elem) && !isTextLiteral(elem) {
				t = hint
				break
			}
		}
		if t != ir.Invalid {
			return ir.ArrayOf(t)
		}
	}
	return ir.Invalid
}

func (c *checker) loopElementHint(iter syntax.Expr) ir.Type {
	if rng, ok := unparen(iter).(*syntax.RangeExpr); ok {
		return c.typeHint(rng.Lo)
	}
	t := c.typeHint(iter)
	if t == ir.UTF {
		return ir.Rune
	}
	if t != ir.Invalid {
		if elem := c.iterElement(t, true); elem != nil {
			return elem
		}
		if elem := c.iterElement(t, false); elem != nil {
			return elem
		}
	}
	return ir.Invalid
}

// En la inferencia todavía puede faltar el tipo de alguna parte.
func bindPattern(p *syntax.TuplePattern, t ir.Type, bind func(syntax.Token, ir.Type)) {
	if len(p.Elems) == 0 {
		if p.Name.Text != "_" {
			bind(p.Name, t)
		}
		return
	}
	tuple, _ := t.(*ir.Tuple)
	for i, part := range p.Elems {
		elem := ir.Invalid
		if tuple != nil && i < len(tuple.Elems) {
			elem = tuple.Elems[i]
		}
		bindPattern(part, elem, bind)
	}
}
