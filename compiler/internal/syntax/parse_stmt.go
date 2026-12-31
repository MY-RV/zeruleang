package syntax

// Bloques, sentencias y constructos de control.

func (ps *parser) block() *Block {
	b := &Block{Pos: ps.expect(LBRACE).Pos}
	for {
		ps.skipNewlines()
		if ps.at(RBRACE) || ps.at(EOF) {
			break
		}
		if ps.atAttr() {
			ps.misplacedAttrs = append(ps.misplacedAttrs, ps.attrs()...)
			continue
		}
		start := ps.p
		ps.guard(func() {
			s := ps.stmt()
			b.Stmts = append(b.Stmts, s)
			if !ps.at(NEWLINE) && !ps.at(RBRACE) {
				t := ps.tok()
				ps.fail(t.Pos, "expected end of line, found %s", describe(t))
			}
		})
		if ps.p == start {
			ps.next()
		}
	}
	if ps.at(EOF) {
		b.End = ps.tok().Pos
		*ps.errs = append(*ps.errs, Error{Pos: b.End, Msg: "expected '}', found end of file"})
		return b
	}
	b.End = ps.expect(RBRACE).Pos
	b.Rescue = ps.rescue()
	return b
}

func (ps *parser) stmt() Stmt {
	t := ps.tok()
	if (ps.at(LPAREN) || ps.at(IDENT) && ps.peek(1) == COMMA) && ps.looksTupleDestructure() {
		m := &MultiStmt{Pos: t.Pos}
		for {
			m.Patterns = append(m.Patterns, ps.tuplePattern())
			if !ps.at(COMMA) {
				break
			}
			ps.next()
		}
		if len(m.Patterns) == 1 && len(m.Patterns[0].Elems) != 0 {
			m.Patterns = m.Patterns[0].Elems
		}
		m.Define = ps.at(DEFINE)
		if m.Define {
			ps.next()
		} else {
			ps.expect(ASSIGN)
		}
		m.Value = ps.expr()
		flat := true
		for _, p := range m.Patterns {
			flat = flat && len(p.Elems) == 0
		}
		if flat {
			for _, p := range m.Patterns {
				m.Names = append(m.Names, p.Name)
			}
			m.Patterns = nil
		}
		return m
	}
	switch t.Kind {
	case MATCH:
		return ps.switchExpr()
	case IF:
		return flowStatement(ps.ifStmt())
	case FOR:
		return flowStatement(ps.forStmt())
	case YIELD:
		ps.next()
		return &YieldStmt{Pos: t.Pos, Value: ps.expr()}
	case RETURN:
		ps.next()
		r := &ReturnStmt{Pos: t.Pos, Label: t.Label, Function: t.HasLabel && t.Label == ""}
		if !ps.at(NEWLINE) && !ps.at(RBRACE) {
			r.Value = ps.expr()
			if b, ok := r.Value.(*BraceValue); ok {
				b.Loose = true
			}
			if ps.at(COMMA) {
				tup := &TupleExpr{Pos: r.Value.ExprPos(), Elems: []Expr{r.Value}}
				for ps.at(COMMA) {
					ps.next()
					tup.Elems = append(tup.Elems, ps.expr())
				}
				r.Value = tup
			}
		}
		return r
	case BREAK, CONTINUE:
		ps.next()
		s := &BranchStmt{Pos: t.Pos, Tok: t.Kind, Label: t.Label}
		if ps.at(HASH) {
			ps.next()
			s.Label = ps.expect(IDENT).Text
		}
		return s
	case DEFER:
		ps.next()
		s := &DeferStmt{Pos: t.Pos, Label: t.Label, Function: t.HasLabel && t.Label == ""}
		if ps.at(IDENT) {
			call, ok := ps.postfix(ps.primary()).(*Call)
			if !ok {
				ps.fail(t.Pos, "defer needs a block or a call")
			}
			// Una llamada diferida es un bloque, incluso para el análisis de capturas.
			s.Direct = true
			s.Body = &Block{Pos: t.Pos, End: call.Pos, Rescue: ps.rescue(), Stmts: []Stmt{&ExprStmt{Pos: call.Pos, X: call}}}
		} else {
			ps.noBehaviorArrow("defer")
			s.Body = ps.branchBlock()
		}
		return s
	case HASH:
		ps.next()
		name := ps.expect(IDENT).Text
		b := ps.block()
		b.Label = name
		return b
	case LBRACE:
		if ps.groupDestructure() {
			m := &MultiStmt{Pos: t.Pos, Group: true}
			ps.next()
			ps.skipNewlines()
			for !ps.at(RBRACE) {
				m.Names = append(m.Names, ps.expect(IDENT))
				if ps.at(COMMA) {
					ps.next()
					ps.skipNewlines()
				} else {
					break
				}
			}
			ps.expect(RBRACE)
			if ps.at(DEFINE) {
				m.Define = true
				ps.next()
			} else {
				ps.expect(ASSIGN)
			}
			m.Value = ps.expr()
			return m
		}
		return ps.block()
	case IDENT:
		if t.Text == "switch" && ps.tokIsLegacySwitchHeader() {
			ps.legacySwitchAt(t.Pos)
		}
		switch {
		case ps.peek(1) == NOT && (ps.peek(2) == DEFINE || ps.peek(2) == COLON):
			return ps.decl()
		case ps.peek(1) == DEFINE || (ps.peek(1) == COLON && !(ps.peek(2) == IDENT && ps.peek(3) == LPAREN)):
			return ps.decl()
		case ps.peek(1) == COMMA:
			m := &MultiStmt{Pos: t.Pos}
			m.Names = append(m.Names, ps.next())
			for ps.at(COMMA) {
				ps.next()
				if ps.at(LPAREN) {
					ps.fail(ps.tok().Pos, "missing `:=` or `=` and the value to destructure")
				}
				m.Names = append(m.Names, ps.expect(IDENT))
			}
			if ps.at(DEFINE) {
				m.Define = true
				ps.next()
			} else {
				ps.expect(ASSIGN)
			}
			m.Value = ps.expr()
			return m
		}
	}
	x := ps.expr()
	switch ps.tok().Kind {
	case ASSIGN, ADD_ASSIGN, SUB_ASSIGN, MUL_ASSIGN, QUO_ASSIGN, REM_ASSIGN, AND_ASSIGN, OR_ASSIGN, XOR_ASSIGN, SHL_ASSIGN, SHR_ASSIGN:
		op := ps.next()
		return &AssignStmt{Pos: op.Pos, Target: x, Op: op.Kind, Value: ps.expr()}
	}
	return &ExprStmt{Pos: t.Pos, X: x}
}

