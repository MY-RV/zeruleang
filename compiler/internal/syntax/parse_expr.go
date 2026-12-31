package syntax

import (
	"math/big"
	"strings"
)

// Expresiones, literales y flechas.

// ---- expresiones ----

type exprMode uint8

const (
	ordinaryExpr exprMode = iota
	lockTupleElem
	bareLockTarget
)

func (ps *parser) expr() Expr { return ps.readExpr(ordinaryExpr) }

func (ps *parser) readExpr(mode exprMode) Expr {
	old := ps.exprMode
	ps.exprMode = mode
	defer func() { ps.exprMode = old }()
	x := ps.ternary()
	if mode != ordinaryExpr && ps.at(COLON) && ps.peek(1) == LBRACE {
		return ps.lockDestructure(x)
	}
	return x
}

func (ps *parser) ternary() Expr {
	c := ps.binary(1)
	for ps.at(COALESCE) {
		t := ps.next()
		c = &Binary{Pos: t.Pos, Op: t.Kind, X: c, Y: ps.binary(1)}
	}
	if ps.at(QUESTION) {
		q := ps.next()
		old := ps.ternaryMiddle
		ps.ternaryMiddle = true
		a := ps.ternary()
		ps.ternaryMiddle = old
		ps.expect(COLON)
		b := ps.ternary()
		return &Ternary{Pos: q.Pos, Cond: c, A: a, B: b}
	}
	return c
}

func precOf(k Kind) int {
	switch k {
	case RANGE, RANGE_INCL:
		return 1
	case LOR:
		return 2
	case LAND:
		return 3
	case EQL, IDENTICAL, NEQ, LSS, LEQ, GTR, GEQ:
		return 4
	case AS:
		return 5
	case OR:
		return 6
	case XOR:
		return 7
	case AND:
		return 8
	case SHL, SHR:
		return 9
	case ADD, SUB:
		return 10
	case MUL, QUO, REM:
		return 11
	}
	return 0
}

func (ps *parser) binary(min int) Expr {
	start := ps.tok().Pos
	x := ps.unary()
	for {
		op := ps.tok()
		prec := precOf(op.Kind)
		if prec == 0 || prec < min {
			return x
		}
		if op.Kind == AS && ps.exprMode == bareLockTarget && ps.peek(1) == IDENT && ps.peek(2) == LBRACE {
			return x
		}
		if op.Kind == AS && ps.looksLockBindings() {
			if ps.exprMode == bareLockTarget {
				return x
			}
			x = &AsBindingsExpr{Pos: op.Pos, X: x, Bindings: ps.lockBindings()}
			continue
		}
		ps.next()
		if op.Kind == AS {
			x = &AsExpr{Pos: op.Pos, X: x, Target: ps.typeExpr()}
			ps.recordSpan(x, start)
			continue
		}
		if op.Kind == RANGE && (ps.at(RBRACK) || ps.noStructLit && (ps.at(LBRACE) || ps.at(RPAREN) || ps.at(ARROW))) {
			x = &RangeExpr{Pos: op.Pos, Lo: x}
			continue
		}
		y := ps.binary(prec + 1)
		if op.Kind == RANGE || op.Kind == RANGE_INCL {
			x = &RangeExpr{Pos: op.Pos, Lo: x, Hi: y, Incl: op.Kind == RANGE_INCL}
		} else {
			x = &Binary{Pos: op.Pos, Op: op.Kind, X: x, Y: y}
		}
	}
}

func (ps *parser) unary() Expr {
	t := ps.tok()
	switch t.Kind {
	case SUB, NOT, TILDE:
		ps.next()
		return &Unary{Pos: t.Pos, Op: t.Kind, X: ps.unary()}
	case AT:
		ps.next()
		return &AddressExpr{Pos: t.Pos, X: ps.unary()}
	case REF, IREF, VREF:
		ps.next()
		name := "IRef"
		if t.Kind == REF {
			name = "Ref"
		} else if t.Kind == VREF {
			name = "VRef"
		}
		owner := &Ident{Pos: t.Pos, Name: name}
		return &Call{HandleWord: true, Pos: t.Pos, Fun: &Selector{Pos: t.Pos, X: owner, Associated: true, Name: "new"}, Args: []Expr{ps.unary()}}
	case CLONE:
		ps.next()
		return &CloneExpr{Pos: t.Pos, X: ps.unary()}
	}
	return ps.postfix(ps.primary())
}

