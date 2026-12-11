package ir

type SourcePos struct {
	Line, Col int
}

// BorrowResult identifies the inputs borrowed by a returned view or iterator.
// -1 is the receiver; other indices address Params. Static has no dependency.
type BorrowResult struct {
	Sources         []int
	Static, Mutable bool
}

// ViewValue preserves a borrowed value through an otherwise owning IR context.
type ViewValue struct{ X Expr }

func (v *ViewValue) Type() Type { return v.X.Type() }
