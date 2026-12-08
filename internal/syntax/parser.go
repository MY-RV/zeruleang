package syntax

import (
	"fmt"
	"strings"
)

type parser struct {
	toks          []Token
	p             int
	errs          *[]Error
	noStructLit   bool
	ternaryMiddle bool
	structNames   map[string]bool
}

// bail corta el statement actual tras un error de sintaxis.
type bail struct{}

// Parse lee un archivo completo.
func Parse(src string) (*File, []Error) {
	var errs []Error
	toks := Lex(src, Pos{1, 1}, &errs)
	ps := &parser{toks: toks, errs: &errs, structNames: map[string]bool{}}
	for i := 0; i+1 < len(toks); i++ {

		if (toks[i].Kind == STRUCT || toks[i].Kind == ENUM) && toks[i+1].Kind == IDENT {
			ps.structNames[toks[i+1].Text] = true
		}
	}
	for i, t := range toks {
		if t.Kind != IMPORT {
			continue
		}
		for j := i + 1; j < len(toks) && toks[j].Kind != FROM && toks[j].Kind != EOF; j++ {
			if toks[j].Kind == IDENT {
				ps.structNames[toks[j].Text] = true
			}
		}
	}
	f := ps.file()
	return f, errs
}

func (ps *parser) tok() Token { return ps.toks[ps.p] }

func (ps *parser) peek(n int) Kind {
	if ps.p+n < len(ps.toks) {
		return ps.toks[ps.p+n].Kind
	}
	return EOF
}

func (ps *parser) at(k Kind) bool { return ps.tok().Kind == k }

func (ps *parser) next() Token {
	t := ps.tok()
	if t.Kind != EOF {
		ps.p++
	}
	return t
}

func (ps *parser) fail(p Pos, f string, a ...any) {
	*ps.errs = append(*ps.errs, Error{Pos: p, Msg: fmt.Sprintf(f, a...)})
	panic(bail{})
}

func (ps *parser) expect(k Kind) Token {
	if !ps.at(k) {
		t := ps.tok()
		ps.fail(t.Pos, "esperaba %s, encontré %s", k, describe(t))
	}
	return ps.next()
}

func describe(t Token) string {
	switch t.Kind {
	case IDENT:
		return "'" + t.Text + "'"
	case INT, FLOAT:
		return t.Text + t.Suffix
	case STRING:
		return "\"" + t.Text + "\""
	}
	return t.Kind.String()
}

func (ps *parser) skipNewlines() {
	for ps.at(NEWLINE) {
		ps.next()
	}
}

// sync salta hasta el siguiente fin de línea (recuperación de errores).
func (ps *parser) sync() {
	depth := 0
	for !ps.at(EOF) {
		switch ps.tok().Kind {
		case LBRACE:
			depth++
		case RBRACE:
			if depth == 0 {
				return
			}
			depth--
		case NEWLINE:
			if depth == 0 {
				ps.next()
				return
			}
		}
		ps.next()
	}
}

func (ps *parser) guard(fn func()) {
	defer func() {
		if r := recover(); r != nil {
			if _, ok := r.(bail); !ok {
				panic(r)
			}
			ps.sync()
		}
	}()
	fn()
}

func (ps *parser) file() *File {
	f := &File{}
	for {
		ps.skipNewlines()
		if ps.at(EOF) {
			return f
		}
		start := ps.p
		ps.guard(func() {
			if ps.at(EXPORT) {
				ps.fail(ps.tok().Pos, "todavía no: export; usa itn o pub")
			}
			if ps.at(IMPORT) {
				f.Imports = append(f.Imports, ps.importDecl())
				return
			}
			vis := ps.visibility()
			if ps.at(IDENT) && ps.tok().Text == "type" && ps.peek(1) == IDENT && ps.peek(2) == ASSIGN {
				t := ps.next()
				name := ps.expect(IDENT)
				ps.expect(ASSIGN)
				te := ps.typeExpr()
				f.Types = append(f.Types, &TypeDecl{Pos: t.Pos, Name: name.Text, Type: te, Vis: vis})
				return
			}
			if ps.at(ENUM) {
				d := ps.enumDecl()
				d.Vis = vis
				f.Enums = append(f.Enums, d)
				return
			}
			if ps.at(STRUCT) {
				d := ps.structDecl()
				d.Vis = vis
				f.Structs = append(f.Structs, d)
				return
			}
			if fd := ps.topDecl(vis); fd != nil {
				f.Funcs = append(f.Funcs, fd)
			}
		})
		if ps.p == start {
			ps.next()
		}
	}
}