func (ps *parser) postfix(x Expr) Expr {
	start := x.ExprPos()
	for {
		ps.recordSpan(x, start)
		t := ps.tok()
		if t.Kind == NEWLINE {
			i := 1
			for ps.peek(i) == NEWLINE {
				i++
			}
			if ps.peek(i) != DOT {
				return x
			}
			ps.skipNewlines()
			t = ps.tok()
		}
		switch t.Kind {
		case AT:
			ps.next()
			x = &DerefExpr{Pos: t.Pos, X: x}
		case LSS:
			if !ps.looksTypeApply() {
				return x
			}
			args := ps.typeArgs()
			x = &TypeApply{Pos: t.Pos, X: x, Args: args}
		case LBRACE:
			if ps.noStructLit {
				return x
			}
			base := x
			var args []*TypeExpr
			if app, ok := x.(*TypeApply); ok {
				base = app.X
				args = app.Args
			}
			name, ok := ExprPath(base)
			if !ok {
				return x
			}
			lit := ps.structLit(Token{Pos: t.Pos, Text: name}).(*StructLit)
			lit.TypeArgs = args
			x = lit
		case LPAREN:
			ps.next()
			oldLit, oldMiddle := ps.noStructLit, ps.ternaryMiddle
			ps.noStructLit, ps.ternaryMiddle = false, false
			c := &Call{Pos: t.Pos, Fun: x}
			ps.skipNewlines()
			for !ps.at(RPAREN) {
				if ps.at(RANGE) && ps.peek(1) == DOT {
					spread := ps.next()
					ps.next()
					c.Args = append(c.Args, &Spread{Pos: spread.Pos, X: ps.expr()})
				} else if ps.at(LBRACE) {
					c.Args = append(c.Args, ps.groupLit())
				} else {
					c.Args = append(c.Args, ps.callArgument(c.Fun))
				}
				ps.skipNewlines()
				if !ps.at(RPAREN) {
					ps.expect(COMMA)
					ps.skipNewlines()
				}
			}
			ps.expect(RPAREN)
			ps.noStructLit, ps.ternaryMiddle = oldLit, oldMiddle
			x = c
		case LBRACK:
			if ps.peek(1) == RBRACK {
				ps.next()
				ps.next()
				x = &ArrayType{Pos: t.Pos, Elem: x}
				continue
			}
			ps.next()
			oldLit, oldMiddle := ps.noStructLit, ps.ternaryMiddle
			ps.noStructLit, ps.ternaryMiddle = false, false
			ps.skipNewlines()
			var at Expr
			if ps.at(RANGE) || ps.at(RANGE_INCL) {
				r := ps.next()
				at = &RangeExpr{Pos: r.Pos, Incl: r.Kind == RANGE_INCL}
				if r.Kind == RANGE_INCL || !ps.at(RBRACK) {
					at.(*RangeExpr).Hi = ps.expr()
				}
			} else {
				at = ps.expr()
			}
			var more []Expr
			for ps.at(COMMA) {
				ps.next()
				ps.skipNewlines()
				more = append(more, ps.expr())
			}
			ps.skipNewlines()
			ps.expect(RBRACK)
			ps.noStructLit, ps.ternaryMiddle = oldLit, oldMiddle
			x = &Index{Pos: t.Pos, X: x, At: at, More: more}
		case QUESTION:
			if ps.peek(1) != DOT {
				return x
			}
			ps.next()
			ps.next()
			x = &Selector{Pos: t.Pos, X: x, Name: ps.expect(IDENT).Text, Optional: true}
		case DOT:
			ps.next()
			if ps.at(INT) || ps.at(FLOAT) {
				n := ps.next()
				pos := n.Pos
				for _, part := range strings.Split(n.Text, ".") {
					x = &Selector{Pos: pos, X: x, Name: part}
					pos.Col += len(part) + 1
				}
				continue
			}
			chained := false
			if prior, ok := x.(*Selector); ok {
				chained = prior.Optional
			}
			name, protocol := ps.methodName()
			x = &Selector{Pos: t.Pos, X: x, Name: name, Protocol: protocol, Optional: chained}
		case COLON:
			if _, ok := x.(*ArrayType); ok && ps.peek(1) == IDENT {
				ps.next()
				x = &Selector{Pos: t.Pos, X: x, Name: ps.expect(IDENT).Text, Associated: true}
				continue
			}
			base := x
			if app, yes := x.(*TypeApply); yes {
				base = app.X
			}
			name, ok := ExprPath(base)
			root := strings.Split(name, ".")[0]
			// Un tipo numérico no es un valor, así que aquí no hay otra lectura.
			if limit := ps.peekToken(1); ok && numSuffixes[name] && limit.Kind == IDENT && (limit.Text == "MAX" || limit.Text == "MIN") {
				ps.next()
				x = &Selector{Pos: t.Pos, X: x, Name: ps.next().Text, Associated: true}
				continue
			}
			called := ps.peek(2) == LPAREN || ps.peek(2) == LSS
			mathValue := !ps.ternaryMiddle && !ps.noStructLit && ps.mathNamespaces[name]
			// from es palabra de los imports, pero también un nombre: Tipo:from(…).
			named := ps.peek(1) == IDENT || ps.peek(1) == FROM && ps.peek(2) == LPAREN
			if !ok || !named || (!called && !mathValue) || (ps.ternaryMiddle && !ps.structNames[root] && !ps.structNames[name]) {
				return x
			}
			if app, yes := x.(*TypeApply); yes {
				app.X = &Ident{Pos: base.ExprPos(), Name: name}
			} else {
				x = &Ident{Pos: base.ExprPos(), Name: name}
			}
			ps.next()
			x = &Selector{Pos: t.Pos, X: x, Name: ps.next().Text, Associated: true}
		default:
			return x
		}
	}
}