func (ps *parser) decl() *DeclStmt {
	name := ps.next()
	d := &DeclStmt{Pos: name.Pos, Name: name.Text}
	if ps.at(NOT) {
		ps.next()
		d.Fixed = true
	}
	if ps.at(COLON) {
		ps.next()
		d.Type = ps.typeExpr()
		if !ps.at(ASSIGN) {
			return d
		}
		ps.next()
	} else {
		ps.expect(DEFINE)
	}
	d.Value = ps.expr()
	if b, ok := d.Value.(*BraceValue); ok {
		b.Loose = true
	}
	return d
}

func (ps *parser) ifStmt() *IfStmt {
	t := ps.next()
	s := &IfStmt{Pos: t.Pos, Label: t.Label}
	s.Cond = ps.headExpr()
	s.Type = ps.blockType()
	s.Then = ps.flowBody()
	switch {
	case ps.afterNewlines(ELIF):
		ps.skipNewlines()
		other := ps.ifStmt() // elif se lee como if
		s.Else = other
		s.Rescue, other.Rescue = other.Rescue, nil
	case ps.afterNewlines(ELSE):
		ps.skipNewlines()
		tag := ps.next().Label
		if ps.at(IF) {
			ps.fail(ps.tok().Pos, "Zerulean uses 'elif' in place of 'else if'")
		}
		b := ps.flowBody()
		b.Label = tag
		s.Else = b
	}
	if s.Rescue == nil {
		s.Rescue = ps.rescue()
	}
	if s.Then.Rescue != nil && s.Else == nil {
		s.Rescue = s.Then.Rescue
		s.Then.Rescue = nil
	}
	if b, ok := s.Else.(*Block); ok && b.Rescue != nil {
		s.Rescue = b.Rescue
		b.Rescue = nil
	}
	return s
}

