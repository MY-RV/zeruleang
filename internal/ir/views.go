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