func (ps *parser) primary() Expr {
	t := ps.tok()
	switch t.Kind {
	case LOCK:
		ps.next()
		s := &LockExpr{Pos: t.Pos, Label: t.Label}
		s.X, s.Options = ps.lockHeader()
		if ps.at(COMMA) {
			ps.fail(ps.tok().Pos, "put lock options inside the tuple: lock(target, options)")
		}
		s.Type = ps.blockType()
		if ps.looksLockBindings() {
			s.As = ps.lockBindings()
		} else if ps.at(AS) && ps.peek(1) == IDENT {
			ps.next()
			name := ps.next()
			s.Active = &name
		}
		ps.noBehaviorArrow("lock(x)")
		if ps.at(LBRACE) {
			s.Body = ps.block()
		} else {
			x := ps.postfix(ps.primary())
			s.Body = &Block{Pos: x.ExprPos(), End: x.ExprPos(), Stmts: []Stmt{&ExprStmt{Pos: x.ExprPos(), X: x}}}
		}
		return s
	case ASYNC, FIBER, THREAD:
		ps.next()
		task := &TaskExpr{Pos: t.Pos, Thread: t.Kind == THREAD, Fiber: t.Kind == FIBER, Label: t.Label}
		if ps.at(LPAREN) {
			ps.next()
			if !ps.at(RPAREN) {
				task.Options = ps.groupLit()
			}
			ps.expect(RPAREN)
		}
		task.Type = ps.blockType()
		switch ps.tok().Kind {
		case ARROW:
			ps.noBehaviorArrow(t.Text)
			task.Body = ps.branchBlock()
		case DEFER:
			task.Body = &Block{Pos: t.Pos, End: t.Pos, Stmts: []Stmt{ps.stmt()}}
		case LBRACE:
			task.Body = ps.block()
		case IF:
			task.Target = ps.ifStmt()
		case MATCH:
			task.Target = ps.switchExpr()
		case FOR:
			task.Target = ps.forStmt()
		case CHECKED, UNSAFE, HASH, ASYNC, FIBER, THREAD, LOCK:
			task.Value = ps.primary()
		default:
			call, ok := ps.postfix(ps.primary()).(*Call)
			if !ok {
				ps.fail(t.Pos, "async, fiber, and thread need a block or a call")
			}
			task.Call = call
			task.Rescue = ps.rescue()
		}
		return task
	case FOR:
		x := ps.forStmt()
		return &ForExpr{Pos: t.Pos, For: x}
	case IF:
		x := ps.ifStmt()
		return &IfExpr{Pos: t.Pos, If: x}
	case RAISE:
		ps.next()
		return &RaiseExpr{Pos: t.Pos, X: ps.expr()}
	case CHECKED:
		ps.next()
		x := &CheckedExpr{Pos: t.Pos, Label: t.Label}
		if ps.at(LPAREN) && ps.peek(1) == LBRACE {
			x.Options = ps.behaviorOptions()
		}
		x.Type = ps.blockType()
		if ps.at(IDENT) {
			call, ok := ps.postfix(ps.primary()).(*Call)
			if !ok {
				ps.fail(t.Pos, "checked needs a block or a call")
			}
			x.Call = call
			x.Body = &Block{Pos: t.Pos, End: t.Pos, Rescue: ps.rescue()}
		} else {
			ps.noBehaviorArrow("checked")
			x.Body = ps.branchBlock()
		}
		return x
	case UNSAFE:
		ps.next()
		x := &UnsafeExpr{Pos: t.Pos}
		if ps.at(LPAREN) {
			x.Config = ps.behaviorOptions()
		}
		x.Body = ps.block()
		return x
	case HASH:
		ps.next()
		name := ps.expect(IDENT).Text
		b := ps.block()
		b.Label = name
		return &BlockExpr{Pos: t.Pos, Body: b}
	case MATCH:
		return ps.switchExpr()
	case IDENT:
		if t.Text == "switch" && ps.tokIsLegacySwitchHeader() {
			ps.legacySwitchAt(t.Pos)
		}
		ps.next()
		if ps.at(LBRACE) && !ps.noStructLit {
			return ps.structLit(t)
		}
		return &Ident{Pos: t.Pos, Name: t.Text}
	case INT:
		return ps.intLit()
	case FLOAT:
		ps.next()
		return &FloatLit{Pos: t.Pos, Text: t.Text, Suffix: t.Suffix}
	case TRUE, FALSE:
		ps.next()
		return &BoolLit{Pos: t.Pos, Value: t.Kind == TRUE}
	case NIL:
		ps.next()
		return &NilLit{Pos: t.Pos}
	case RUNE:
		ps.next()
		return &RuneLit{Pos: t.Pos, Value: t.Text}
	case STRING:
		ps.next()
		return &StringLit{Pos: t.Pos, Parts: ps.stringParts(t)}
	case LBRACK:
		ps.next()
		oldLit, oldMiddle := ps.noStructLit, ps.ternaryMiddle
		ps.noStructLit, ps.ternaryMiddle = false, false
		a := &ArrayLit{Pos: t.Pos}
		ps.skipNewlines()
		for !ps.at(RBRACK) {
			a.Elems = append(a.Elems, ps.expr())
			ps.skipNewlines()
			if !ps.at(RBRACK) {
				ps.expect(COMMA)
				ps.skipNewlines()
			}
		}
		ps.expect(RBRACK)
		ps.noStructLit, ps.ternaryMiddle = oldLit, oldMiddle
		return a
	case LBRACE:
		if ps.looksGroup() {
			return &BraceValue{Pos: t.Pos, Group: ps.groupLit().(*GroupLit)}
		}
		b := ps.block()
		return &BlockExpr{Pos: t.Pos, Body: b}
	case LPAREN:
		if ps.looksArrow() {
			return ps.arrow()
		}
		return ps.parenExpr(ps.exprMode != ordinaryExpr)
	}
	ps.fail(t.Pos, "expected an expression, found %s", describe(t))
	return nil
}

