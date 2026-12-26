package check

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// El propósito viaja con el valor y sus componentes. Solo los diagnósticos
// usan el nombre del destino.
type transferPurpose struct {
	kind     transferKind
	argument bool
	name     string
}

type transferKind uint8

const (
	noTransfer transferKind = iota // un defer puede leer sin mover
	moveAssignment
	moveField
	moveArgument
	moveCallArgument
	moveDisposeArgument
	moveInvokeArgument
	moveCombine
	moveReturn
	moveLocalArrow
	moveConditional
	moveBlock
	moveTaskCapture
	moveArrowCapture
	moveDefer
	moveDispose
	moveElement
	moveArray
	moveFill
	moveTuple
	moveGroup
	moveDestructure
	moveCoalesce
	movePreparedArgument
	moveInvoke
	moveRef
	moveWait
	moveYield
	moveYieldSource
	moveFor
	moveTraversal
	moveIterator
	moveFilter
	moveFixedCast
)

func assignmentTo(name string) transferPurpose {
	return transferPurpose{kind: moveAssignment, name: name}
}

func fieldTarget(name string) transferPurpose {
	return transferPurpose{kind: moveField, name: name}
}

func callArgument(name string) transferPurpose {
	// Por compatibilidad también los argumentos de una función ordinaria
	// llamada dispose siguen las comprobaciones de dispose().
	if name == "dispose" {
		return transferPurpose{kind: moveDisposeArgument}
	}
	return transferPurpose{kind: moveCallArgument, name: name}
}

func (to transferPurpose) isDispose() bool {
	return to.kind == moveDispose || to.kind == moveDisposeArgument
}

func (to transferPurpose) escapes() bool {
	return to.kind != moveLocalArrow && to.kind != moveConditional && to.kind != moveBlock
}

func (to transferPurpose) destination() string {
	switch to.kind {
	case moveAssignment, moveArgument, moveFixedCast:
		return to.name
	case moveField:
		return "el campo " + to.name
	case moveCallArgument:
		return to.name + "()"
	case moveCombine:
		return "Async:" + to.name
	case moveReturn:
		return "return"
	case moveLocalArrow:
		return "local arrow"
	case moveConditional:
		return "el ternario"
	case moveBlock:
		return "el bloque"
	case moveTaskCapture:
		return "la tarea"
	case moveArrowCapture:
		return "la arrow"
	case moveDefer:
		return "defer"
	case moveDispose, moveDisposeArgument:
		return "dispose()"
	case moveElement:
		return "el elemento"
	case moveArray:
		return "el array"
	case moveFill:
		return "fill"
	case moveTuple:
		return "la tupla"
	case moveGroup:
		return "el space"
	case moveDestructure:
		return "desarmar"
	case moveCoalesce:
		return "??"
	case movePreparedArgument:
		return "el argumento"
	case moveInvoke, moveInvokeArgument:
		return "la llamada"
	case moveRef:
		if to.name != "" {
			return to.name
		}
		return "ref"
	case moveWait:
		return "wait()"
	case moveYield:
		return "yield"
	case moveYieldSource:
		return "el Yield"
	case moveFor:
		return "el for"
	case moveTraversal:
		return "el recorrido"
	case moveFilter:
		return "filter"
	case moveIterator:
		return "el iterador"
	}
	panic("propósito de movimiento desconocido")
}

func (to transferPurpose) movedTo() string {
	if to.kind == moveReturn {
		return "con return"
	}
	return "a " + to.destination()
}

type movedAt struct {
	partial      bool // solo algunos caminos movieron este lugar
	alternatives []movedAt

	pos         syntax.Pos
	to          transferPurpose
	disposable  *ir.Struct
	disposePath string
}

func (m movedAt) takesValue() bool {
	return m.to.kind != noTransfer
}