func (ps *parser) forStmt() *ForStmt {
	t := ps.next()
	s := &ForStmt{Pos: t.Pos, Label: t.Label}
	if ps.at(HASH) {
		ps.next()
		s.Label = ps.expect(IDENT).Text
	}
	// La profundidad de in distingue for (a, b) in xs de for (a, i in xs).
	end, depth := ps.patternEnd()
	paren := ps.at(LPAREN) && (ps.peek(1) == RPAREN || end == IN && depth == 1)
	if paren {
		ps.next()
	}
	switch {
	case ps.at(LBRACE) || ps.at(RPAREN) || ps.at(ARROW) || ps.at(COLON) || ps.at(CHECKED) || ps.at(IF) || ps.at(FOR) || ps.at(ASYNC) || ps.at(FIBER) || ps.at(THREAD):
		s.Kind = ForInfinite
	case end == IN:
		s.Kind = ForIn
		s.Value = ps.tuplePattern()
		if ps.at(COMMA) {
			ps.next()
			s.Key = ps.expect(IDENT)
		}
		ps.expect(IN)
		s.Iter = ps.headExpr()
	default:
		s.Kind = ForCond
		s.Cond = ps.headExpr()
	}
	if paren {
		ps.expect(RPAREN)
	}
	s.Type = ps.blockType()
	s.Body = ps.flowBody()
	return s
}

func (ps *parser) switchExpr() *SwitchExpr {
	t := ps.expect(MATCH)
	x := &SwitchExpr{Pos: t.Pos, Label: t.Label}
	x.Subject = ps.headExpr()
	x.Type = ps.blockType()
	ps.expect(LBRACE)
	ps.skipNewlines()
	oldLit, oldMiddle := ps.noStructLit, ps.ternaryMiddle
	ps.noStructLit, ps.ternaryMiddle = false, false
	defer func() { ps.noStructLit, ps.ternaryMiddle = oldLit, oldMiddle }()
	for !ps.at(RBRACE) && !ps.at(EOF) {
		b := &SwitchBranch{Pos: ps.tok().Pos}
		if ps.at(ELSE) {
			ps.next()
			b.Else = true
		} else {
			if ps.typedNameBefore(ARROW) {
				*ps.errs = append(*ps.errs, Error{Pos: b.Pos, Msg: "type branch keeps the value's name; remove the name and colon"})
				ps.next()
				ps.next()
			}
			b.Keys = append(b.Keys, ps.switchKey())
			for ps.at(COMMA) {
				ps.next()
				ps.skipNewlines()
				b.Keys = append(b.Keys, ps.switchKey())
			}
		}
		ps.expect(ARROW)
		if ps.at(LBRACE) {
			b.Body = ps.block()
		} else {
			b.Value = ps.expr()
		}
		x.Branches = append(x.Branches, b)
		if ps.at(COMMA) {
			ps.next()
		} else if !ps.at(NEWLINE) && !ps.at(RBRACE) {
			ps.fail(ps.tok().Pos, "separate branches with a newline or ;")
		}
		ps.skipNewlines()
	}
	ps.expect(RBRACE)
	x.Rescue = ps.rescue()
	return x
}

func (ps *parser) rescue() *Rescue {
	if !ps.afterNewlines(RESCUE) {
		return nil
	}
	ps.skipNewlines()
	t := ps.next()
	name := "_"
	if ps.at(LPAREN) {
		ps.next()
		name = ps.expect(IDENT).Text
		ps.expect(RPAREN)
	}
	return &Rescue{Pos: t.Pos, Name: name, Body: ps.branchBlock()}
}
func (ps *parser) behaviorOptions() Expr {
	ps.expect(LPAREN)
	var options Expr
	if ps.at(LBRACE) {
		options = ps.groupLit()
	} else {
		options = ps.expr()
	}
	ps.expect(RPAREN)
	return options
}

func (ps *parser) bodyExpr() Expr {
	x := ps.expr()
	if ps.at(COMMA) {
		t := &TupleExpr{Pos: x.ExprPos(), Elems: []Expr{x}}
		for ps.at(COMMA) {
			ps.next()
			t.Elems = append(t.Elems, ps.expr())
		}
		x = t
	}
	return x
}