func (ps *parser) parenExpr(lockTarget bool) *Paren {
	t := ps.expect(LPAREN)
	ps.skipNewlines()
	oldLit, oldMiddle := ps.noStructLit, ps.ternaryMiddle
	ps.noStructLit, ps.ternaryMiddle = false, false
	defer func() { ps.noStructLit, ps.ternaryMiddle = oldLit, oldMiddle }()

	var x Expr
	if ps.at(LBRACE) && (!lockTarget || ps.looksGroup()) {
		x = ps.groupLit()
	} else if lockTarget {
		x = ps.readExpr(lockTupleElem)
	} else {
		x = ps.expr()
	}
	if !lockTarget {
		ps.noStructLit, ps.ternaryMiddle = oldLit, oldMiddle
	}
	ps.skipNewlines()
	if ps.at(COMMA) {
		tuple := &TupleExpr{Pos: t.Pos, Elems: []Expr{x}}
		for ps.at(COMMA) {
			ps.next()
			ps.skipNewlines()
			var elem Expr
			switch {
			case lockTarget && ps.at(LBRACE) && ps.looksGroup():
				elem = ps.groupLit()
			case lockTarget:
				elem = ps.readExpr(lockTupleElem)
			default:
				elem = ps.expr()
			}
			tuple.Elems = append(tuple.Elems, elem)
			ps.skipNewlines()
		}
		x = tuple
	}
	ps.expect(RPAREN)
	return &Paren{Pos: t.Pos, X: x}
}