func mergeMoves(a, b movedAt) movedAt {
	// A strict assignment move must remain an error on every merged path.
	if a.to.argument && !b.to.argument {
		a, b = b, a
	}
	a.partial = a.partial || b.partial
	a.alternatives = append(append([]movedAt(nil), a.alternatives...), b)
	return a
}
func (c *checker) checkCleanupMove(move movedAt) {
	if st := move.disposable; st != nil {
		// A whole-value use includes the cleanup that runs when an owner leaves.
		msg := fmt.Sprintf("no se mueve un campo de %s con [dispose] sin reponerlo; repón el campo o usa clone", st.Name)
		for _, err := range c.errs {
			if err.Pos == move.pos && err.Msg == msg {
				return
			}
		}
		c.errf(move.pos, "%s", msg)
	}
	for _, alt := range move.alternatives {
		c.checkCleanupMove(alt)
	}
}

// use: leer una variable que ya se movió es error.
func (c *checker) use(vi *varInfo, p syntax.Pos) {
	c.globalAccess(vi, p)
	c.capture(vi.v, "")
	c.useRoot(vi, p)
	c.usePath(vi.v, "", p)
}
func (c *checker) useRoot(vi *varInfo, p syntax.Pos) {
	if ir.IsLockToken(vi.v.Type) {
		c.liveToken(c.st.tokenLoans[vi.v], p)
	}
	if vi.v.KeyValue {
		c.checkKeyValue(vi.v, p)
	}
	vi.used = true
	if actual := c.lookup(vi.v.Name); actual != nil && actual.v == vi.v {
		actual.used = true
	}
	if c.st.initialization[vi.v]&unassigned != 0 && !c.st.dead {
		c.errf(p, "%s puede no tener valor; asígnale uno antes de leerla", vi.v.Name)
	}
	if m, ok := c.st.moved[vi.v]; ok && !c.st.dead {
		if m.to.argument {
			c.reusedArgument(m, vi.v.Name, p)
			delete(c.st.moved, vi.v)
			return
		}
		if m.to.kind == moveFilter && ir.IsCloneable(vi.v.Type) {
			c.reusedFilter(vi.v.Name, m, p)
		} else if vi.v.Type.Kind() == ir.KAsync {
			c.errf(p, "%s ya no tiene valor: se movió %s (línea %d). Usa iref t para compartir la tarea", vi.v.Name, m.to.movedTo(), m.pos.Line)
		} else if containsOwnedYield(vi.v.Type) {
			c.errf(p, "%s ya no tiene valor: se movió %s (línea %d). Yield no se puede clonar; crea otro iterador", vi.v.Name, m.to.movedTo(), m.pos.Line)
		} else if containsUninit(vi.v.Type) {
			c.errf(p, "%s ya no tiene valor: se movió %s (línea %d). La reserva de mem.uninit no se puede clonar", vi.v.Name, m.to.movedTo(), m.pos.Line)
		} else if containsOwner(vi.v.Type) {
			c.errf(p, "%s ya no tiene valor: se movió %s (línea %d). El dueño de mem.create no se puede clonar", vi.v.Name, m.to.movedTo(), m.pos.Line)
		} else if ir.ContainsOwned(vi.v.Type, ir.IsAtomic) {
			c.errf(p, "%s ya no tiene valor: se movió %s (línea %d). Un atómico no se clona", vi.v.Name, m.to.movedTo(), m.pos.Line)
		} else {
			c.errf(p, "%s ya no tiene valor: se movió %s (línea %d). Usa clone %s si necesitas una copia", vi.v.Name, m.to.movedTo(), m.pos.Line, vi.v.Name)
		}
		delete(c.st.moved, vi.v)
	}
}

func (c *checker) reusedArgument(m movedAt, name string, p syntax.Pos) {
	for _, other := range m.alternatives {
		if other.to.argument {
			c.reusedArgument(other, name, p)
		}
	}
	c.errf(m.pos, "%s se entrega aquí y vuelve a usarse en la línea %d. Escribe clone %s", name, p.Line, name)
}

