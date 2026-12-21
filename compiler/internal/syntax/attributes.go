package syntax

// Análisis de atributos #[…].

func (ps *parser) atAttr() bool {
	return ps.at(HASH) && ps.peek(1) == LBRACK
}

func (ps *parser) attrs() []Attr {
	var attrs []Attr
	for ps.atAttr() {
		if attr, ok := ps.attr(); ok {
			attrs = append(attrs, attr)
		}
		ps.skipNewlines()
	}
	return attrs
}

func (ps *parser) attr() (_ Attr, ok bool) {
	hash := ps.next()
	pos := hash.Pos
	defer func() {
		if r := recover(); r != nil {
			if _, failed := r.(bail); !failed {
				panic(r)
			}
			depth := 0
			for ps.tok().Pos.Line == pos.Line && !ps.at(EOF) {
				switch ps.tok().Kind {
				case LBRACE:
					depth++
				case RBRACE:
					if depth == 0 {
						return
					}
					depth--
				}
				ps.next()
			}
		}
	}()
	if ps.tok().Pos != (Pos{pos.Line, pos.Col + 1}) {
		ps.fail(pos, "escribe '#[' sin espacios")
	}
	if !hash.lineStart {
		ps.fail(pos, "un atributo va en su propia línea")
	}
	ps.next()
	expect := func(kind Kind) Token {
		if ps.tok().Pos.Line != pos.Line || ps.at(NEWLINE) || ps.at(EOF) {
			ps.fail(pos, "un atributo va en su propia línea")
		}
		return ps.expect(kind)
	}
	attr := Attr{Pos: pos, Name: expect(IDENT).Text}
	if ps.at(LPAREN) {
		expect(LPAREN)
		t := expect(STRING)
		if t.quote != '"' || len(ps.stringsByPos[t.Pos]) > 0 {
			ps.fail(t.Pos, "el argumento de un atributo debe ser un text entre comillas dobles y sin interpolación")
		}
		value, _ := stringLiteral(t.Text)
		attr.Value = &value
		expect(RPAREN)
	}
	expect(RBRACK)
	if t := ps.tok(); t.Pos.Line == pos.Line && (t.semicolon || t.Kind != NEWLINE && t.Kind != EOF) {
		ps.fail(pos, "un atributo va en su propia línea")
	}
	return attr, true
}
