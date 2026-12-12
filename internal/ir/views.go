package ir

type SourcePos struct {
	Line, Col int
}

// BorrowResult identifies the inputs borrowed by a returned view or iterator.
// -1 is the receiver; other indices address Params. Static has no dependency.
type BorrowResult struct {
	Sources         []int
	Static, Mutable bool
	Mixed           bool            // el resultado puede tener dueño o ser una vista
	Fields          []*BorrowResult // espacios: nil en los campos propios
}

// ViewValue preserves a borrowed value through an otherwise owning IR context.
type ViewValue struct {
	X     Expr
	Mixed bool
}

func (v *ViewValue) Type() Type { return v.X.Type() }

// ViewBlock carries the storage and provenance of its labelled returns.
type ViewBlock struct {
	X      Expr
	Result *BorrowResult
}

func (b *ViewBlock) Type() Type { return b.X.Type() }

// SignatureBorrow is the provenance available when a signature has no body.
// An owned branch permits an implementation to materialize the view itself.
func SignatureBorrow(receiver *Var, params []*Var) *BorrowResult {
	var sources []int
	if receiver != nil && receiver.Mode != "*" {
		sources = append(sources, -1)
	}
	for i, p := range params {
		if p.Mode != "*" && (IsOwned(p.Type) || p.Type.Kind() == KStruct || p.Generic) {
			sources = append(sources, i)
		}
	}
	if len(sources) != 1 {
		return nil
	}
	return &BorrowResult{Sources: sources, Mixed: true}
}

// GroupViews materializes just the fields whose origins cannot survive this use.
type GroupViews struct {
	Call   *Call
	Result *BorrowResult
}

func (g *GroupViews) Type() Type { return g.Call.Type() }
