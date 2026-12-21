package syntax

type LockExpr struct {
	Pos     Pos
	Label   string
	X       Expr
	Options Expr
	As      *LockBindings
	Active  *Token
	Type    *TypeExpr
	Body    *Block
}

func (s *LockExpr) ExprPos() Pos { return s.Pos }

// Análisis de lock y bindings asociados.

func (ps *parser) callArgument(fun Expr) Expr {
	if sel, ok := fun.(*Selector); ok && sel.Associated && sel.Name == "keys" {
		if name, ok := ExprPath(sel.X); ok && (name == "Lock" || name == "zr.Lock") {
			return ps.readExpr(lockTupleElem)
		}
	}
	return ps.expr()
}

func (ps *parser) lockHeader() (Expr, Expr) {
	if !ps.at(LPAREN) {
		old := ps.noStructLit
		ps.noStructLit = true
		defer func() { ps.noStructLit = old }()
		return ps.readExpr(bareLockTarget), nil
	}
	x := ps.parenExpr(true).X
	if tuple, ok := lockUnparen(x).(*TupleExpr); ok && len(tuple.Elems) == 2 {
		dest, options := tuple.Elems[0], tuple.Elems[1]
		_, misplaced := lockUnparen(dest).(*GroupLit)
		if _, group := lockUnparen(options).(*GroupLit); group && !misplaced {
			return dest, options
		}
	}
	return x, nil
}

func lockUnparen(x Expr) Expr {
	for {
		p, ok := x.(*Paren)
		if !ok {
			return x
		}
		x = p.X
	}
}

func (ps *parser) looksLockBindings() bool {
	if !ps.at(AS) || ps.peek(1) != LBRACE {
		return false
	}
	i := 2
	for ps.peek(i) == NEWLINE {
		i++
	}
	if ps.peek(i) != IDENT {
		return false
	}
	for ps.peek(i) == IDENT || ps.peek(i) == COMMA || ps.peek(i) == NEWLINE {
		i++
	}
	return ps.peek(i) == RBRACE
}

func (ps *parser) lockBindings() *LockBindings {
	x := &LockBindings{Pos: ps.expect(AS).Pos}
	ps.expect(LBRACE)
	ps.skipNewlines()
	for !ps.at(RBRACE) {
		x.Names = append(x.Names, ps.expect(IDENT))
		ps.skipNewlines()
		if !ps.at(RBRACE) {
			ps.expect(COMMA)
			ps.skipNewlines()
		}
	}
	ps.expect(RBRACE)
	return x
}

func (ps *parser) lockDestructure(target Expr) *LockDestructure {
	x := &LockDestructure{Pos: ps.expect(COLON).Pos, X: target}
	ps.expect(LBRACE)
	ps.skipNewlines()
	for !ps.at(RBRACE) {
		field := ps.expect(IDENT)
		name := field
		if ps.at(COLON) {
			ps.next()
			name = ps.expect(IDENT)
		}
		x.Fields = append(x.Fields, LockField{Field: field, Name: name})
		ps.skipNewlines()
		if !ps.at(RBRACE) {
			ps.expect(COMMA)
			ps.skipNewlines()
		}
	}
	ps.expect(RBRACE)
	return x
}