func (ps *parser) structLit(t Token) Expr {
	x := &StructLit{Pos: t.Pos, Name: t.Text}
	ps.expect(LBRACE)
	ps.skipNewlines()
	for !ps.at(RBRACE) && !ps.at(EOF) {
		name := ps.expect(IDENT)
		f := FieldValue{Pos: name.Pos, Name: name.Text, Value: &Ident{Pos: name.Pos, Name: name.Text}}
		if ps.at(COLON) {
			ps.next()
			f.Value = ps.expr()
		}
		x.Fields = append(x.Fields, f)
		ps.skipNewlines()
		if !ps.at(RBRACE) {
			ps.expect(COMMA)
			ps.skipNewlines()
		}
	}
	ps.expect(RBRACE)
	return x
}

func (ps *parser) stringParts(t Token) []StrPart {
	var parts []StrPart
	literal := func(s string) bool {
		value, ok := stringLiteral(s)
		if value != "" {
			parts = append(parts, StrPart{Lit: value})
		}
		return ok
	}
	start := 0
	for _, span := range ps.stringsByPos[t.Pos] {
		if !literal(t.Text[start:span.open]) {
			return parts
		}
		if strings.TrimSpace(t.Text[span.open+1:span.close]) == "" {
			*ps.errs = append(*ps.errs, Error{Pos: span.pos, Msg: "empty interpolation {}"})
		} else {
			sub := &parser{source: ps.source, spans: ps.spans, toks: span.tokens, errs: ps.errs, structNames: ps.structNames, mathNamespaces: ps.mathNamespaces, stringsByPos: ps.stringsByPos}
			if e := sub.interpolatedExpr(); e != nil {
				parts = append(parts, StrPart{Expr: e})
			}
			ps.misplacedAttrs = append(ps.misplacedAttrs, sub.misplacedAttrs...)
		}
		start = span.close + 1
	}
	literal(t.Text[start:])
	return parts
}

func (ps *parser) interpolatedExpr() Expr {
	defer func() {
		if r := recover(); r != nil {
			if _, ok := r.(bail); !ok {
				panic(r)
			}
		}
	}()
	e := ps.expr()
	ps.skipNewlines()
	if !ps.at(EOF) {
		ps.fail(ps.tok().Pos, "unexpected %s inside {…}", describe(ps.tok()))
	}
	return e
}

func (ps *parser) groupLit() Expr {
	t := ps.tok()
	x := ps.structLit(Token{Pos: t.Pos}).(*StructLit)
	return &GroupLit{Pos: t.Pos, Fields: x.Fields}
}
func (ps *parser) groupDestructure() bool {
	i := ps.p + 1
	for i < len(ps.toks) && (ps.toks[i].Kind == IDENT || ps.toks[i].Kind == COMMA || ps.toks[i].Kind == NEWLINE) {
		i++
	}
	return i+1 < len(ps.toks) && ps.toks[i].Kind == RBRACE && (ps.toks[i+1].Kind == DEFINE || ps.toks[i+1].Kind == ASSIGN)
}

func (ps *parser) looksGroup() (ok bool) {
	trial := *ps
	var errs []Error
	trial.errs = &errs
	defer func() {
		if r := recover(); r != nil {
			if _, failed := r.(bail); !failed {
				panic(r)
			}
			ok = false
		}
	}()
	trial.groupLit()
	return len(errs) == 0
}

func (ps *parser) intLit() *IntLit {
	t := ps.expect(INT)
	// Conserva la escritura original en el token y usa base diez en el AST.
	if strings.HasPrefix(t.Text, "0x") || strings.HasPrefix(t.Text, "0b") {
		if n, ok := new(big.Int).SetString(t.Text, 0); ok {
			t.Text = n.String()
		}
	}
	return &IntLit{Pos: t.Pos, Text: t.Text, Suffix: t.Suffix}
}

