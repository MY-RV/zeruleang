package syntax

// Expresiones y parámetros de tipo.

func (ps *parser) headExpr() Expr {
	old := ps.noStructLit
	ps.noStructLit = true
	defer func() { ps.noStructLit = old }()
	return ps.expr()
}

func (ps *parser) typeExpr() *TypeExpr {
	return ps.parseType(false)
}

func (ps *parser) parseType(beforeBody bool) *TypeExpr {
	first := ps.typeAtom(beforeBody)
	if !ps.at(PIPE) {
		return first
	}
	union := &TypeExpr{Pos: first.Pos, Union: []*TypeExpr{first}, Mark: first.Mark}
	first.Mark = ""
	for ps.at(PIPE) {
		ps.next()
		ps.skipNewlines()
		union.Union = append(union.Union, ps.typeAtom(beforeBody))
	}
	return union
}

func (ps *parser) typeAtom(beforeBody bool) *TypeExpr {
	te := &TypeExpr{Pos: ps.tok().Pos}
	if ps.at(AND) || ps.at(MUL) {
		te.Mark = ps.next().Text
	}
	if ps.at(AT) {
		ps.next()
		te.Pointer = ps.typeAtom(beforeBody)
		// En @T? la dirección es opcional.
		te.Optional, te.Pointer.Optional = te.Pointer.Optional, false
		return te
	}
	if ps.at(REF) {
		ps.fail(ps.tok().Pos, "el tipo ref T se escribe Ref<T>; importa Ref de zr:sync")
	}
	if ps.at(LPAREN) {
		te.Function = true
		ps.next()
		ps.skipNewlines()
		for !ps.at(RPAREN) {
			p := &Param{Pos: ps.tok().Pos, Variadic: ps.takeVariadic()}
			if ps.at(IDENT) && ps.peek(1) == COLON {
				p.Name = ps.next().Text
				ps.next()
			}
			p.Type = ps.typeExpr()
			te.Params = append(te.Params, p)
			ps.skipNewlines()
			if !ps.at(RPAREN) {
				ps.expect(COMMA)
				ps.skipNewlines()
			}
		}
		ps.expect(RPAREN)
		tuple := len(te.Params) >= 2
		for _, p := range te.Params {
			tuple = tuple && p.Name == "" && !p.Variadic
		}
		if ps.at(ARROW) && (!beforeBody || !tuple) {
			ps.next()
			te.Ret = ps.parseType(beforeBody)
		} else if ps.at(ARROW) {
			te.Ret = ps.callbackResultBeforeBody()
		}
		if te.Ret == nil {
			te.Function = false
			for _, p := range te.Params {
				if p.Name != "" {
					ps.fail(p.Pos, "una tupla lleva tipos sin nombres")
				}
				te.Elems = append(te.Elems, p.Type)
			}
			if len(te.Elems) == 1 && len(te.Elems[0].Union) > 0 && ps.at(QUESTION) && !te.Params[0].Variadic && te.Elems[0].Mark == "" {
				// (A | B)? agrupa la unión completa antes de hacerla opcional.
				te.Union = te.Elems[0].Union
				te.Elems = nil
			} else if len(te.Elems) < 2 {
				ps.fail(te.Pos, "una tupla necesita al menos dos tipos")
			}
			te.Params = nil
		}
	} else if ps.at(LBRACE) {
		te.Group = true
		ps.next()
		ps.skipNewlines()
		for !ps.at(RBRACE) && !ps.at(EOF) {
			n := ps.expect(IDENT)
			f := &Param{Pos: n.Pos, Name: n.Text}
			if ps.at(QUESTION) {
				ps.next()
				f.Optional = true
			}
			ps.expect(COLON)
			f.Type = ps.typeExpr()
			if ps.at(ASSIGN) {
				ps.next()
				f.Default = ps.expr()
			}
			te.Fields = append(te.Fields, f)
			if ps.at(COMMA) {
				ps.next()
			} else if !ps.at(NEWLINE) && !ps.at(RBRACE) {
				ps.expect(COMMA)
			}
			ps.skipNewlines()
		}
		ps.expect(RBRACE)
	} else if ps.at(LBRACK) {
		ps.fail(ps.tok().Pos, "usa T[]: [T] ya no existe")
	} else if ps.at(STRING) || ps.at(RUNE) || ps.at(INT) || ps.at(FLOAT) || ps.at(SUB) || ps.at(TRUE) || ps.at(FALSE) {
		te.Literal = ps.unary()
	} else if ps.at(VOID) {
		te.Name = ps.next().Text
	} else {
		te.Name = ps.expect(IDENT).Text
		for ps.at(DOT) {
			ps.next()
			te.Name += "." + ps.expect(IDENT).Text
		}
		if ps.at(LSS) {
			te.Args = ps.typeArgs()
		}
	}
	for ps.at(QUESTION) || ps.at(LBRACK) {
		if ps.at(QUESTION) {
			ps.next()
			te.Optional = true
		} else {
			ps.next()
			var length Expr
			switch ps.tok().Kind {
			case INT:
				length = ps.intLit()
			case IDENT:
				t := ps.next()
				length = &Ident{Pos: t.Pos, Name: t.Text}
			case RBRACK:
			default:
				ps.fail(ps.tok().Pos, "el largo de un array fijo necesita un entero no negativo o un parámetro de largo")
			}
			ps.expect(RBRACK)
			mark := te.Mark
			te.Mark = ""
			te = &TypeExpr{Pos: te.Pos, Elem: te, Len: length, Mark: mark}
		}
	}
	return te
}

