package check

import (
	"reflect"
	"slices"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// A space describes ownership on its fields, including when it has an alias.
func (c *checker) borrowedResultType(te *syntax.TypeExpr) bool {
	return te != nil && te.Mark == "&" && !te.Function && c.groupSyntax(te) == nil
}

func (c *checker) resolveReturnType(fn *ir.Func, te *syntax.TypeExpr) ir.Type {
	if !c.borrowedResultType(te) {
		return c.resolveType(te)
	}
	unmarked := *te
	unmarked.Mark = ""
	t := c.resolveType(&unmarked)
	if t == ir.Invalid {
		return t
	}
	if fn.Receiver == nil || fn.Receiver.Mode != "&" && (fn.Name == "[[]]" || ir.IsText(t) || t.Kind() == ir.KArray) {
		fn.BorrowedReturn = true
		// Start recursive calls at the empty set of origins.
		fn.ReturnBorrow = &ir.BorrowResult{Static: true}
		return t
	}
	if fn.Receiver.Mode != "&" || fn.Owner.Kind() != ir.KStruct || fn.Protocol && fn.Name != "[[]]" {
		c.errf(te.Pos, "el retorno exclusivo requiere un método de struct con receptor &; revisa el receptor o quita & del retorno")
		return ir.Invalid
	}
	fn.ReturnBorrow = &ir.BorrowResult{Sources: []int{-1}, Mutable: true}
	return t
}

func exclusiveResult(x ir.Expr) *ir.Call {
	switch x := x.(type) {
	case *ir.Call:
		if x.Func.ReturnBorrow != nil && x.Func.ReturnBorrow.Mutable {
			return x
		}
	case *ir.OptionalCall:
		if x.Exclusive {
			return exclusiveResult(x.Body)
		}
	case *ir.FieldRef:
		return exclusiveResult(x.X)
	case *ir.Index:
		return exclusiveResult(x.X)
	case *ir.Unwrap:
		return exclusiveResult(x.X)
	case *ir.InterfaceValue:
		return exclusiveResult(x.X)
	}
	return nil
}

func (c *checker) viewOf(x ir.Expr) (*ir.BorrowResult, []loan) {
	switch x := x.(type) {
	case *ir.IterableCall:
		if ir.OptionalReadLoan(x) || ir.IsCollectionView(x.T) {
			return c.callView(&ir.Call{Receiver: x.X, Func: &ir.Func{Receiver: &ir.Var{}}}, &ir.BorrowResult{Sources: []int{-1}})
		}
	case *ir.OptionalField:
		if ir.OptionalReadLoan(x) {
			base := x.X
			for {
				field, ok := base.(*ir.OptionalField)
				if !ok {
					break
				}
				base = field.X
			}
			loans := c.loanOrigins(base)
			if len(loans) == 0 {
				loans = []loan{{}}
			}
			return &ir.BorrowResult{}, loans
		}
	case *ir.Coalesce:
		if x.Borrowed {
			return c.viewOf(x.X)
		}
	case *ir.OptionalCall:
		if x.ReadView {
			return c.callView(&ir.Call{Receiver: x.X, Func: &ir.Func{Receiver: x.Bind}}, &ir.BorrowResult{Sources: []int{-1}})
		}
		if x.Exclusive {
			return c.optionalLoan(x)
		}
	case *ir.Unwrap:
		if ir.OptionalMutableLoan(x.X) {
			return &ir.BorrowResult{Mutable: true}, c.optionalLoanOrigins(x.X)
		}
	case *ir.FieldRef:
		if ir.IsHandleType(x.X.Type()) && x.Field.Name != "v" {
			// Una portilla solo se presta en la llamada, no como alias local.
			return nil, nil
		}
	case *ir.RawMem:
		if x.Name == "bytes" {
			return &ir.BorrowResult{}, c.byteOrigins(x.Arg)
		}
	case *ir.Slice:
		if x.Lo == nil && x.Hi == nil && ir.IsFixedArray(x.X.Type()) && root(x.X) == nil {
			if loans := c.loanOrigins(x.X); len(loans) != 0 {
				return &ir.BorrowResult{}, loans
			}
			return &ir.BorrowResult{}, []loan{{}}
		}
		return c.sourceView(x.X, x.Pos)
	case *ir.StringCall:
		if x.View {
			return c.sourceView(x.X, x.Pos)
		}
	case *ir.ConstantRef:
		if x.Decl.Value != nil && x.Type() == ir.String {
			return &ir.BorrowResult{Static: true}, nil
		}
	case *ir.ViewValue:
		return c.viewOf(x.X)
	case *ir.VarRef:
		if v := x.Var; v.Param && v.Mode == "" && !v.Variadic && !v.Generic && (ir.IsText(v.Type) || v.Type.Kind() == ir.KArray && !ir.IsFixedArray(v.Type)) {
			return &ir.BorrowResult{}, []loan{{v: v}}
		}
		if x.Var.IsView {
			return &ir.BorrowResult{Static: c.st.staticViews[x.Var], Mixed: x.Var.MixedView, Mutable: x.Var.MutableView}, c.st.viewLoans[x.Var]
		}
	case *ir.Invoke:
		if b := x.T.ReturnBorrow; b != nil {
			if x.T.LendsCapture {
				if ir.IsCopy(x.Type()) {
					return nil, nil
				}
				// El entorno ocupa el lugar del receptor de un método.
				receiver := &ir.Var{Type: x.T, Mode: x.T.Mode}
				return c.callView(&ir.Call{Receiver: x.Fun, Func: &ir.Func{Receiver: receiver}}, b)
			}
			call := &ir.Call{Func: &ir.Func{Params: x.T.Params}, Args: x.Args}
			if f, ok := x.Fun.(*ir.FieldRef); ok && f.Field.CallbackPattern != nil {
				call.Func = &ir.Func{Params: f.Field.CallbackPattern.Params}
			}
			return c.callView(call, b)
		}
	case *ir.Call:
		b := x.Func.ReturnBorrow
		if b != nil && b.Fields == nil && (!ir.IsCopy(x.Type()) || b.Mutable) {
			return c.callView(x, b)
		}
	}
	if x != nil && implicitViewType(x.Type()) {
		var base ir.Expr
		var field string
		switch x := x.(type) {
		case *ir.FieldRef:
			base, field = x.X, x.Field.Name
		case *ir.Index:
			base, field = x.X, "[]"
		case *ir.Unwrap:
			base = x.X
		}
		if base != nil {
			if b, origins := c.viewOf(base); b != nil && (extendedViewType(x.Type()) || hasCaptureLoan(origins) || hasFrozenLoan(origins) || hasLockLoan(origins) ||
				throughExclusive(x) || ir.ContainsExclusive(x.Type()) || !ir.ContainsExclusive(base.Type()) && hasExclusiveOrigin(origins)) {
				loans := slices.Clone(origins)
				if b.Mixed {
					loans = append(loans, loan{v: root(base)})
				}
				for i := range loans {
					// El campo proyectado está en el entorno, no en el dueño.
					if field != "" && !loans[i].capture {
						if loans[i].path != "" {
							loans[i].path += "."
						}
						loans[i].path += field
					}
				}
				return &ir.BorrowResult{Static: b.Static}, loans
			}
		}
	}
	if c.fn != nil && x != nil && ir.IsOwned(x.Type()) {
		// Preserve direct borrowed inputs and their projections through local aliases.
		if v, path := place(x); v != nil {
			if v.LockValue && implicitViewType(x.Type()) {
				return &ir.BorrowResult{}, []loan{{v: v, path: path}}
			}
			// Guardar la proyección en otro nombre presta el dato. La
			// escritura directa sigue comprobando el permiso de la raíz.
			if projection := ir.HandleProjection(x); projection != nil && projection.Field.Name == "v" && implicitViewType(x.Type()) {
				return &ir.BorrowResult{}, []loan{{v: v, path: path, frozen: true}}
			}
			if implicitViewType(x.Type()) && (throughExclusive(x) ||
				v.Param && ir.BorrowedInput(v) && ir.ContainsExclusive(x.Type())) {
				return &ir.BorrowResult{}, []loan{{v: v, path: path}}
			}
			if c.fn.BorrowedReturn && v.IsView && !v.MixedView && !v.MutableView {
				return &ir.BorrowResult{Static: c.st.staticViews[v]}, c.st.viewLoans[v]
			}
			wholeView := ((path == "" && v.Mode == "") || extendedViewType(x.Type()) && ir.BorrowedInput(v)) &&
				!v.Variadic && c.arrow == nil &&
				implicitViewType(x.Type()) && inferredViewSource(x.Type(), c.fn.Ret)
			if value, ok := x.(*ir.InterfaceValue); ok && value.Interface != ir.UTF && path == "" {
				if !ir.BorrowedInput(v) {
					return nil, nil
				}
				if value.X.Type() == ir.String && (v.IsView || v.Param && v.Mode == "") {
					// The trait is implemented by String; a str slice cannot supply it.
					return &ir.BorrowResult{}, []loan{{}}
				}
			}
			if (c.fn.BorrowedReturn || wholeView) && (v.Param || v == c.fn.Receiver) && v.Mode != "*" {
				return &ir.BorrowResult{}, []loan{{v: v, path: path, mode: v.Mode}}
			}
		}
	}
	return nil, nil
}

func (c *checker) arrayArgumentView(x ir.Expr, param *ir.Var, pos syntax.Pos) ir.Expr {
	src, srcArray := x.Type().(*ir.Array)
	dst, dstArray := param.Type.(*ir.Array)
	if param.Mode != "" || !srcArray || src.Len == nil || !dstArray || dst.Len != nil || src.Elem != dst.Elem {
		return x
	}
	return &ir.Slice{X: x, T: dst, Pos: ir.SourcePos{Line: pos.Line, Col: pos.Col}}
}

// Loan origins can outlive evaluation of a view even when the result is
// not itself a place. Projections of a borrowed result keep the full origin.
func (c *checker) loanOrigins(x ir.Expr) []loan {
	if base := optionalLoanRoot(x); base != nil {
		return c.optionalLoanOrigins(base)
	}
	for {
		if v, path := place(x); v != nil {
			l := loan{v: v, path: path}
			if exclusiveResult(x) != nil {
				l.mode = "&"
			}
			return []loan{l}
		}
		switch e := x.(type) {
		case *ir.Slice:
			x = e.X
		case *ir.Index:
			x = e.X
		case *ir.FieldRef:
			x = e.X
		case *ir.Unwrap:
			x = e.X
		case *ir.ViewValue:
			x = e.X
		case *ir.InterfaceValue:
			x = e.X
		case *ir.StringCall:
			if !e.View {
				return nil
			}
			x = e.X
		case *ir.Call, *ir.Invoke, *ir.RawMem, *ir.OptionalCall:
			_, loans := c.viewOf(x)
			return loans
		default:
			return nil
		}
	}
}

func (c *checker) borrowArgument(x ir.Expr, mode string, p syntax.Pos) {
	if ir.OptionalReadLoan(x) {
		c.optionalLoanCopy(x, p)
	}
	if ir.OptionalMutableLoan(x) {
		if mode == "&" {
			c.errf(p, "el resultado de ?. presta el contenido; comprueba el opcional antes de pasarlo con &")
		} else {
			c.optionalLoanCopy(x, p)
		}
	}
	switch x := x.(type) {
	case *ir.InterfaceValue:
		if x.Interface != ir.UTF && x.X.Type() == ir.String {
			if view, _ := c.viewOf(x.X); view != nil {
				c.needClone(x.X, p, "la interfaz necesita un text propio")
			}
		}
	case *ir.Some:
		if u, ok := x.X.(*ir.Unwrap); ok && u.X.Type() == x.Type() {
			c.borrowArgument(u.X, mode, p)
			return
		}
		c.consume(x, transferPurpose{kind: moveArgument, name: "el argumento"}, p)
		return
	case *ir.UnionValue, *ir.UnionConvert, *ir.TupleValue:
		c.consume(x, transferPurpose{kind: moveArgument, name: "el argumento"}, p)
		return
	}
	// The direct place needs its capability checked here. A temporary view
	// already checked its sources during evaluation, where any leases on the
	// aliases it used are still in context.
	if v, path := place(x); v != nil {
		if exclusiveResult(x) != nil {
			mode = "&"
		}
		c.checkLoans(v, path, mode, p)
	} else if ir.IsCopy(x.Type()) && x.Type().Kind() != ir.KStruct {
		return
	}
	for _, l := range c.loanOrigins(x) {
		if l.v == nil {
			continue
		}
		if mode == "&" {
			l.mode = mode
		}
		c.loans = append(c.loans, l)
	}
}

func (c *checker) callView(x *ir.Call, b *ir.BorrowResult) (*ir.BorrowResult, []loan) {
	if b == nil {
		return nil, nil
	}
	var loans []loan
	for _, index := range b.Sources {
		input, param := x.Receiver, x.Func.Receiver
		if index >= 0 && index < len(x.Args) {
			input, param = x.Args[index], x.Func.Params[index]
		}
		// A default can reuse an argument already evaluated by the caller.
		if ref, ok := input.(*ir.VarRef); ok {
			for i, temp := range x.ArgTemps {
				if ref.Var == temp {
					input = x.Args[i]
					break
				}
			}
		}
		if input == nil || param == nil {
			continue
		}
		if value, ok := input.(*ir.InterfaceValue); ok && value.Interface == ir.UTF {
			input = value.X
		}
		if param.Generic && genericViewTemporary(input) {
			loans = append(loans, loan{})
		} else if source, deps := c.viewOf(input); source != nil {
			if b.Mutable && hasLockLoan(deps) {
				deps = slices.Clone(deps)
				for i := range deps {
					deps[i].mode = "&"
				}
			}
			loans = append(loans, deps...)
			if source.Mutable {
				if ref, ok := input.(*ir.VarRef); ok {
					loans = append(loans, loan{v: ref.Var, mode: param.Mode})
				}
			}
			if source.Mixed {
				// The borrowed result may point into storage owned by this value.
				loans = append(loans, loan{v: root(input)})
			}
		} else if v, path := place(input); v != nil {
			loans = append(loans, loan{v: v, path: path, mode: param.Mode})
		} else if origins := c.loanOrigins(input); len(origins) != 0 {
			loans = append(loans, origins...)
		} else if _, static := input.(*ir.Str); !static {
			loans = append(loans, loan{})
		}
	}
	if b.Capture {
		for i := range loans {
			loans[i].capture = true
			loans[i].copyAt = viewCopySite{}
		}
	}
	return &ir.BorrowResult{Static: len(loans) == 0, Mixed: b.Mixed, Mutable: b.Mutable}, loans
}

// Generic storage (&String, &Vec or &Box) needs an owned temporary to
// accept a slice or an erased trait object.
func genericViewTemporary(x ir.Expr) bool {
	if x.Type().Kind() == ir.KTypeParam || !(ir.IsText(x.Type()) || x.Type().Kind() == ir.KArray || x.Type().Kind() == ir.KInterface) {
		return false
	}
	switch x := x.(type) {
	case *ir.Invoke:
		return !x.T.LendsCapture
	case *ir.VarRef:
		return x.Var.IsView || x.Var.Param && !x.Var.Generic && (x.Var.Mode == "" || x.Var.Mode == "&" && x.Type().Kind() == ir.KInterface)
	case *ir.FieldRef, *ir.Index:
		return false
	}
	return true
}

// Source positions survive the fixed-point recheck, unlike local IR variables.
type viewCopySite struct {
	fn    *ir.Func
	pos   syntax.Pos
	field int
}

func (c *checker) releaseReturnedViews(owner *ir.Var, path string) {
	for view, loans := range c.st.viewLoans {
		if !c.viewLive(view) {
			continue
		}
		for _, l := range loans {
			if l.v == owner && overlap(l.path, path) && l.copyAt.fn != nil && !c.viewCopies[l.copyAt] {
				c.viewCopies[l.copyAt] = true
			}
		}
	}
}

// Si el dueño se mueve o se reemplaza, el diagnóstico corresponde al
// préstamo que necesita la copia, antes de la pérdida de su origen.
func (c *checker) callLoans(x ir.Expr, pos syntax.Pos, field int, loans []loan) []loan {
	switch x.(type) {
	case *ir.Call, *ir.Invoke, *ir.GroupViews, *ir.IterableCall:
	default:
		return loans
	}
	if hasLockLoan(loans) {
		return loans
	}
	loans = slices.Clone(loans)
	for i := range loans {
		if !loans[i].capture {
			loans[i].copyAt = viewCopySite{c.cloneOwner, pos, field}
		}
	}
	return loans
}

// El diagnóstico señala la expresión que hay que clonar antes de perder el origen.
func (c *checker) keepReturnedView(v *ir.Var, x ir.Expr, pos syntax.Pos) ir.Expr {
	b, loans := c.viewOf(x)
	if hasLockLoan(loans) && c.viewEscapes(v, loans) {
		c.errf(pos, "la vista no puede sobrevivir al lock; usa clone")
		return x
	}
	if b == nil || b.Mutable || ir.HandleName(x.Type()) == "RefLock" {
		return x
	}
	if c.viewEscapes(v, loans) || c.viewCopies[viewCopySite{c.cloneOwner, pos, -1}] {
		for _, l := range loans {
			if l.capture {
				if l.v != nil {
					c.errf(pos, "el préstamo de la captura sobrevive a su dueño; conserva la función hasta el último uso")
				}
				return x
			}
		}
		if !ir.IsCloneable(x.Type()) {
			c.errf(pos, "el resultado prestado no puede clonarse; conserva su origen hasta el último uso")
			return x
		}
		return c.needClone(x, pos, "el resultado sobrevive a su origen")
	}
	return x
}

func (c *checker) viewEscapes(v *ir.Var, loans []loan) bool {
	for _, l := range loans {
		// Una vista de una global depende del préstamo temporal de la celda.
		if l.v == nil || l.v.Global != nil {
			return true
		}
		if l.v.LockValue && v != nil {
			// Un desarme de Lock:keys se declara antes de tomar el permiso.
			// Lo que delimita la vista es la cabecera que lo habilitó.
			permit := c.lockValueScope(l.v)
			for s := c.scope; s != nil; s = s.parent {
				if info := s.vars[v.Name]; info != nil && info.v == v {
					break
				}
				if s == permit {
					return true
				}
			}
		}
		if v == nil || c.varScopes[l.v] == c.varScopes[v] {
			continue
		}
		name := v.Name
		group := ""
		if field := c.viewNames[v]; field != "" {
			name = field
			group, _, _ = strings.Cut(field, ".")
		}
		for used := range c.viewScopeExits[c.varScopes[l.v]] {
			if used == name || used == group || strings.HasPrefix(used, name+".") {
				return true
			}
		}
	}
	return false
}

func (c *checker) bindView(v *ir.Var, x ir.Expr, pos syntax.Pos) bool {
	b, loans := c.viewOf(x)
	optionalMutable := ir.OptionalMutableLoan(x)
	optionalRead := ir.OptionalReadLoan(x)
	if _, nilValue := x.(*ir.Nil); nilValue && (v.OptionalMutableView || v.OptionalReadView) {
		c.st.releaseView(v)
		return true
	}
	if v.IsView && (v.MutableView != (b != nil && b.Mutable) || v.OptionalMutableView != optionalMutable || v.OptionalReadView != optionalRead) {
		c.errf(pos, "mantén el tipo de préstamo de %s; declara otra variable para este valor", v.Name)
		return true
	}
	if b != nil && b.Mutable {
		if ref, ok := x.(*ir.VarRef); ok && ref.Var != v {
			loans = append(slices.Clone(loans), loan{v: ref.Var, mode: "&"})
		}
		if base := optionalLoanRoot(x); base != nil {
			if ref, ok := base.(*ir.VarRef); ok {
				ref.Var.Reassigned = true
			}
			if v.IsView && c.viewEscapes(v, loans) {
				c.errf(pos, "el préstamo exclusivo sobrevive a su origen; conserva el dueño hasta el último uso")
			}
		}
	}
	if b != nil && b.Mixed {
		if owner, path := place(x); owner != nil {
			b = &ir.BorrowResult{}
			loans = append(slices.Clone(loans), loan{v: owner, path: path})
		}
	}
	if b != nil && !b.Mutable {
		// El préstamo ya diagnosticado no debe provocar otro error en el dueño.
		if c.viewCopies[viewCopySite{c.cloneOwner, pos, -1}] {
			loans = nil
		}
		loans = c.callLoans(x, pos, -1, loans)
	}
	v.OptionalReadView = optionalRead
	v.OptionalMutableView = optionalMutable
	return c.bindViewResult(v, b, loans, pos)
}

func (c *checker) bindViewResult(v *ir.Var, b *ir.BorrowResult, loans []loan, pos syntax.Pos) bool {
	c.st.setStaticView(v, b != nil && b.Static)
	if b == nil {
		return false
	}
	if !c.checkPortLoanMove(v.Type, pos) {
		return true
	}
	for _, l := range loans {
		if c.manualValue(l.v) {
			c.errf(pos, "no se puede demostrar la vida de una vista del permiso manual; úsala en la misma expresión o clona el dato")
			return true
		}
		if l.v == nil || l.v.Global != nil {
			if b.Mutable {
				c.errf(pos, "el préstamo exclusivo depende de un valor temporal; úsalo en la misma cadena")
			} else if l.capture || !ir.IsCloneable(v.Type) {
				// Las vistas clonables ya se diagnosticaron en keepReturnedView.
				c.errf(pos, "la vista depende de un valor temporal; guarda su dueño antes de prestar")
			}
			break
		}
	}
	v.IsView = true
	recordViewOwners(v, loans)
	v.MutableView = b.Mutable
	v.MixedView = v.MixedView || b.Mixed
	c.st.viewLoans[v] = loans
	return true
}

func recordViewOwners(v *ir.Var, loans []loan) {
	for _, l := range loans {
		if l.v != nil && l.v != v && !slices.Contains(v.ViewOwners, l.v) {
			v.ViewOwners = append(v.ViewOwners, l.v)
		}
	}
}

func (c *checker) groupFieldView(x ir.Expr, index int) (*ir.BorrowResult, []loan) {
	switch x := x.(type) {
	case *ir.GroupViews:
		if x.Result != nil {
			return c.callView(x.Call, x.Result.Fields[index])
		}
	case *ir.GroupValue:
		return c.viewOf(x.Elems[index])
	case *ir.Call:
		if b := x.Func.ReturnBorrow; b != nil && b.Fields != nil {
			return c.callView(x, b.Fields[index])
		}
	}
	return nil, nil
}

// Comprueba por separado la vida de cada campo devuelto.
func (c *checker) keepGroupFields(x ir.Expr, vars []*ir.Var, pos syntax.Pos) ir.Expr {
	call, ok := x.(*ir.Call)
	if !ok || call.Func.ReturnBorrow == nil || call.Func.ReturnBorrow.Fields == nil {
		return x
	}
	var fields []*ir.BorrowResult
	for i, field := range call.Func.ReturnBorrow.Fields {
		if ir.HandleName(call.Type().(*ir.Group).Types[i]) == "RefLock" {
			// bindViewResult comprueba la portilla al guardar el campo.
			continue
		}
		var dest *ir.Var
		if vars != nil {
			dest = vars[i]
			if dest.Name == "_" {
				continue
			}
		}
		_, loans := c.callView(call, field)
		if c.viewCopies[viewCopySite{c.cloneOwner, pos, i}] || c.viewEscapes(dest, loans) {
			if hasLockLoan(loans) {
				c.errf(pos, "la vista no puede sobrevivir al lock; usa clone")
				continue
			}
			if fields == nil {
				fields = slices.Clone(call.Func.ReturnBorrow.Fields)
			}
			fields[i] = nil
			c.needClone(call, pos, "el campo "+call.Type().(*ir.Group).Names[i]+" sobrevive a su origen")
		}
	}
	if fields != nil {
		return &ir.GroupViews{Call: call, Result: groupReturn(fields)}
	}
	return x
}

type returnedBorrow struct {
	value ir.Expr
	pos   syntax.Pos
	view  *ir.BorrowResult
	stmt  *ir.Return
}

func (c *checker) returnView(x ir.Expr, pos syntax.Pos) ir.Expr {
	if containsKeys(x.Type()) {
		c.errf(pos, "no se pueden devolver las llaves de lock; conservan destinos prestados")
		return x
	}
	if containsToken(x.Type()) {
		c.errf(pos, "no se puede devolver el token de lock")
		return x
	}
	if b := c.fn.ReturnBorrow; b != nil && b.Mutable {
		c.exclusiveReturn(x, pos)
		return x
	}
	if x.Type() != c.fn.Ret {
		return c.consume(x, transferPurpose{kind: moveReturn}, pos)
	}
	y, result := c.returnedView(x, pos, false)
	if x.Type() != ir.Never {
		c.returnViews = append(c.returnViews, returnedBorrow{pos: pos, view: result, value: x})
	}
	return y
}

func (c *checker) finishReturnedViews(fn *ir.Func) {
	if fn.ReturnBorrow != nil && fn.ReturnBorrow.Mutable {
		return
	}
	if fn.Receiver != nil && c.methodReturns != nil {
		c.methodReturns[fn] = c.returnViews
	}
	result := summarizeViews(c.returnViews)
	if !reflect.DeepEqual(fn.ReturnBorrow, result) {
		fn.ReturnBorrow = result
		c.concreteChanged = true
	}
}

func (c *checker) returnedView(x ir.Expr, pos syntax.Pos, prepared bool) (ir.Expr, *ir.BorrowResult) {
	if optionalLoanRoot(x) != nil {
		return c.optionalLoanCopy(x, pos), nil
	}
	switch x := x.(type) {
	case *ir.ViewBlock:
		return x, x.Result
	case *ir.GroupValue:
		fields := make([]*ir.BorrowResult, len(x.Elems))
		for i, elem := range x.Elems {
			x.Elems[i], fields[i] = c.returnedView(elem, pos, x.Prepared)
		}
		return x, groupReturn(fields)
	case *ir.Cond:
		a, first := c.returnedView(x.A, pos, prepared)
		b, second := c.returnedView(x.B, pos, prepared)
		y := &ir.Cond{C: x.C, A: a, B: b}
		if x.A.Type() == ir.Never {
			return y, second
		}
		if x.B.Type() == ir.Never {
			return y, first
		}
		return y, mergeReturnedViews(first, second)
	}
	if g, ok := x.Type().(*ir.Group); ok {
		fields := make([]*ir.BorrowResult, len(g.Types))
		for i := range fields {
			b, loans := c.groupFieldView(x, i)
			fields[i] = c.returnSources(b, loans, pos, g.Types[i], x)
		}
		result := groupReturn(fields)
		if call, ok := x.(*ir.Call); ok && call.Func.ReturnBorrow != nil {
			// Compare storage field by field; result sources are already in the
			// caller's coordinate system.
			for i, field := range call.Func.ReturnBorrow.Fields {
				if field != nil && fields[i] == nil {
					return &ir.GroupViews{Call: call, Result: result}, result
				}
			}
		}
		return x, result
	}
	// Un índice de lectura puede prestar incluso elementos Copy.
	if c.fn.BorrowedReturn && c.fn.Name == "[[]]" && ir.IsCopy(x.Type()) && c.fromReceiver(x) {
		return &ir.ViewValue{X: x}, &ir.BorrowResult{Sources: []int{-1}}
	}
	b, loans := c.viewOf(x)
	if b == nil && implicitViewType(x.Type()) && !indexed(x) && !ir.IsHandleType(x.Type()) {
		// Una proyección directa de una entrada prestada tiene su misma vida.
		if v, path := place(x); v != nil && path != "" && v.Param && ir.BorrowedInput(v) && !v.Variadic && !ir.IsHandleType(v.Type) && !indirectPlace(x) {
			b, loans = &ir.BorrowResult{}, []loan{{v: v, path: path}}
		}
	}
	if b != nil {
		result := c.returnSources(b, loans, pos, x.Type(), x)
		if result == nil {
			return x, nil
		}
		return &ir.ViewValue{X: x, Mixed: b.Mixed}, result
	}
	if !prepared {
		x = c.consume(x, transferPurpose{kind: moveReturn}, pos)
	}
	return x, nil
}

func (c *checker) returnSources(b *ir.BorrowResult, loans []loan, pos syntax.Pos, t ir.Type, x ir.Expr) *ir.BorrowResult {
	if b == nil {
		return nil
	}
	if hasLockLoan(loans) {
		c.errf(pos, "la vista no puede sobrevivir al lock; usa clone")
		return nil
	}
	result := &ir.BorrowResult{Static: len(loans) == 0, Mixed: b.Mixed}
	for _, l := range loans {
		result.Capture = result.Capture || l.capture
		if l.v != nil && l.v == c.fn.Receiver && l.v.Mode != "*" {
			result.Sources = append(result.Sources, -1)
			continue
		}
		index := slices.Index(c.fn.Params, l.v)
		if l.v == nil || index < 0 || !ir.BorrowedInput(l.v) {
			if !c.checkPortLoanMove(t, pos) {
				return nil
			}
			if l.capture {
				c.errf(pos, "el préstamo de la captura sobrevive a su dueño; conserva la función hasta el último uso")
				return nil
			}
			if !ir.IsCloneable(t) {
				c.errf(pos, "el resultado prestado no puede clonarse; conserva su origen hasta el último uso")
				return nil
			}
			c.needClone(x, pos, "el dueño deja de vivir al volver")
			return nil
		}
		result.Sources = append(result.Sources, index)
	}
	slices.Sort(result.Sources)
	result.Sources = slices.Compact(result.Sources)
	return result
}

func groupReturn(fields []*ir.BorrowResult) *ir.BorrowResult {
	result := &ir.BorrowResult{Static: true, Fields: fields}
	for _, field := range fields {
		if field != nil {
			result.Static = result.Static && field.Static
			result.Sources = append(result.Sources, field.Sources...)
		}
	}
	slices.Sort(result.Sources)
	result.Sources = slices.Compact(result.Sources)
	for _, field := range fields {
		if field != nil {
			return result
		}
	}
	return nil
}

func mergeReturnedViews(a, b *ir.BorrowResult) *ir.BorrowResult {
	if a == nil && b == nil {
		return nil
	}
	if a == nil {
		a, b = b, a
	}
	if a.Fields != nil || b != nil && b.Fields != nil {
		if a.Fields == nil {
			a, b = b, a
		}
		fields := make([]*ir.BorrowResult, len(a.Fields))
		for i, field := range a.Fields {
			var other *ir.BorrowResult
			if b != nil && b.Fields != nil {
				other = b.Fields[i]
			}
			fields[i] = mergeReturnedViews(field, other)
		}
		return groupReturn(fields)
	}
	result := *a
	if b == nil {
		result.Mixed = true
	} else {
		result.Static = a.Static && b.Static
		result.Mixed = a.Mixed || b.Mixed
		result.Capture = a.Capture || b.Capture
		result.Sources = append(slices.Clone(a.Sources), b.Sources...)
		slices.Sort(result.Sources)
		result.Sources = slices.Compact(result.Sources)
	}
	return &result
}

func pointerBase(p ir.Expr) ir.Expr {
	for {
		switch x := p.(type) {
		case *ir.PointerCall:
			if x.Name == "add" || x.Name == "sub" {
				p = x.X
				continue
			}
		case *ir.Clone:
			p = x.X
			continue
		case *ir.Address:
			if d, ok := x.X.(*ir.Deref); ok {
				p = d.X
				continue
			}
		}
		return p
	}
}

func (c *checker) pointerTarget(p ir.Expr) fieldPlace {
	switch x := pointerBase(p).(type) {
	case *ir.Address:
		v, path := place(x.X)
		return fieldPlace{v, path}
	case *ir.VarRef:
		if info := c.lookup(x.Var.Name); info != nil && info.v == x.Var && !x.Var.Reassigned {
			return info.pointerTarget
		}
	}
	return fieldPlace{}
}

// Solo la vista presta el dato. Al perder la procedencia (por ejemplo tras
// una llamada), quien escribió el unsafe garantiza su vigencia e inmovilidad.
func (c *checker) byteOrigins(p ir.Expr) []loan {
	p = pointerBase(p)
	if a, ok := p.(*ir.Address); ok {
		p = a.X
	} else if target := c.pointerTarget(p); target.v != nil {
		return append(c.loanOrigins(p), loan{v: target.v, path: target.path})
	}
	if origins := c.loanOrigins(p); len(origins) != 0 {
		return origins
	}
	return []loan{{}}
}

func (c *checker) sourceView(x ir.Expr, pos ir.SourcePos) (*ir.BorrowResult, []loan) {
	if b, loans := c.viewOf(x); b != nil {
		if b.Mixed {
			return &ir.BorrowResult{}, append(slices.Clone(loans), loan{v: root(x)})
		}
		return b, loans
	}
	if v, path := place(x); v != nil {
		return &ir.BorrowResult{}, []loan{{v: v, path: path, mode: ""}}
	}
	if loans := c.loanOrigins(x); len(loans) != 0 {
		return &ir.BorrowResult{}, loans
	}
	if _, ok := x.(*ir.Str); ok {
		return &ir.BorrowResult{Static: true}, nil
	}
	c.errf(syntax.Pos{Line: pos.Line, Col: pos.Col}, "la vista necesita un dueño con nombre; guarda el text o array antes de recortarlo")
	return &ir.BorrowResult{}, nil
}

// These unmarked data parameters use a read-only reference in the calling
// convention. A whole value can retain that reference when returned.
func implicitViewType(t ir.Type) bool {
	if t == nil || !ir.IsOwned(t) {
		return false
	}
	switch t.Kind() {
	case ir.KArray, ir.KStruct, ir.KTuple, ir.KOptional, ir.KUnion:
		return true
	}
	return ir.IsText(t) || extendedViewType(t)
}

// The result may be projected after a borrowed aggregate is renamed.
func inferredViewSource(t, result ir.Type) bool {
	if result == nil {
		return false
	}
	if t == result || result.Kind() == ir.KGroup {
		return true
	}
	if extendedViewType(result) {
		switch t.Kind() {
		case ir.KArray, ir.KTuple, ir.KStruct, ir.KOptional:
			return true
		}
	}
	return false
}

func extendedViewType(t ir.Type) bool {
	switch t.Kind() {
	case ir.KTypeParam, ir.KInterface, ir.KIterator, ir.KAsync:
		return true
	}
	return false
}

func canReturnView(t ir.Type) bool {
	return implicitViewType(t) || t.Kind() == ir.KGroup
}

func (c *checker) openViewExpr(x syntax.Expr, t ir.Type, enabled bool) func() {
	prior := c.viewExprs
	c.viewExprs = nil
	if enabled && canReturnView(t) {
		c.viewExprs = map[syntax.Expr]bool{}
		var mark func(syntax.Expr)
		mark = func(x syntax.Expr) {
			switch x := unparen(x).(type) {
			case *syntax.BlockExpr, *syntax.UnsafeExpr, *syntax.IfExpr, *syntax.SwitchExpr:
				c.viewExprs[x] = true
			case *syntax.Ternary:
				c.viewExprs[x] = true
				mark(x.A)
				mark(x.B)
			}
		}
		mark(x)
	}
	return func() { c.viewExprs = prior }
}

func summarizeViews(returns []returnedBorrow) *ir.BorrowResult {
	var result *ir.BorrowResult
	for i, ret := range returns {
		if i == 0 {
			result = ret.view
		} else {
			result = mergeReturnedViews(result, ret.view)
		}
	}
	return result
}

func (c *checker) finishBlockExpr(ctx *blockReturn, x ir.Expr) ir.Expr {
	if x.Type().Kind() == ir.KAsync {
		if c.blockTasks == nil {
			c.blockTasks = map[ir.Expr][]ir.Expr{}
		}
		c.blockTasks[x] = ctx.taskOrigins
	}
	if !ctx.returnsView || !canReturnView(x.Type()) {
		return x
	}
	result := summarizeViews(ctx.views)
	if result == nil {
		return x
	}
	for _, ret := range ctx.views {
		ret.stmt.Borrow = result
	}
	return &ir.ViewBlock{X: x, Result: result}
}