func (ps *parser) methodName() (string, bool) {
	if ps.at(LOCK) {
		return ps.next().Text, false
	}
	if ps.at(FROM) && ps.peek(1) == LPAREN {
		return ps.next().Text, false
	}
	if !ps.at(LBRACK) {
		return ps.expect(IDENT).Text, false
	}
	ps.next()
	t := ps.next()
	name := t.Text
	if t.Kind == LBRACK {
		ps.expect(RBRACK)
		name = "[]"
	} else if t.Kind == LOCK || t.Kind == CLONE {
		name = t.Text
	} else if t.Kind != IDENT && precOf(t.Kind) == 0 && t.Kind != NOT && t.Kind != TILDE {
		ps.fail(t.Pos, "unknown protocol; use [text], [iterator], or an operator")
	}
	ps.expect(RBRACK)
	if name == "string" {
		ps.fail(t.Pos, "use [text]; [string] no longer exists")
	}
	return "[" + name + "]", true
}

func ExprPath(x Expr) (string, bool) {
	switch x := x.(type) {
	case *Ident:
		return x.Name, true
	case *Selector:
		if x.Associated || x.Protocol {
			return "", false
		}
		if root, ok := ExprPath(x.X); ok {
			return root + "." + x.Name, true
		}
	}
	return "", false
}
func (ps *parser) receiverPart() bool {
	if !ps.at(DOT) || ps.peek(1) != IDENT {
		return false
	}
	trial := *ps
	trial.toks = append([]Token{}, ps.toks...)
	var errs []Error
	trial.errs = &errs
	trial.next()
	trial.next()
	if trial.at(DOT) || trial.at(COLON) {
		return true
	}
	if trial.at(LSS) {
		return len(trial.tryReceiverArgs()) != 0
	}
	return false
}
func (ps *parser) switchKey() Expr {
	i := 1
	for ps.at(IDENT) && ps.peek(i) == DOT && ps.peek(i+1) == IDENT {
		i += 2
	}
	if ps.at(AT) || ps.at(LPAREN) || ps.at(IDENT) && (ps.peek(i) == LSS || ps.peek(i) == QUESTION || ps.peek(i) == LBRACK) {
		if t := ps.compoundTypeKey(); t != nil {
			return t
		}
	}
	return ps.expr()
}

// Solo la lista de parámetros seguida de => (o : retorno =>) inicia una arrow.
func (ps *parser) looksArrow() (ok bool) {
	trial := *ps
	trial.toks = append([]Token(nil), ps.toks...)
	var errs []Error
	trial.errs = &errs
	defer func() {
		if r := recover(); r != nil {
			if _, yes := r.(bail); !yes {
				panic(r)
			}
			ok = false
		}
	}()
	trial.expect(LPAREN)
	trial.skipNewlines()
	for !trial.at(RPAREN) {
		trial.takeVariadic()
		trial.expect(IDENT)
		if trial.at(COLON) {
			trial.next()
			trial.typeExpr()
		}
		trial.skipNewlines()
		if !trial.at(RPAREN) {
			trial.expect(COMMA)
			trial.skipNewlines()
		}
	}
	trial.expect(RPAREN)
	if trial.at(COLON) {
		trial.next()
		trial.typeExpr()
	}
	return len(errs) == 0 && trial.at(ARROW)
}
func (ps *parser) arrow() Expr {
	a := &Arrow{Pos: ps.expect(LPAREN).Pos}
	ps.skipNewlines()
	for !ps.at(RPAREN) {
		variadic := ps.takeVariadic()
		n := ps.expect(IDENT)
		p := &Param{Pos: n.Pos, Name: n.Text, Variadic: variadic}
		if ps.at(COLON) {
			ps.next()
			p.Type = ps.typeExpr()
		}
		a.Params = append(a.Params, p)
		ps.skipNewlines()
		if !ps.at(RPAREN) {
			ps.expect(COMMA)
			ps.skipNewlines()
		}
	}
	ps.expect(RPAREN)
	if ps.at(COLON) {
		ps.next()
		a.Ret = ps.typeExpr()
	}
	ps.expect(ARROW)
	oldLit, oldMiddle := ps.noStructLit, ps.ternaryMiddle
	ps.noStructLit, ps.ternaryMiddle = false, false
	if ps.at(LBRACE) {
		a.Body = ps.block()
	} else {
		a.Value = ps.expr()
	}
	ps.noStructLit, ps.ternaryMiddle = oldLit, oldMiddle
	return a
}