func requiresExplicitClone(t ir.Type) bool {
	return t == ir.CancelToken || ir.IsTime(t) || t.Kind() == ir.KPointer || t.Kind() == ir.KOwner || t.Kind() == ir.KUninit || t.Kind() == ir.KExclusive || ir.IsAtomic(t)
}

// consume: guardar o devolver una variable dueña la mueve (x := y mueve).
func (c *checker) consume(x ir.Expr, to transferPurpose, p syntax.Pos) ir.Expr {
	switch to.kind {
	case moveArgument, moveCallArgument, moveDisposeArgument, moveInvokeArgument:
		to.argument = true
	}
	return c.consumePart(x, to, p)
}

func (c *checker) consumePart(x ir.Expr, to transferPurpose, p syntax.Pos) ir.Expr {
	if len(c.cursorDeps(x)) > 0 {
		c.errf(p, "el iterador conserva un préstamo y no puede entregarlo a %s; consúmelo dentro de su scope", to.destination())
		return x
	}
	return c.consumeMemory(x, to, p)
}
func (c *checker) consumeValue(x ir.Expr, to transferPurpose, p syntax.Pos) ir.Expr {
	if result, ok := x.(*ir.ResultValue); ok {
		if result.X != nil {
			result.X = c.consumePart(result.X, to, p)
		}
		return result
	}
	if containsActive(x.Type()) && to.kind != moveDestructure {
		if m, ok := x.(*ir.ManualLock); ok && to.kind == moveReturn && c.fn.Name == "[lock]" {
			c.checkLockReturn(m, p)
			return x
		}
		c.errf(p, "no se puede demostrar la vida de ActiveLock en %s; usa activo, err := llaves.lock()", to.destination())
		return x
	}
	if containsKeys(x.Type()) && to.kind != moveAssignment && to.kind != moveCallArgument && to.kind != moveInvokeArgument {
		c.errf(p, "las llaves de lock no pueden salir de su ámbito en %s", to.destination())
		return x
	}
	if containsToken(x.Type()) {
		c.checkTokenTransfer(to, p)
		if to.kind == moveBlock || to.kind == moveReturn {
			return x
		}
	}
	if c.inLock() && ir.IsOwned(x.Type()) {
		if _, loans := c.viewOf(x); lockedPlace(x) || hasLockLoan(loans) {
			c.errf(p, "no se puede mover el valor prestado por lock; usa clone")
			return x
		}
	}
	if optionalLoanRoot(x) != nil {
		if to.isDispose() {
			c.errf(p, "no puedes soltar un resultado prestado; su dueño debe soltarlo")
			return x
		}
		return c.optionalLoanCopy(x, p)
	}
	if projection := ir.HandleProjection(x); projection != nil && ir.IsOwned(x.Type()) {
		c.errf(p, "no se puede mover el valor prestado de %s; usa clone", projectionName(projection))
		return x
	}
	if indirectPlace(x) && ir.IsOwned(x.Type()) {
		c.errf(p, "no se puede mover %s a través de una dirección; usa clone para copiarlo", x.Type())
		return x
	}
	fixed := ir.IsFixedArray(x.Type())
	strictValue := ir.ContainsCloned(x.Type(), requiresExplicitClone)
	if fixed || strictValue || ir.ContainsOwned(x.Type(), func(t ir.Type) bool { return t.Kind() == ir.KAsync }) {
		to.argument = false
	}
	if to.escapes() || to.kind == moveBlock && c.inLock() && x.Type().Kind() == ir.KFunction {
		c.escapeClosure(x, to.argument, p)
	}
	switch x := x.(type) {
	case *ir.UnionConvert:
		x.X = c.consumePart(x.X, to, p)
		return x
	case *ir.UnionValue:
		if x.X != nil {
			x.X = c.containerElement(x.X, to, p)
		}
		return x
	case *ir.InterfaceValue:
		if x.X.Type() == ir.LockType {
			c.errf(p, "no se puede demostrar la vida de las llaves en una interfaz propia; pásalas a un parámetro prestado")
			return x
		}
		x.X = c.consumePart(x.X, to, p)
		return x
	case *ir.Some:
		x.X = c.containerElement(x.X, to, p)
		return x
	case *ir.GroupValue:
		if x.Prepared {
			return x
		}
		x.Prepared = true
		for i, elem := range x.Elems {
			x.Elems[i] = c.consumePart(elem, to, p)
		}
		return x
	case *ir.TupleValue:
		if x.Prepared {
			return x
		}
		x.Prepared = true
		for i, elem := range x.Elems {
			x.Elems[i] = c.consumePart(elem, to, p)
		}
		return x
	}
	v, path := place(x)
	// Drop y un [clone] propio impiden derivar Copy en Rust. Repetir
	// el caso solo copia el discriminante, salvo la entrega a dispose.
	if en, ok := x.Type().(*ir.Enum); ok && !ir.IsCopy(en) && v != nil && !to.isDispose() {
		return &ir.Clone{X: x, CaseOnly: true}
	}
	field := structField(x)
	optional := field != nil && field.Field.Optional
	if x.Type() == ir.Invalid || ir.IsCopy(x.Type()) || (optional || to.kind == moveCoalesce) && copiesByValue(x.Type()) {
		return x
	}
	if unwrapped, ok := x.(*ir.Unwrap); ok && field == nil && ir.IsCopy(unwrapped.X.Type()) {
		return x
	}
	// Un movimiento no puede dejar un hueco en el almacenamiento del módulo.
	if v != nil && v.Global != nil {
		if !ir.IsCloneable(x.Type()) || to.isDispose() {
			c.errf(p, "no se puede mover %s desde una variable del módulo", x.Type())
			return x
		}
		return c.needClone(x, p, "la variable del módulo conserva el valor")
	}
	borrowed := v != nil && (v.Borrowed || v.Param && v.Mode != "*") || exclusiveResult(x) != nil || throughExclusive(x)
	if _, generic := x.Type().(*ir.TypeParam); generic || ir.HandleName(x.Type()) == "RefLock" {
		view, _ := c.viewOf(x)
		if (borrowed || view != nil) && !c.checkPortLoanMove(x.Type(), p) {
			return x
		}
	}
	// dispose toma la captura al salir; las demás entregas ven un préstamo.
	deferredView := c.deferViews[v] && !to.isDispose()
	if strictValue {
		view, _ := c.viewOf(x)
		if borrowed || indexed(x) || view != nil || v != nil && (v.IsView || deferredView) {
			if ir.ContainsExclusive(x.Type()) {
				c.errf(p, "no se puede mover %s desde un préstamo: contiene un préstamo exclusivo", x.Type())
				return x
			}
			if containsUninit(x.Type()) {
				c.errf(p, "no se puede mover la reserva de mem.uninit desde un préstamo o elemento de array")
				return x
			}
			if containsOwner(x.Type()) {
				c.errf(p, "no se puede mover el dueño de mem.create desde un préstamo o elemento de array")
				return x
			}
			if ir.ContainsOwned(x.Type(), ir.IsAtomic) {
				c.errf(p, "no se puede mover %s desde un préstamo o elemento de array; un atómico no se clona", x.Type())
				return x
			}
			c.errf(p, "no se puede mover %s desde un préstamo o elemento de array; usa clone para copiarlo", x.Type())
			return x
		}
	}
	if fixed {
		view, _ := c.viewOf(x)
		if borrowed || indexed(x) || view != nil || v != nil && (v.IsView || deferredView) {
			c.errf(p, "no se puede mover el array fijo desde un préstamo o elemento de array; usa clone para copiarlo")
			return x
		}
	}
	// Ni la llamada ni un alias de su resultado pueden extraer un valor
	// no clonable del entorno de una función que conserva la captura.
	if (v == nil || v.IsView) && !ir.IsCloneable(x.Type()) {
		if _, origins := c.viewOf(x); hasCaptureLoan(origins) {
			c.errf(p, "el resultado prestado no puede clonarse; conserva su origen hasta el último uso")
			return x
		}
	}
	if _, unwrap := x.(*ir.Unwrap); path != "" || unwrap {
		c.ownContainer(v)
	}
	if (borrowed || indexed(x) || deferredView || v != nil && v.IsView) && containsOwnedYield(x.Type()) {
		c.errf(p, "Yield no se puede clonar desde un préstamo; recibe el valor con * o usa su dueño directamente")
		return x
	}
	if tp, ok := x.Type().(*ir.TypeParam); ok && copiesByValue(tp) {
		return x
	}
	if c.rejectBorrowedMove(x, to, p) {
		return x
	}
	if to.argument && field != nil && (borrowed || optionalField(x)) {
		return c.needClone(x, p, "no se puede entregar el campo "+field.Field.Name+"; usa clone")
	}
	if view, _ := c.viewOf(x); view != nil || borrowed || deferredView || v != nil && v.IsView || optionalField(x) {
		if !ir.IsCloneable(x.Type()) {
			c.borrowedOwnershipError(x, p)
			return x
		}
		return c.needClone(x, p, to.destination()+" necesita un valor propio")
	}
	if v == nil {
		return x
	}
	if to.isDispose() && c.pendingDisposeUse(fieldPlace{v, path}) {
		c.errf(p, "%s tiene un defer pendiente; usa dispose() después de esa limpieza", v.Name)
		return x
	}
	if !to.isDispose() && len(c.deferred[v]) > 0 && c.deferDepth == 0 {
		return c.needClone(x, p, v.Name+" tiene un defer pendiente")
	}
	to.argument = to.argument && field == nil && ir.IsCloneable(x.Type()) && !c.memoryLent(v, path)
	if c.borrowedPath(v, path) || to.argument && c.hasReadLoan(v, path) {
		if to.argument {
			c.checkLoans(v, path, "", p)
		}
		return c.needClone(x, p, v.Name+" tiene un préstamo activo")
	}
	c.useRoot(&varInfo{v: v}, p)
	c.usePath(v, path, p)
	c.releaseReturnedViews(v, path)
	c.checkLoans(v, path, "*", p)
	c.capturePlace(x, "*")
	if path == "" {
		c.st.moved[v] = movedAt{pos: p, to: to}
		if !to.argument {
			c.invalidate(v)
		}
		for _, frame := range c.failureFrames {
			frame.moved[v] = c.st.moved[v]
		}
	} else {
		disposable, disposePath := disposableParent(x)
		if field != nil {
			field.Take = true
			field.NeedsSlot = disposable != nil || to.isDispose() && c.deferDepth != 0
		}
		if c.st.holes == nil {
			c.st.holes = map[*ir.Var]map[string]movedAt{}
		}
		if c.st.holes[v] == nil {
			c.st.holes[v] = map[string]movedAt{}
		}
		c.st.holes[v][path] = movedAt{pos: p, to: to, disposable: disposable, disposePath: disposePath}
		for _, frame := range c.failureFrames {
			if frame.holes[v] == nil {
				frame.holes[v] = map[string]movedAt{}
			}
			frame.holes[v][path] = c.st.holes[v][path]
		}
	}
	return x
}
func (c *checker) usePlace(x ir.Expr, p syntax.Pos) {
	if v := root(x); v != nil {
		c.useRoot(&varInfo{v: v}, p)
	}
}
func (c *checker) checkCleanupReplacement(move movedAt, path string) {
	if move.disposable != nil && (path == "" || path == move.disposePath || strings.HasPrefix(move.disposePath, path+".")) {
		c.checkCleanupMove(move)
		return
	}
	for _, alt := range move.alternatives {
		c.checkCleanupReplacement(alt, path)
	}
}