// A function type consumes the arrow only if its result is followed by
// more of the signature or a body. Otherwise the arrow starts the body.
func (ps *parser) callbackResultBeforeBody() (result *TypeExpr) {
	trial := *ps
	var errs []Error
	trial.errs = &errs
	defer func() {
		if r := recover(); r != nil {
			if _, failed := r.(bail); !failed {
				panic(r)
			}
			result = nil
		}
	}()
	trial.next()
	result = trial.parseType(true)
	end := trial.p
	misplacedAttrs := trial.misplacedAttrs
	for trial.at(COMMA) {
		trial.next()
		trial.parseType(true)
	}
	trial.skipNewlines()
	if trial.at(LBRACE) || trial.at(ARROW) {
		ps.p = end
		ps.misplacedAttrs = misplacedAttrs
		return result
	}
	return nil
}

func (ps *parser) blockType() *TypeExpr {
	if !ps.at(COLON) {
		return nil
	}
	ps.next()
	return ps.typeExpr()
}

func (ps *parser) closeTypes() {
	if ps.at(SHR) || ps.at(GEQ) || ps.at(SHR_ASSIGN) {
		t := ps.tok()
		rest := t
		rest.Pos.Col++
		switch t.Kind {
		case SHR:
			rest.Kind = GTR
			rest.Text = ">"
		case GEQ:
			rest.Kind = ASSIGN
			rest.Text = "="
		case SHR_ASSIGN:
			rest.Kind = GEQ
			rest.Text = ">="
		}
		first := Token{Kind: GTR, Text: ">", Pos: t.Pos}
		tail := append([]Token{first, rest}, ps.toks[ps.p+1:]...)
		ps.toks = append(append([]Token{}, ps.toks[:ps.p]...), tail...)
	}
	ps.expect(GTR)
}
func (ps *parser) typeParams() []*TypeParam {
	ps.expect(LSS)
	ps.skipNewlines()
	var out []*TypeParam
	for {
		t := ps.expect(IDENT)
		out = append(out, &TypeParam{Pos: t.Pos, Name: t.Text, Constraints: ps.typeConstraints()})
		ps.skipNewlines()
		if !ps.at(COMMA) {
			break
		}
		ps.next()
		ps.skipNewlines()
	}
	ps.closeTypes()
	return out
}

func (ps *parser) typeConstraints() []*TypeExpr {
	if !ps.at(COLON) {
		return nil
	}
	ps.next()
	out := []*TypeExpr{ps.typeExpr()}
	for ps.at(ADD) {
		ps.next()
		out = append(out, ps.typeExpr())
	}
	return out
}

func (ps *parser) tryReceiverArgs() (args []ReceiverArg) {
	trial := *ps
	var errs []Error
	trial.errs = &errs
	defer func() {
		if r := recover(); r != nil {
			if _, yes := r.(bail); !yes {
				panic(r)
			}
			args = nil
		}
	}()
	trial.expect(LSS)
	trial.skipNewlines()
	for {
		arg := trial.typeExpr()
		args = append(args, ReceiverArg{Type: arg, Constraints: trial.typeConstraints()})
		trial.skipNewlines()
		if !trial.at(COMMA) {
			break
		}
		trial.next()
		trial.skipNewlines()
	}
	trial.closeTypes()
	end, toks := trial.p, trial.toks
	for trial.at(LBRACK) && trial.peek(1) == RBRACK {
		trial.next()
		trial.next()
	}
	if len(errs) != 0 || !trial.at(DOT) && !trial.at(COLON) {
		return nil
	}
	ps.p, ps.toks = end, toks
	return args
}

func (ps *parser) typeArgs() []*TypeExpr {
	ps.expect(LSS)
	ps.skipNewlines()
	var out []*TypeExpr
	for {
		out = append(out, ps.typeExpr())
		ps.skipNewlines()
		if !ps.at(COMMA) {
			break
		}
		ps.next()
		ps.skipNewlines()
	}
	ps.closeTypes()
	return out
}
func (ps *parser) looksTypeApply() (ok bool) {
	trial := *ps
	trial.toks = append([]Token{}, ps.toks...)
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
	trial.typeArgs()
	return len(errs) == 0 && (trial.at(LPAREN) || trial.at(LBRACE) || trial.at(COLON) || trial.at(DOT))
}

// Tuples and optionals use type syntax. A plain name or dotted path may
// also denote an enum case, so the checker resolves it against the subject.
func (ps *parser) compoundTypeKey() (result *TypeExpr) {
	trial := *ps
	trial.toks = append([]Token{}, ps.toks...)
	var errs []Error
	trial.errs = &errs
	defer func() {
		if r := recover(); r != nil {
			if _, ok := r.(bail); !ok {
				panic(r)
			}
			result = nil
		}
	}()
	t := trial.parseType(true)
	if len(errs) != 0 || !trial.at(ARROW) && !trial.at(COMMA) || !(t.Pointer != nil || t.Optional || len(t.Elems) > 0 || t.Elem != nil || len(t.Args) > 0) {
		return nil
	}
	ps.p, ps.toks = trial.p, trial.toks
	ps.misplacedAttrs = trial.misplacedAttrs
	return t
}

func (ps *parser) typedNameBefore(next Kind) (ok bool) {
	if !ps.at(IDENT) || ps.peek(1) != COLON {
		return false
	}
	trial := *ps
	trial.toks = append([]Token{}, ps.toks...)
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
	trial.next()
	trial.next()
	trial.typeExpr()
	return len(errs) == 0 && trial.at(next)
}

func (ps *parser) takeVariadic() bool {
	if ps.at(RANGE) && ps.peek(1) == DOT {
		ps.next()
		ps.next()
		return true
	}
	return false
}
