package check

import (
	"slices"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// Mover el dueño de una tarea ordinaria conserva la identidad de su entrega.
type taskReceipt struct {
	origin ir.Expr
	place  fieldPlace
}

func (s *flowState) mergeTaskReceipts(other *flowState) {
	for location, receipts := range other.taskReceipts {
		if s.taskReceipts == nil {
			s.taskReceipts = map[fieldPlace][]taskReceipt{}
		}
		if _, exists := s.taskReceipts[location]; !exists {
			s.taskReceipts[location] = slices.Clone(receipts)
			continue
		}
		for _, receipt := range receipts {
			if !slices.Contains(s.taskReceipts[location], receipt) {
				s.taskReceipts[location] = append(s.taskReceipts[location], receipt)
			}
		}
	}
	for receipt := range other.waitedReceipts {
		if s.waitedReceipts == nil {
			s.waitedReceipts = map[taskReceipt]bool{}
		}
		s.waitedReceipts[receipt] = true
	}
}

func taskReceiptElement(t ir.Type) ir.Type {
	switch t := t.(type) {
	case *ir.Async:
		return t.Elem
	case *ir.Array:
		if task, ok := t.Elem.(*ir.Async); ok {
			return task.Elem
		}
	}
	return nil
}

// A returned facade observes the same task as its source. A mixed result
// can also contain a task launched by the callee.
func borrowedTaskInputs(x ir.Expr) (inputs []ir.Expr, mayOwn bool) {
	var b *ir.BorrowResult
	var receiver ir.Expr
	var args []ir.Expr
	switch x := x.(type) {
	case *ir.Call:
		b, receiver, args = x.Func.ReturnBorrow, x.Receiver, x.Args
	case *ir.Invoke:
		b, args = x.T.ReturnBorrow, x.Args
	}
	if b == nil || x.Type().Kind() != ir.KAsync {
		return nil, true
	}
	mayOwn = b.Mixed
	for _, source := range b.Sources {
		input := receiver
		if source >= 0 && source < len(args) {
			input = args[source]
		}
		if input != nil && input.Type() == x.Type() {
			inputs = append(inputs, input)
		} else {
			// The task may be a field of this input.
			mayOwn = true
		}
	}
	return inputs, mayOwn
}

func (s *flowState) receipts(x ir.Expr) []taskReceipt {
	switch x := x.(type) {
	case *ir.Call, *ir.Invoke:
		if inputs, own := borrowedTaskInputs(x); len(inputs) != 0 {
			var out []taskReceipt
			for _, input := range inputs {
				out = append(out, s.receipts(input)...)
			}
			if own {
				out = append(out, taskReceipt{origin: x})
			}
			return out
		}
	case *ir.ViewValue:
		return s.receipts(x.X)
	case *ir.Clone:
		return s.receipts(x.X)
	case *ir.Transfer:
		return s.receipts(x.X)
	case *ir.Cond:
		out := slices.Clone(s.receipts(x.A))
		for _, receipt := range s.receipts(x.B) {
			if !slices.Contains(out, receipt) {
				out = append(out, receipt)
			}
		}
		return out
	case *ir.ArrayLit:
		var out []taskReceipt
		for _, elem := range x.Elems {
			out = append(out, s.receipts(elem)...)
		}
		return out
	}
	if x != nil && taskReceiptElement(x.Type()) != nil {
		if location := receiptPlace(x); location.v != nil {
			if receipts, exists := s.taskReceipts[location]; exists {
				return receipts
			}
			receipts := []taskReceipt{{place: location}}
			if s.taskReceipts == nil {
				s.taskReceipts = map[fieldPlace][]taskReceipt{}
			}
			s.taskReceipts[location] = receipts
			return receipts
		}
		return []taskReceipt{{origin: x}}
	}
	return nil
}

func receiptPlace(x ir.Expr) fieldPlace {
	switch x.(type) {
	case *ir.VarRef, *ir.FieldRef, *ir.Unwrap:
		if v, path := place(x); v != nil && !strings.Contains(path, "[]") {
			return fieldPlace{v, path}
		}
	}
	return fieldPlace{}
}

func receiptField(x ir.Expr, field *ir.Field) ir.Expr {
	switch x := x.(type) {
	case *ir.Clone:
		return receiptField(x.X, field)
	case *ir.Transfer:
		return receiptField(x.X, field)
	case *ir.StructLit:
		for _, f := range x.Fields {
			if field.Name == f.Field.Name {
				return f.Value
			}
		}
	}
	return &ir.FieldRef{X: x, Field: field}
}

func (s *flowState) bindTaskReceipts(target, value ir.Expr) {
	_, structType := target.Type().(*ir.Struct)
	if !structType && taskReceiptElement(target.Type()) == nil {
		return
	}
	location := receiptPlace(target)
	if location.v == nil || value == nil {
		return
	}
	var bindings map[fieldPlace][]taskReceipt
	seen := map[*ir.Struct]bool{}
	var bind func(fieldPlace, ir.Type, ir.Expr)
	bind = func(to fieldPlace, t ir.Type, from ir.Expr) {
		if taskReceiptElement(t) != nil {
			if bindings == nil {
				bindings = map[fieldPlace][]taskReceipt{}
			}
			bindings[to] = s.receipts(from)
			return
		}
		if st, ok := t.(*ir.Struct); ok && !ir.IsHandleType(st) && !seen[st] {
			seen[st] = true
			defer delete(seen, st)
			for _, field := range st.Fields {
				path := field.Name
				if to.path != "" {
					path = to.path + "." + path
				}
				bind(fieldPlace{to.v, path}, field.Type, receiptField(from, field))
			}
		}
	}
	bind(location, target.Type(), value)
	if len(bindings) > 0 {
		if s.taskReceipts == nil {
			s.taskReceipts = map[fieldPlace][]taskReceipt{}
		}
		for place, receipts := range bindings {
			s.taskReceipts[place] = receipts
		}
	}
}

func (c *checker) forgetTaskReceipts(x ir.Expr) {
	location := receiptPlace(x)
	if location.v == nil {
		return
	}
	for _, st := range append([]*flowState{c.st}, c.failureFrames...) {
		for p := range st.taskReceipts {
			if p.v == location.v && (location.path == "" || p.path == location.path || strings.HasPrefix(p.path, location.path+".")) {
				st.taskReceipts[p] = nil
			}
		}
	}
}

func (c *checker) observeSingleResultTask(x ir.Expr, pos syntax.Pos, consumes bool) {
	for _, receipt := range c.pendingTaskReceipts(x, pos) {
		c.recordTaskWait(receipt, consumes)
	}
}

// Envolver la tarea tampoco puede recuperar un resultado ya retirado.
// La mera construcción de la manija no cuenta como una espera.
func (c *checker) pendingTaskReceipts(x ir.Expr, pos syntax.Pos) []taskReceipt {
	receipts := c.st.receipts(x)
	for _, receipt := range receipts {
		if c.st.delivered(receipt) {
			c.errf(pos, "el resultado de la tarea ya se entregó; usa el valor de la primera espera")
			break
		}
	}
	return receipts
}

func (c *checker) recordTaskWait(receipt taskReceipt, consumes bool) {
	if c.taskReceiptWaits != nil {
		c.taskReceiptWaits[receipt] = c.taskReceiptWaits[receipt] || consumes
	}
	if !consumes {
		return
	}
	for _, st := range append([]*flowState{c.st}, c.failureFrames...) {
		st.markDelivered(receipt)
	}
}

func (s *flowState) markDelivered(receipt taskReceipt) {
	if s.waitedReceipts == nil {
		s.waitedReceipts = map[taskReceipt]bool{}
	}
	s.waitedReceipts[receipt] = true
}

func (c *checker) observeTaskArgument(x ir.Expr, pos syntax.Pos, consumes bool) {
	if elem := taskReceiptElement(x.Type()); elem != nil && !c.st.dead {
		if !ir.RepeatableTaskResult(elem) {
			c.observeSingleResultTask(x, pos, consumes)
		} else {
			for _, receipt := range c.st.receipts(x) {
				c.recordTaskWait(receipt, false)
			}
		}
	}
}

func (c *checker) finishTaskParams(fn *ir.Func) {
	for i, param := range fn.Params {
		// Una entrada false observa la tarea, pero puede dejar su resultado pendiente.
		consumes, waits := c.taskReceiptWaits[taskReceipt{place: fieldPlace{v: param}}]
		previouslyConsumes, previouslyWaits := c.waitedTaskParams[fn][i]
		if !waits || previouslyWaits && (!consumes || previouslyConsumes) {
			continue
		}
		if c.waitedTaskParams[fn] == nil {
			c.waitedTaskParams[fn] = map[int]bool{}
		}
		c.waitedTaskParams[fn][i] = consumes
		c.taskEffectsChanged = true
	}
}

func (c *checker) taskParams(fn *ir.Func) map[int]bool {
	for fn.Origin != nil {
		fn = fn.Origin
	}
	return c.waitedTaskParams[fn]
}

func (c *checker) sharedResult(elem ir.Type) ir.Type {
	if elem == ir.Void {
		return ir.Void
	}
	return ir.Instantiate(c.namedStruct("IRef"), []ir.Type{elem})
}

// La espera por la vista atiende la tarea sin gastar una entrega. Propaga
// ese efecto al parámetro para que el llamador sepa que alguien la espera.
func (c *checker) observeSharedTask(x ir.Expr) {
	if v := root(x); v != nil && !c.st.dead {
		c.recordTaskWait(taskReceipt{place: fieldPlace{v: v}}, false)
	}
}
