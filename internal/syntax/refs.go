package syntax

type LockExpr struct {
	Pos   Pos
	Label string
	X     Expr
	Type  *TypeExpr
	Body  *Block
}

func (s *LockExpr) ExprPos() Pos { return s.Pos }
