package syntax

import (
	"fmt"
	"math/big"
	"strings"
)

type parser struct {
	stringsByPos       interpolations
	toks               []Token
	misplacedAttrs     []Attr
	p                  int
	errs               *[]Error
	noStructLit        bool
	interfaceSignature bool
	ternaryMiddle      bool
	exprMode           exprMode
	structNames        map[string]bool
}

// bail corta el statement actual tras un error de sintaxis.
type bail struct{}

// Parse lee un archivo completo.
func Parse(src string) (*File, []Error) {
	f, _, errs := ParseWithTokens(src)
	return f, errs
}

// ParseWithTokens devuelve también los tokens exteriores para el índice del editor.
func ParseWithTokens(src string) (*File, []Token, []Error) {
	var errs []Error
	parts := make(interpolations)
	toks := lex(src, Pos{1, 1}, &errs, parts)
	f := parseTokens(toks, parts, &errs)
	return f, toks, errs
}

func parseTokens(toks []Token, parts interpolations, errs *[]Error) *File {
	ps := &parser{toks: toks, errs: errs, structNames: map[string]bool{}, stringsByPos: parts}
	for i := 0; i+1 < len(toks); i++ {

		if (toks[i].Kind == STRUCT || toks[i].Kind == ENUM) && toks[i+1].Kind == IDENT {
			ps.structNames[toks[i+1].Text] = true
		}
	}
	for i, t := range toks {
		if t.Kind != IMPORT && t.Kind != EXTEND {
			continue
		}
		for j := i + 1; j < len(toks) && toks[j].Kind != FROM && toks[j].Kind != EOF; j++ {
			if toks[j].Kind == IDENT {
				ps.structNames[toks[j].Text] = true
			}
		}
	}
	return ps.file()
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

func (ps *parser) legacySwitchAt(p Pos) {
	ps.fail(p, "en zerulean es 'match', no 'switch'")
}

func (ps *parser) tokIsLegacySwitchHeader() bool {
	if !ps.at(IDENT) || ps.tok().Text != "switch" {
		return false
	}
	switch ps.peek(1) {
	case LPAREN, DOT, DEFINE, COMMA, COLON, NOT, HASH, RPAREN, RBRACE, EOF, NEWLINE:
		return false
	default:
		return true
	}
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
			f.MisplacedAttrs = ps.misplacedAttrs
			return f
		}
		start := ps.p
		ps.guard(func() {
			attrs := ps.attrs()
			if ps.at(EOF) {
				ps.misplacedAttrs = append(ps.misplacedAttrs, attrs...)
				return
			}
			if ps.at(EXPORT) {
				ps.fail(ps.tok().Pos, "zerulean no usa export: marca la declaración con itn o pub")
			}
			if ps.at(IMPORT) || ps.at(EXTEND) {
				d := ps.importDecl()
				d.Attrs = attrs
				f.Imports = append(f.Imports, d)
				return
			}
			vis := ps.visibility()
			if ps.at(IDENT) && ps.tok().Text == "type" && ps.peek(1) == IDENT && ps.peek(2) == ASSIGN {
				t := ps.next()
				name := ps.expect(IDENT)
				ps.expect(ASSIGN)
				te := ps.typeExpr()
				f.Types = append(f.Types, &TypeDecl{Pos: t.Pos, Name: name.Text, Type: te, Vis: vis, Attrs: attrs})
				return
			}
			if ps.at(IDENT) && (ps.tok().Text == "interface" || ps.tok().Text == "explicit") {
				d := ps.interfaceDecl()
				d.Vis, d.Attrs = vis, attrs
				f.Interfaces = append(f.Interfaces, d)
				return
			}
			if ps.at(ENUM) {
				d := ps.enumDecl()
				d.Vis, d.Attrs = vis, attrs
				f.Enums = append(f.Enums, d)
				return
			}
			if ps.at(STRUCT) {
				d := ps.structDecl()
				d.Vis, d.Attrs = vis, attrs
				f.Structs = append(f.Structs, d)
				return
			}
			if ps.at(IDENT) && ps.peek(1) == NOT && ps.peek(2) == DEFINE {
				t := ps.next()
				ps.next()
				ps.next()
				f.Constants = append(f.Constants, &ConstDecl{Pos: t.Pos, Name: t.Text, Vis: vis, Value: ps.expr(), Attrs: attrs})
				return
			}
			if len(attrs) > 0 {
				switch ps.tok().Kind {
				case IDENT, LSS, AND, MUL:
				default:
					ps.fail(attrs[0].Pos, "un atributo debe ir delante de una declaración")
				}
			}
			if fd := ps.topDecl(vis); fd != nil {
				fd.Attrs = attrs
				f.Funcs = append(f.Funcs, fd)
			}
		})
		if ps.p == start {
			ps.next()
		}
	}
}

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
		fd.TypeParams = ps.typeParams()
	}
	for ps.at(LBRACK) && ps.peek(1) == RBRACK {
		ps.next()
		ps.next()
		t.Text += "[]"
	}
	if ps.at(DOT) || ps.at(COLON) {
		fd.Receiver = t.Text
		for _, tp := range fd.TypeParams {
			if len(tp.Constraints) > 0 {
				ps.fail(tp.Pos, "declara las constraints del receptor en el struct")
			}
			fd.ReceiverArgs = append(fd.ReceiverArgs, &TypeExpr{Pos: tp.Pos, Name: tp.Name})
		}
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

func unsafeDeclLevel(config Expr) UnsafeLevel {
	if config == nil {
		return UnsafeStructured
	}
	space, ok := withoutParens(config).(*GroupLit)
	if !ok || len(space.Fields) != 1 || space.Fields[0].Name != "level" {
		return ""
	}
	level, _ := UnsafeLevelLiteral(space.Fields[0].Value)
	return level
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
			d.Interfaces = append(d.Interfaces, &TypeExpr{Pos: ps.tok().Pos, Name: ps.expect(IDENT).Text})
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
		} else if !ps.at(NEWLINE) && !ps.at(RBRACE) {
			ps.fail(ps.tok().Pos, "separa los campos con fin de línea o ;")
		}
		ps.skipNewlines()
	}
	ps.expect(RBRACE)
	return fields
}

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
	if ps.at(IDENT) && ps.tok().Text == "ref" {
		ps.next()
		te.Ref = ps.typeAtom(beforeBody)
		return te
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
			if len(te.Elems) < 2 {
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
				ps.fail(t.Pos, "esperaba fin de línea, encontré %s", describe(t))
			}
		})
		if ps.p == start {
			ps.next()
		}
	}
	if ps.at(EOF) {
		b.End = ps.tok().Pos
		*ps.errs = append(*ps.errs, Error{Pos: b.End, Msg: "esperaba '}', encontré fin de archivo"})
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
		return ps.ifStmt()
	case FOR:
		return ps.forStmt()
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
				ps.fail(t.Pos, "defer necesita un bloque o una llamada")
			}
			s.Call, s.Rescue = call, ps.rescue()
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
	s.Type = ps.blockType()
	s.Then = ps.flowBody()
	switch {
	case ps.afterNewlines(ELIF):
		ps.skipNewlines()
		s.Else = ps.ifStmt() // elif se lee como if
	case ps.afterNewlines(ELSE):
		ps.skipNewlines()
		tag := ps.next().Label
		if ps.at(IF) {
			ps.fail(ps.tok().Pos, "en zerulean es 'elif', no 'else if'")
		}
		b := ps.flowBody()
		b.Label = tag
		s.Else = b
	}
	s.Rescue = ps.rescue()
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
	paren := ps.at(LPAREN) && (ps.peek(1) == RPAREN || ps.peek(1) == IDENT && (ps.peek(2) == IN || ps.peek(2) == COMMA))
	if paren {
		ps.next()
	}
	switch {
	case ps.at(LBRACE) || ps.at(RPAREN) || ps.at(ARROW) || ps.at(COLON) || ps.at(CHECKED) || ps.at(IF) || ps.at(FOR) || ps.at(ASYNC) || ps.at(THREAD):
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
	if paren {
		ps.expect(RPAREN)
	}
	s.Type = ps.blockType()
	s.Body = ps.flowBody()
	return s
}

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
	x := ps.unary()
	for {
		op := ps.tok()
		prec := precOf(op.Kind)
		if prec == 0 || prec < min {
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
			continue
		}
		if op.Kind == RANGE && (ps.at(RBRACK) || ps.at(LBRACE) && ps.noStructLit) {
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
			if ps.at(RANGE) {
				r := ps.next()
				at = &RangeExpr{Pos: r.Pos}
				if !ps.at(RBRACK) {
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
			if !ok || ps.peek(1) != IDENT || (ps.peek(2) != LPAREN && ps.peek(2) != LSS) || (ps.ternaryMiddle && !ps.structNames[root]) {
				return x
			}
			if app, yes := x.(*TypeApply); yes {
				app.X = &Ident{Pos: base.ExprPos(), Name: name}
			} else {
				x = &Ident{Pos: base.ExprPos(), Name: name}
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
	case LOCK:
		ps.next()
		s := &LockExpr{Pos: t.Pos, Label: t.Label}
		s.X, s.Options = ps.lockHeader()
		s.Type = ps.blockType()
		if ps.looksLockBindings() {
			s.As = ps.lockBindings()
		}
		ps.noBehaviorArrow("lock(x)")
		if ps.at(LBRACE) {
			s.Body = ps.block()
		} else {
			x := ps.postfix(ps.primary())
			s.Body = &Block{Pos: x.ExprPos(), End: x.ExprPos(), Stmts: []Stmt{&ExprStmt{Pos: x.ExprPos(), X: x}}}
		}
		return s
	case ASYNC, THREAD:
		ps.next()
		task := &TaskExpr{Pos: t.Pos, Thread: t.Kind == THREAD, Label: t.Label}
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
			if task.Thread {
				ps.noBehaviorArrow("thread")
			} else {
				ps.noBehaviorArrow("async")
			}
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
		case CHECKED, UNSAFE, HASH, ASYNC, THREAD, LOCK:
			task.Value = ps.primary()
		default:
			call, ok := ps.postfix(ps.primary()).(*Call)
			if !ok {
				ps.fail(t.Pos, "async y thread necesitan un bloque o una llamada")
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
				ps.fail(t.Pos, "checked necesita un bloque o una llamada")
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
	ps.fail(t.Pos, "esperaba una expresión, encontré %s", describe(t))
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
			*ps.errs = append(*ps.errs, Error{Pos: span.pos, Msg: "interpolación vacía {}"})
		} else {
			sub := &parser{toks: span.tokens, errs: ps.errs, structNames: ps.structNames, stringsByPos: ps.stringsByPos}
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
		ps.fail(ps.tok().Pos, "sobra %s dentro de {…}", describe(ps.tok()))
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
			if ps.typedBranch() {
				*ps.errs = append(*ps.errs, Error{Pos: b.Pos, Msg: "la rama de tipo conserva el nombre del valor; quita el nombre y los dos puntos"})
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
	name := "_"
	if ps.at(LPAREN) {
		ps.next()
		name = ps.expect(IDENT).Text
		ps.expect(RPAREN)
	}
	return &Rescue{Pos: t.Pos, Name: name, Body: ps.branchBlock()}
}
func (ps *parser) blockType() *TypeExpr {
	if !ps.at(COLON) {
		return nil
	}
	ps.next()
	return ps.typeExpr()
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

// noBehaviorArrow: los bloques de comportamiento (async, thread, defer, lock, checked) no llevan
// `=> expr`: su body es un bloque `{ … }` o una composición (Minor 2026-12-08).
func (ps *parser) noBehaviorArrow(word string) {
	if ps.at(ARROW) {
		ps.fail(ps.tok().Pos, "%s no lleva =>: escribe %s f(…) o %s { … }", word, word, word)
	}
}

// Flow headers compose with other headers, but direct calls need explicit syntax.
func (ps *parser) flowBody() *Block {
	switch ps.tok().Kind {
	case LBRACE, ARROW, IF, FOR, MATCH, ASYNC, THREAD, CHECKED, UNSAFE, LOCK, DEFER:
		return ps.branchBlock()
	}
	start := ps.p
	pos := ps.tok().Pos
	ps.postfix(ps.primary())
	var call strings.Builder
	for _, token := range ps.toks[start:ps.p] {
		call.WriteString(token.Text)
	}
	ps.fail(pos, "usa { %s } o => %s", call.String(), call.String())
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
			ps.fail(t.Pos, "el body necesita un bloque, una llamada o => expresión")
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
func (ps *parser) intLit() *IntLit {
	t := ps.expect(INT)
	// Conserva la escritura original en el token y usa base diez en el AST.
	if strings.HasPrefix(t.Text, "0x") {
		if n, ok := new(big.Int).SetString(t.Text, 0); ok {
			t.Text = n.String()
		}
	}
	return &IntLit{Pos: t.Pos, Text: t.Text, Suffix: t.Suffix}
}

func (ps *parser) typeParams() []*TypeParam {
	ps.expect(LSS)
	ps.skipNewlines()
	var out []*TypeParam
	for {
		t := ps.expect(IDENT)
		p := &TypeParam{Pos: t.Pos, Name: t.Text}
		if ps.at(COLON) {
			ps.next()
			p.Constraints = append(p.Constraints, ps.typeExpr())
			for ps.at(ADD) {
				ps.next()
				p.Constraints = append(p.Constraints, ps.typeExpr())
			}
		}
		out = append(out, p)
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
func (ps *parser) methodName() (string, bool) {
	if !ps.at(LBRACK) {
		return ps.expect(IDENT).Text, false
	}
	ps.next()
	t := ps.next()
	name := t.Text
	if t.Kind == LBRACK {
		ps.expect(RBRACK)
		name = "[]"
	} else if t.Kind != IDENT && precOf(t.Kind) == 0 && t.Kind != NOT {
		ps.fail(t.Pos, "protocolo desconocido; usa [text], [iterator] o un operador")
	}
	ps.expect(RBRACK)
	if name == "string" {
		ps.fail(t.Pos, "usa [text]: [string] ya no existe")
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
		return trial.receiverGenericPart()
	}
	return false
}
func (ps *parser) switchKey() Expr {
	i := 1
	for ps.at(IDENT) && ps.peek(i) == DOT && ps.peek(i+1) == IDENT {
		i += 2
	}
	if ps.at(LPAREN) || ps.at(IDENT) && (ps.peek(i) == LSS || ps.peek(i) == QUESTION || ps.peek(i) == LBRACK) {
		if t := ps.compoundTypeKey(); t != nil {
			return t
		}
	}
	return ps.expr()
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
	if len(errs) != 0 || !trial.at(ARROW) && !trial.at(COMMA) || !(t.Optional || len(t.Elems) > 0 || t.Elem != nil || len(t.Args) > 0) {
		return nil
	}
	ps.p, ps.toks = trial.p, trial.toks
	ps.misplacedAttrs = trial.misplacedAttrs
	return t
}

func (ps *parser) typedBranch() (ok bool) {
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
	return len(errs) == 0 && trial.at(ARROW)
}

func (ps *parser) receiverGenericPart() (ok bool) {
	defer func() {
		if r := recover(); r != nil {
			if _, yes := r.(bail); !yes {
				panic(r)
			}
			ok = false
		}
	}()
	ps.typeArgs()
	return ps.at(DOT) || ps.at(COLON)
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

func (ps *parser) looksTupleDestructure() bool {
	depth := 0
	for i := ps.p; i < len(ps.toks); i++ {
		switch ps.toks[i].Kind {
		case LPAREN:
			depth++
		case RPAREN:
			depth--
			if depth < 0 {
				return false
			}
		case DEFINE, ASSIGN:
			return depth == 0
		case IDENT, COMMA:
		default:
			return false
		}
	}
	return false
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

func (ps *parser) takeVariadic() bool {
	if ps.at(RANGE) && ps.peek(1) == DOT {
		ps.next()
		ps.next()
		return true
	}
	return false
}
