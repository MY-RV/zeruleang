package syntax

type LockExpr struct {
	Pos     Pos
	Label   string
	X       Expr
	Options Expr
	As      *LockBindings
	Type    *TypeExpr
	Body    *Block
}

func (s *LockExpr) ExprPos() Pos { return s.Pos }