// noBehaviorArrow: los bloques de comportamiento (async, fiber, thread, defer, lock, checked) no llevan
// `=> expr`: su body es un bloque `{ … }` o una composición.
func (ps *parser) noBehaviorArrow(word string) {
	if ps.at(ARROW) {
		ps.fail(ps.tok().Pos, "%s does not take =>; write %s f(…) or %s { … }", word, word, word)
	}
}

// Flow headers compose with other headers, but direct calls need explicit syntax.
func (ps *parser) flowBody() *Block {
	switch ps.tok().Kind {
	case LBRACE, ARROW, IF, FOR, MATCH, ASYNC, FIBER, THREAD, CHECKED, UNSAFE, LOCK, DEFER:
		return ps.branchBlock()
	}
	pos := ps.tok().Pos
	ps.postfix(ps.primary())
	last := ps.toks[ps.p-1]
	end := last.Pos
	end.Col += max(1, len(last.Text)+len(last.Suffix))
	call := expressionSpan{pos, end}.text(ps.source)
	if last.Kind == STRING || last.Kind == RUNE {
		raw := expressionSpan{pos, ps.tok().Pos}.text(ps.source)
		if len(raw) > 0 {
			if close := quotedEnd(raw, 0); close >= 0 {
				call = raw[:close+1]
			}
		}
	}
	ps.fail(pos, "expected a block; use { %s } or => %s", call, call)
	return nil
}

func (ps *parser) branchBlock() *Block {
	if ps.at(LBRACE) {
		return ps.block()
	}
	if ps.at(ARROW) {
		ps.next()
		if ps.at(LBRACE) {
			return ps.block()
		}
		x := ps.bodyExpr()
		b := &Block{Arrow: true, Pos: x.ExprPos(), End: x.ExprPos(), Stmts: []Stmt{&ReturnStmt{Pos: x.ExprPos(), Value: x}}}
		b.Rescue = ps.rescue()
		return b
	}
	t := ps.tok()
	var st Stmt
	switch t.Kind {
	case IF:
		st = ps.ifStmt()
	case FOR:
		st = ps.forStmt()
	case MATCH:
		st = ps.switchExpr()
	case DEFER, LOCK:
		st = ps.stmt()
	default:
		x := ps.postfix(ps.primary())
		switch x.(type) {
		case *Call, *CheckedExpr, *UnsafeExpr, *TaskExpr, *BlockExpr:
		default:
			ps.fail(t.Pos, "body needs a block, a call, or => expression")
		}
		if _, ok := x.(*Call); ok {
			if rescue := ps.rescue(); rescue != nil {
				x = &BlockExpr{Pos: t.Pos, Body: &Block{Pos: t.Pos, End: t.Pos, Rescue: rescue, Stmts: []Stmt{&ReturnStmt{Pos: t.Pos, Value: x}}}}
			}
		}
		st = &ReturnStmt{Pos: t.Pos, Value: x, Composed: true}
	}
	return &Block{Pos: t.Pos, End: t.Pos, Stmts: []Stmt{st}}
}

func (ps *parser) looksTupleDestructure() bool {
	end, depth := ps.patternEnd()
	return depth == 0 && (end == DEFINE || end == ASSIGN)
}

func (ps *parser) patternEnd() (Kind, int) {
	depth := 0
	for i := ps.p; i < len(ps.toks); i++ {
		switch k := ps.toks[i].Kind; k {
		case LPAREN:
			depth++
		case RPAREN:
			if depth == 0 {
				return k, depth
			}
			depth--
		case IDENT, COMMA:
		default:
			return k, depth
		}
	}
	return EOF, depth
}

func (ps *parser) tuplePattern() *TuplePattern {
	p := &TuplePattern{}
	if !ps.at(LPAREN) {
		p.Name = ps.expect(IDENT)
		return p
	}
	ps.next()
	for {
		p.Elems = append(p.Elems, ps.tuplePattern())
		if !ps.at(COMMA) {
			break
		}
		ps.next()
	}
	ps.expect(RPAREN)
	return p
}
