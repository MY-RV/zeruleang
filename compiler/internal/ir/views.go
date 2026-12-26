package ir

import "slices"

type SourcePos struct {
	Line, Col int
}

// BorrowResult identifies the inputs borrowed by a returned view or iterator.
// -1 is the receiver; other indices address Params. Static has no dependency.
type BorrowResult struct {
	SystemMemory    bool // préstamo sin despacho indirecto de SystemMem
	Sources         []int
	Static, Mutable bool
	Capture         bool            // el préstamo depende del entorno de un callback
	Mixed           bool            // el resultado puede tener dueño o ser una vista
	Fields          []*BorrowResult // espacios: nil en los campos propios
}

// ViewValue preserves a borrowed value through an otherwise owning IR context.
type ViewValue struct {
	InContainer bool // conservar como vista incluso al construir el contenedor
	X           Expr
	Mixed       bool
}

func (v *ViewValue) Type() Type { return v.X.Type() }

// ViewBlock carries the storage and provenance of its labelled returns.
type ViewBlock struct {
	X      Expr
	Result *BorrowResult
}

func (b *ViewBlock) Type() Type { return b.X.Type() }

// SignatureBorrow identifies the input a bodyless signature can borrow from.
// Without a borrowed receiver, zero sources give an owned result and multiple
// sources require an owned result at the implementation.
func SignatureBorrow(receiver *Var, params []*Var) (borrow *BorrowResult, ambiguous bool) {
	if receiver != nil && receiver.Mode != "*" {
		return &BorrowResult{Sources: []int{-1}, Mixed: true}, false
	}
	source := -1
	for i, p := range params {
		if !BorrowedInput(p) {
			continue
		}
		if source >= 0 {
			return nil, true
		}
		source = i
	}
	if source < 0 {
		return nil, false
	}
	return &BorrowResult{Sources: []int{source}, Mixed: true}, false
}

func BorrowedInput(p *Var) bool {
	return p.Mode == "&" || p.Mode != "*" && (p.Generic || p.Type.Kind() == KStruct || p.Type.Kind() != KEnum && IsOwned(p.Type))
}

// ForSignature keeps only the concrete borrows that the declared signature can
// expose. For example, a method cannot tie a borrow from an argument to self.
func (b *BorrowResult) ForSignature(want *BorrowResult) *BorrowResult {
	if b == nil || want == nil {
		return nil
	}
	if b.Fields != nil {
		fields := slices.Clone(b.Fields)
		changed := false
		for i, field := range b.Fields {
			fields[i] = field.ForSignature(want.Fields[i])
			changed = changed || fields[i] != field
		}
		if changed {
			result := *b
			result.Fields = fields
			return &result
		}
	} else {
		for _, source := range b.Sources {
			if !slices.Contains(want.Sources, source) {
				return nil
			}
		}
	}
	return b
}

// GroupViews materializes just the fields whose origins cannot survive this use.
type GroupViews struct {
	Call   *Call
	Result *BorrowResult
}

func (g *GroupViews) Type() Type { return g.Call.Type() }