func (ps *parser) visibility() string {
	switch ps.tok().Kind {
	case PUB, PRV, LOC, ITN:
		return ps.next().Text
	}
	return ""
}

func (ps *parser) importDecl() *ImportDecl {
	d := &ImportDecl{Pos: ps.expect(IMPORT).Pos}
	ps.expect(LBRACE)
	ps.skipNewlines()
	for !ps.at(RBRACE) {
		t := ps.expect(IDENT)
		n := ImportName{Pos: t.Pos, Name: t.Text, Alias: t.Text}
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
	mark := ""
	if ps.at(AND) || ps.at(MUL) {
		mark = ps.next().Text
	}
	t := ps.expect(IDENT)
	fd := &FuncDecl{Pos: t.Pos, Vis: vis, Name: t.Text}
	if ps.at(DOT) || ps.at(COLON) {
		fd.Receiver = t.Text
		fd.ReceiverMark = mark
		fd.Associated = ps.next().Kind == COLON
		if fd.Associated && mark != "" {
			ps.fail(t.Pos, "un método asociado no lleva marca de receptor")
		}
		fd.Name = ps.expect(IDENT).Text
	} else if mark != "" {
		ps.fail(t.Pos, "la marca del receptor necesita Tipo.método(…)")
	}
	ps.expect(LPAREN)
	ps.skipNewlines()
	for !ps.at(RPAREN) {
		if ps.at(LBRACE) {
			fd.Params = append(fd.Params, &Param{Pos: ps.tok().Pos, Type: ps.typeExpr()})
		} else {
			pt := ps.expect(IDENT)
			ps.expect(COLON)
			fd.Params = append(fd.Params, &Param{Pos: pt.Pos, Name: pt.Text, Type: ps.typeExpr()})
		}
		ps.skipNewlines()
		if !ps.at(RPAREN) {
			ps.expect(COMMA)
			ps.skipNewlines()
		}
	}
	ps.expect(RPAREN)
	if ps.at(COLON) {
		ps.next()
		fd.Ret = ps.typeExpr()
		if ps.at(COMMA) {
			first := fd.Ret
			fd.Ret = &TypeExpr{Pos: first.Pos, Elems: []*TypeExpr{first}}
			for ps.at(COMMA) {
				ps.next()
				fd.Ret.Elems = append(fd.Ret.Elems, ps.typeExpr())
			}
		}
	}
	if ps.at(ARROW) {
		ps.next()
		if ps.at(LBRACE) {
			fd.Body = ps.block()
		} else {
			x := ps.expr()
			var st Stmt = &ExprStmt{Pos: x.ExprPos(), X: x}
			if fd.Ret != nil {
				st = &ReturnStmt{Pos: x.ExprPos(), Value: x}
			}
			fd.Body = &Block{Pos: x.ExprPos(), End: x.ExprPos(), Stmts: []Stmt{st}}
		}
	} else {
		fd.Body = ps.block()
	}
	return fd
}

func (ps *parser) structDecl() *StructDecl {
	p := ps.expect(STRUCT).Pos
	d := &StructDecl{Pos: p, Name: ps.expect(IDENT).Text}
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
		f.Type = ps.typeExpr()
		d.Fields = append(d.Fields, f)
		if ps.at(COMMA) {
			ps.next()
		} else if !ps.at(NEWLINE) && !ps.at(RBRACE) {
			ps.fail(ps.tok().Pos, "separa los campos con fin de línea o ;")
		}
		ps.skipNewlines()
	}
	ps.expect(RBRACE)
	return d
}

func (ps *parser) headExpr() Expr {
	old := ps.noStructLit
	ps.noStructLit = true
	defer func() { ps.noStructLit = old }()
	return ps.expr()
}

func (ps *parser) typeExpr() *TypeExpr {
	te := &TypeExpr{Pos: ps.tok().Pos}
	if ps.at(AND) || ps.at(MUL) {
		te.Mark = ps.next().Text
	}
	if ps.at(LBRACE) {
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
		ps.next()
		ps.skipNewlines()
		te.Elem = ps.typeExpr()
		ps.skipNewlines()
		ps.expect(RBRACK)
	} else {
		te.Name = ps.expect(IDENT).Text
	}
	if ps.at(QUESTION) {
		ps.next()
		te.Optional = true
	}
	return te
}

