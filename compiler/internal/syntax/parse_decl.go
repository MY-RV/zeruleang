package syntax

// Declaraciones de nivel superior e imports.

func (ps *parser) visibility() string {
	switch ps.tok().Kind {
	case PUB, PRV, LOC, ITN:
		return ps.next().Text
	}
	return ""
}

func (ps *parser) importDecl() *ImportDecl {
	t := ps.next()
	d := &ImportDecl{Pos: t.Pos, Extend: t.Kind == EXTEND}
	if !ps.at(LBRACE) {
		ps.fail(ps.tok().Pos, `usa import { nombre } from "…"`)
	}
	ps.expect(LBRACE)
	ps.skipNewlines()
	for !ps.at(RBRACE) {
		t := ps.expect(IDENT)
		n := ImportName{Pos: t.Pos, Name: t.Text, Alias: t.Text}
		if d.Extend && ps.at(COLON) {
			ps.next()
			n.Owner = t.Text
			n.Name = ps.expect(IDENT).Text
			n.Alias = n.Name
		}
		if ps.at(AS) {
			ps.next()
			n.Alias = ps.expect(IDENT).Text
		}
		d.Names = append(d.Names, n)
		ps.structNames[n.Alias] = true
		ps.skipNewlines()
		if !ps.at(RBRACE) {
			ps.expect(COMMA)
			ps.skipNewlines()
		}
	}
	ps.expect(RBRACE)
	ps.expect(FROM)
	d.Path = ps.expect(STRING).Text
	return d
}

func (ps *parser) topDecl(vis string) *FuncDecl {
	fd := &FuncDecl{Vis: vis}
	if ps.at(UNSAFE) {
		ps.next()
		fd.Unsafe = true
		if ps.at(LPAREN) {
			fd.UnsafeConfig = ps.behaviorOptions()
		}
		fd.UnsafeLevel = unsafeDeclLevel(fd.UnsafeConfig)
	}
	if ps.at(LSS) {
		fd.ReceiverParams = ps.typeParams()
	}
	mark := ""
	if ps.at(AND) || ps.at(MUL) {
		mark = ps.next().Text
	}
	t := ps.tok()
	fd.Pos = t.Pos
	if ps.interfaceSignature && ps.at(LBRACK) {
		fd.Name, fd.Protocol = ps.methodName()
	} else {
		t = ps.expect(IDENT)
		fd.Name = t.Text
	}
	for ps.receiverPart() {
		ps.next()
		t.Text += "." + ps.expect(IDENT).Text
		fd.Name = t.Text
	}
	if ps.at(LSS) {
		fd.ReceiverArgs = ps.tryReceiverArgs()
		if len(fd.ReceiverArgs) == 0 {
			fd.TypeParams = ps.typeParams()
		}
	}
	for ps.at(LBRACK) && ps.peek(1) == RBRACK {
		ps.next()
		ps.next()
		t.Text += "[]"
	}
	if ps.at(DOT) || ps.at(COLON) {
		fd.Receiver = t.Text
		fd.TypeParams = nil
		fd.ReceiverMark = mark
		fd.Associated = ps.next().Kind == COLON
		if fd.Associated && mark != "" {
			ps.fail(t.Pos, "un método asociado no lleva marca de receptor")
		}
		fd.Name, fd.Protocol = ps.methodName()
		if ps.at(LSS) {
			fd.TypeParams = ps.typeParams()
		}
	} else if ps.interfaceSignature {
		fd.ReceiverMark = mark
	} else if mark != "" {
		ps.fail(t.Pos, "la marca del receptor necesita Tipo.método(…)")
	}
	if !ps.interfaceSignature && ps.at(HASH) {
		ps.next()
		fd.Label = ps.expect(IDENT).Text
	}
	ps.expect(LPAREN)
	ps.skipNewlines()
	for !ps.at(RPAREN) {
		variadic := ps.takeVariadic()
		if ps.at(LBRACE) {
			fd.Params = append(fd.Params, &Param{Pos: ps.tok().Pos, Type: ps.typeExpr()})
		} else {
			pt := ps.expect(IDENT)
			ps.expect(COLON)
			param := &Param{Pos: pt.Pos, Name: pt.Text, Type: ps.typeExpr()}
			if !variadic && ps.at(ASSIGN) {
				ps.next()
				param.Default = ps.expr()
			}
			fd.Params = append(fd.Params, param)
		}
		fd.Params[len(fd.Params)-1].Variadic = variadic
		ps.skipNewlines()
		if !ps.at(RPAREN) {
			ps.expect(COMMA)
			ps.skipNewlines()
		}
	}
	ps.expect(RPAREN)
	if fd.Protocol && fd.Name == "[-]" && len(fd.Params) == 0 {
		fd.Name = "[-u]"
	}
	if ps.at(COLON) {
		ps.next()
		fd.Ret = ps.parseType(!ps.interfaceSignature)
		if ps.at(COMMA) {
			first := fd.Ret
			fd.Ret = &TypeExpr{Pos: first.Pos, Elems: []*TypeExpr{first}}
			for ps.at(COMMA) {
				ps.next()
				fd.Ret.Elems = append(fd.Ret.Elems, ps.parseType(!ps.interfaceSignature))
			}
		}
	}
	if ps.interfaceSignature {
		return fd
	}
	if ps.afterNewlines(LBRACE) {
		ps.skipNewlines()
	}
	if ps.at(ARROW) {
		ps.next()
		if ps.at(LBRACE) {
			fd.Body = ps.block()
		} else {
			x := ps.bodyExpr()
			var st Stmt = &ExprStmt{Pos: x.ExprPos(), X: x}
			if fd.Ret != nil {
				st = &ReturnStmt{Pos: x.ExprPos(), Value: x}
			}
			fd.Body = &Block{Pos: x.ExprPos(), End: x.ExprPos(), Stmts: []Stmt{st}, Rescue: ps.rescue()}
		}
	} else {
		fd.Body = ps.block()
	}
	return fd
}