func (ps *parser) block() *Block {
	b := &Block{Pos: ps.expect(LBRACE).Pos}
	for {
		ps.skipNewlines()
		if ps.at(RBRACE) || ps.at(EOF) {
			break
		}
		start := ps.p
		ps.guard(func() {
			s := ps.stmt()
			b.Stmts = append(b.Stmts, s)
			if !ps.at(NEWLINE) && !ps.at(RBRACE) {
				t := ps.tok()
				ps.fail(t.Pos, "esperaba fin de línea, encontré %s", describe(t))
			}
		})
		if ps.p == start {
			ps.next()
		}
	}
	b.End = ps.expect(RBRACE).Pos
	b.Rescue = ps.rescue()
	return b
}

func (ps *parser) stmt() Stmt {
	t := ps.tok()
	switch t.Kind {
	case SWITCH:
		return ps.switchExpr()
	case IF:
		return ps.ifStmt()
	case FOR:
		return ps.forStmt()
	case RETURN:
		ps.next()
		r := &ReturnStmt{Pos: t.Pos, Label: t.Label, Function: t.HasLabel && t.Label == ""}
		if !ps.at(NEWLINE) && !ps.at(RBRACE) {
			if ps.at(LBRACE) && ps.looksGroup() {
				r.Value = &BraceValue{Pos: ps.tok().Pos, Group: ps.groupLit().(*GroupLit)}
			} else {
				r.Value = ps.expr()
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
		return &DeferStmt{Pos: t.Pos, Label: t.Label, Function: t.HasLabel && t.Label == "", Body: ps.block()}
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
					ps.fail(ps.tok().Pos, "todavía no: destructuring anidado")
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
	case ASSIGN, ADD_ASSIGN, SUB_ASSIGN, MUL_ASSIGN, QUO_ASSIGN, REM_ASSIGN:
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
			ps.fail(ps.tok().Pos, "todavía no: declarar sin valor; escribe %s: %s = …", d.Name, d.Type.Name)
		}
		ps.next()
	} else {
		ps.expect(DEFINE)
	}
	d.Value = ps.expr()
	return d
}

// afterNewlines: ¿el siguiente token después de fines de línea es k?
func (ps *parser) afterNewlines(k Kind) bool {
	i := ps.p
	for i < len(ps.toks) && ps.toks[i].Kind == NEWLINE {
		i++
	}
	return i < len(ps.toks) && ps.toks[i].Kind == k
}

func (ps *parser) ifStmt() *IfStmt {
	t := ps.next()
	s := &IfStmt{Pos: t.Pos, Label: t.Label}
	s.Cond = ps.headExpr()
	s.Then = ps.branchBlock()
	switch {
	case ps.afterNewlines(ELIF):
		ps.skipNewlines()
		s.Else = ps.ifStmt() // elif se lee como if
	case ps.afterNewlines(ELSE):
		ps.skipNewlines()
		ps.next()
		if ps.at(IF) {
			ps.fail(ps.tok().Pos, "en zerulean es 'elif', no 'else if'")
		}
		s.Else = ps.branchBlock()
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
	switch {
	case ps.at(LBRACE):
		s.Kind = ForInfinite
	case ps.at(IDENT) && ps.peek(1) == IN:
		s.Kind = ForIn
		s.Value = ps.next().Text
		ps.next()
		s.Iter = ps.headExpr()
	case ps.at(IDENT) && ps.peek(1) == COMMA && ps.peek(2) == IDENT && ps.peek(3) == IN:
		s.Kind = ForIn
		s.Key = ps.next().Text
		ps.next()
		s.Value = ps.next().Text
		ps.next()
		s.Iter = ps.headExpr()
	default:
		s.Kind = ForCond
		s.Cond = ps.headExpr()
	}
	s.Body = ps.block()
	return s
}

// ---- expresiones ----

func (ps *parser) expr() Expr { return ps.ternary() }

func (ps *parser) ternary() Expr {
	c := ps.binary(1)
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
	case EQL, NEQ, LSS, LEQ, GTR, GEQ:
		return 4
	case ADD, SUB:
		return 5
	case MUL, QUO, REM:
		return 6
	}
	return 0
}

func (ps *parser) binary(min int) Expr {
	x := ps.unary()
	for {
		op := ps.tok()
		prec := precOf(op.Kind)
		if prec == 0 || prec < min {
			return x
		}
		ps.next()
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
	case SUB, NOT:
		ps.next()
		return &Unary{Pos: t.Pos, Op: t.Kind, X: ps.unary()}
	case CLONE:
		ps.next()
		return &CloneExpr{Pos: t.Pos, X: ps.unary()}
	}
	return ps.postfix(ps.primary())
}

func (ps *parser) postfix(x Expr) Expr {
	for {
		t := ps.tok()
		switch t.Kind {
		case LPAREN:
			ps.next()
			oldLit, oldMiddle := ps.noStructLit, ps.ternaryMiddle
			ps.noStructLit, ps.ternaryMiddle = false, false
			c := &Call{Pos: t.Pos, Fun: x}
			ps.skipNewlines()
			for !ps.at(RPAREN) {
				if ps.at(LBRACE) {
					c.Args = append(c.Args, ps.groupLit())
				} else {
					c.Args = append(c.Args, ps.expr())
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
			ps.next()
			oldLit, oldMiddle := ps.noStructLit, ps.ternaryMiddle
			ps.noStructLit, ps.ternaryMiddle = false, false
			ps.skipNewlines()
			at := ps.expr()
			ps.skipNewlines()
			ps.expect(RBRACK)
			ps.noStructLit, ps.ternaryMiddle = oldLit, oldMiddle
			x = &Index{Pos: t.Pos, X: x, At: at}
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
				ps.fail(ps.tok().Pos, "todavía no: acceso posicional a tuplas")
			}
			chained := false
			if prior, ok := x.(*Selector); ok {
				chained = prior.Optional
			}
			x = &Selector{Pos: t.Pos, X: x, Name: ps.expect(IDENT).Text, Optional: chained}
		case COLON:
			id, ok := x.(*Ident)
			if !ok || ps.peek(1) != IDENT || ps.peek(2) != LPAREN || (ps.ternaryMiddle && !ps.structNames[id.Name]) {
				return x
			}
			ps.next()
			x = &Selector{Pos: t.Pos, X: x, Name: ps.expect(IDENT).Text, Associated: true}
		default:
			return x
		}
	}
}

func (ps *parser) primary() Expr {
	t := ps.tok()
	switch t.Kind {
	case IF:
		x := ps.ifStmt()
		return &IfExpr{Pos: t.Pos, If: x}
	case RAISE:
		ps.next()
		return &RaiseExpr{Pos: t.Pos, X: ps.expr()}
	case CHECKED:
		ps.next()
		return &CheckedExpr{Pos: t.Pos, Label: t.Label, Body: ps.block()}
	case HASH:
		ps.next()
		name := ps.expect(IDENT).Text
		b := ps.block()
		b.Label = name
		return &BlockExpr{Pos: t.Pos, Body: b}
	case SWITCH:
		return ps.switchExpr()
	case IDENT:
		ps.next()
		if ps.at(LBRACE) && !ps.noStructLit {
			return ps.structLit(t)
		}
		return &Ident{Pos: t.Pos, Name: t.Text}
	case INT:
		ps.next()
		return &IntLit{Pos: t.Pos, Text: t.Text, Suffix: t.Suffix}
	case FLOAT:
		ps.next()
		return &FloatLit{Pos: t.Pos, Text: t.Text, Suffix: t.Suffix}
	case TRUE, FALSE:
		ps.next()
		return &BoolLit{Pos: t.Pos, Value: t.Kind == TRUE}
	case NIL:
		ps.next()
		return &NilLit{Pos: t.Pos}
	case STRING:
		ps.next()
		return &StringLit{Pos: t.Pos, Parts: ps.stringParts(t.Text, Pos{t.Pos.Line, t.Pos.Col + 1})}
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
		ps.next()
		ps.skipNewlines()
		oldLit, oldMiddle := ps.noStructLit, ps.ternaryMiddle
		ps.noStructLit, ps.ternaryMiddle = false, false
		var x Expr
		if ps.at(LBRACE) {
			x = ps.groupLit()
		} else {
			x = ps.expr()
		}
		ps.noStructLit, ps.ternaryMiddle = oldLit, oldMiddle
		ps.skipNewlines()
		if ps.at(COMMA) {
			ps.fail(t.Pos, "todavía no: tuplas con paréntesis y destructuring anidado")
		}
		ps.expect(RPAREN)
		return &Paren{Pos: t.Pos, X: x}
	}
	ps.fail(t.Pos, "esperaba una expresión, encontré %s", describe(t))
	return nil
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

// stringParts separa "hola {name}!" en partes. raw es el contenido sin comillas y
// start la posición de su primer byte.
func (ps *parser) stringParts(raw string, start Pos) []StrPart {
	var parts []StrPart
	var lit strings.Builder
	flush := func() {
		if lit.Len() > 0 {
			parts = append(parts, StrPart{Lit: lit.String()})
			lit.Reset()
		}
	}
	at := func(i int) Pos { return Pos{start.Line, start.Col + i} }
	for i := 0; i < len(raw); {
		c := raw[i]
		switch {
		case c == '\\' && i+1 < len(raw):
			switch raw[i+1] {
			case 'n':
				lit.WriteByte('\n')
			case 't':
				lit.WriteByte('\t')
			case 'r':
				lit.WriteByte('\r')
			case '0':
				lit.WriteByte(0)
			case '\\', '"', '{', '}':
				lit.WriteByte(raw[i+1])
			default:
				*ps.errs = append(*ps.errs, Error{Pos: at(i), Msg: fmt.Sprintf("escape desconocido \\%c", raw[i+1])})
			}
			i += 2
		case c == '{' && i+1 < len(raw) && raw[i+1] == '{':
			lit.WriteByte('{')
			i += 2
		case c == '}' && i+1 < len(raw) && raw[i+1] == '}':
			lit.WriteByte('}')
			i += 2
		case c == '{':
			j := matchBrace(raw, i)
			if j < 0 {
				*ps.errs = append(*ps.errs, Error{Pos: at(i), Msg: "{ sin cerrar en el string (para una llave literal usa {{)"})
				return parts
			}
			flush()
			inner := raw[i+1 : j]
			if strings.TrimSpace(inner) == "" {
				*ps.errs = append(*ps.errs, Error{Pos: at(i), Msg: "interpolación vacía {}"})
			} else {
				toks := Lex(inner, at(i+1), ps.errs)
				sub := &parser{toks: toks, errs: ps.errs, structNames: ps.structNames}
				func() {
					defer func() {
						if r := recover(); r != nil {
							if _, ok := r.(bail); !ok {
								panic(r)
							}
						}
					}()
					e := sub.expr()
					sub.skipNewlines()
					if !sub.at(EOF) {
						sub.fail(sub.tok().Pos, "sobra %s dentro de {…}", describe(sub.tok()))
					}
					parts = append(parts, StrPart{Expr: e})
				}()
			}
			i = j + 1
		case c == '}':
			*ps.errs = append(*ps.errs, Error{Pos: at(i), Msg: "} suelto en el string (para una llave literal usa }})"})
			i++
		default:
			lit.WriteByte(c)
			i++
		}
	}
	flush()
	return parts
}

// matchBrace devuelve el índice de la } que cierra la { en i, o -1.
func matchBrace(s string, i int) int {
	depth := 0
	for j := i; j < len(s); j++ {
		switch s[j] {
		case '{':
			depth++
		case '}':
			depth--
			if depth == 0 {
				return j
			}
		case '"':
			for j++; j < len(s) && s[j] != '"'; j++ {
				if s[j] == '\\' {
					j++
				}
			}
		}
	}
	return -1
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

func (ps *parser) switchExpr() *SwitchExpr {
	t := ps.expect(SWITCH)
	x := &SwitchExpr{Pos: t.Pos, Label: t.Label}
	x.Subject = ps.headExpr()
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
			b.Keys = append(b.Keys, ps.expr())
			for ps.at(COMMA) {
				ps.next()
				ps.skipNewlines()
				b.Keys = append(b.Keys, ps.expr())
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
			ps.fail(ps.tok().Pos, "separa las ramas con fin de línea o ;")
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
	ps.expect(LPAREN)
	n := ps.expect(IDENT)
	ps.expect(RPAREN)
	return &Rescue{Pos: t.Pos, Name: n.Text, Body: ps.block()}
}
func (ps *parser) branchBlock() *Block {
	if !ps.at(ARROW) {
		return ps.block()
	}
	ps.next()
	x := ps.expr()
	return &Block{Pos: x.ExprPos(), End: x.ExprPos(), Stmts: []Stmt{&ReturnStmt{Pos: x.ExprPos(), Value: x}}}
}