func (ps *parser) structDecl() *StructDecl {
	p := ps.expect(STRUCT).Pos
	d := &StructDecl{Pos: p, Name: ps.expect(IDENT).Text}
	if ps.at(LSS) {
		d.TypeParams = ps.typeParams()
	}
	if ps.at(COLON) {
		ps.next()
		for {
			d.Interfaces = append(d.Interfaces, ps.typeExpr())
			if !ps.at(COMMA) {
				break
			}
			ps.next()
		}
	}
	d.Fields = ps.structFields()
	return d
}

func (ps *parser) structFields() []*FieldDecl {
	var fields []*FieldDecl
	ps.expect(LBRACE)
	ps.skipNewlines()
	for !ps.at(RBRACE) && !ps.at(EOF) {
		vis := ps.visibility()
		t := ps.expect(IDENT)
		f := &FieldDecl{Pos: t.Pos, Name: t.Text, Vis: vis}
		if ps.at(NOT) {
			ps.next()
			f.Fixed = true
		}
		if ps.at(QUESTION) {
			ps.next()
			f.Optional = true
		}
		ps.expect(COLON)
		if ps.at(LBRACE) {
			f.Anonymous = &StructDecl{Pos: ps.tok().Pos}
			f.Anonymous.Fields = ps.structFields()
			if ps.at(QUESTION) {
				ps.next()
				f.Type = &TypeExpr{Pos: f.Pos, Optional: true}
			}
		} else {
			f.Type = ps.typeExpr()
		}
		fields = append(fields, f)
		if ps.at(COMMA) {
			ps.next()
		} else if !ps.at(NEWLINE) && !ps.at(RBRACE) && !ps.afterTypeArgs() {
			ps.fail(ps.tok().Pos, "separa los campos con fin de línea o ;")
		}
		ps.skipNewlines()
	}
	ps.expect(RBRACE)
	return fields
}

// Un > a fin de línea puede ser una comparación que sigue abajo, así que el
// lexer no cierra ahí. Al terminar un tipo como Ref<T>, el salto sí separa.
func (ps *parser) afterTypeArgs() bool {
	last := ps.toks[ps.p-1]
	return last.Kind == GTR && last.Pos.Line < ps.tok().Pos.Line
}

// afterNewlines: ¿el siguiente token después de fines de línea es k?
func (ps *parser) afterNewlines(k Kind) bool {
	i := ps.p
	for i < len(ps.toks) && ps.toks[i].Kind == NEWLINE {
		i++
	}
	return i < len(ps.toks) && ps.toks[i].Kind == k
}

func (ps *parser) enumDecl() *EnumDecl {
	d := &EnumDecl{Pos: ps.expect(ENUM).Pos, Name: ps.expect(IDENT).Text}
	ps.expect(LBRACE)
	ps.skipNewlines()
	for !ps.at(RBRACE) && !ps.at(EOF) {
		t := ps.expect(IDENT)
		if ps.at(COLON) {
			ps.next()
			d.Fields = append(d.Fields, &FieldDecl{Pos: t.Pos, Name: t.Text, Type: ps.typeExpr()})
		} else {
			v := &EnumCaseDecl{Pos: t.Pos, Name: t.Text}
			if ps.at(ASSIGN) {
				ps.next()
				if ps.at(LBRACE) {
					v.Value = ps.structLit(Token{Pos: ps.tok().Pos})
				} else {
					v.Value = ps.expr()
				}
			}
			d.Cases = append(d.Cases, v)
		}
		if ps.at(COMMA) {
			ps.next()
		} else if !ps.at(NEWLINE) && !ps.at(RBRACE) && ps.toks[ps.p-1].Pos.Line == ps.tok().Pos.Line {
			ps.fail(ps.tok().Pos, "separa los casos con coma, fin de línea o ;")
		}
		ps.skipNewlines()
	}
	ps.expect(RBRACE)
	return d
}

func (ps *parser) interfaceDecl() *InterfaceDecl {
	t := ps.expect(IDENT)
	d := &InterfaceDecl{Pos: t.Pos}
	if t.Text == "explicit" {
		d.Explicit = true
		t = ps.expect(IDENT)
		if t.Text != "interface" {
			ps.fail(t.Pos, "esperaba interface después de explicit")
		}
	}
	d.Name = ps.expect(IDENT).Text
	if ps.at(LSS) {
		d.TypeParams = ps.typeParams()
	}
	ps.expect(LBRACE)
	ps.skipNewlines()
	old := ps.interfaceSignature
	ps.interfaceSignature = true
	defer func() { ps.interfaceSignature = old }()
	for !ps.at(RBRACE) && !ps.at(EOF) {
		d.Methods = append(d.Methods, ps.topDecl(""))
		if ps.at(COMMA) {
			ps.next()
		}
		ps.skipNewlines()
	}
	ps.expect(RBRACE)
	return d
}
