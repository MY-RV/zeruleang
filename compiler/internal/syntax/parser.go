package syntax

import (
	"fmt"
)

type parser struct {
	source             string
	spans              map[Pos]expressionSpan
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
	mathNamespaces     map[string]bool
}

// bail corta el statement actual tras un error de sintaxis.
type bail struct{}

// Parse lee un archivo completo.
func Parse(src string) (*File, []Error) {
	f, _, errs := ParseWithTokens(src)
	return f, errs
}

// ParseWithTokens devuelve también los tokens exteriores para el índice del editor.
// Los nombres de tipos del preludio ayudan a distinguir Tipo:metodo() de un ternario.
func ParseWithTokens(src string, preludeTypes ...string) (*File, []Token, []Error) {
	var errs []Error
	parts := make(interpolations)
	toks := lex(src, Pos{1, 1}, &errs, parts)
	f := parseTokens(src, toks, parts, &errs, preludeTypes...)
	f.source = src
	return f, toks, errs
}

func parseTokens(src string, toks []Token, parts interpolations, errs *[]Error, preludeTypes ...string) *File {
	ps := &parser{source: src, toks: toks, errs: errs, structNames: map[string]bool{}, stringsByPos: parts}
	for _, name := range preludeTypes {
		ps.structNames[name] = true
	}
	for i := 0; i+1 < len(toks); i++ {

		if (toks[i].Kind == STRUCT || toks[i].Kind == ENUM) && toks[i+1].Kind == IDENT {
			ps.structNames[toks[i+1].Text] = true
		}
	}
	for i, t := range toks {
		if t.Kind != IMPORT && t.Kind != EXTEND {
			continue
		}
		j := i + 1
		for ; j < len(toks) && toks[j].Kind != FROM && toks[j].Kind != EOF; j++ {
			if toks[j].Kind == IDENT {
				ps.structNames[toks[j].Text] = true
			}
		}
		if t.Kind == IMPORT && j+1 < len(toks) && toks[j].Kind == FROM {
			ps.recordMathNamespace(toks[j+1], toks[i+1:j])
		}
	}
	ps.spans = make(map[Pos]expressionSpan)
	f := ps.file()
	f.spans = ps.spans
	return f
}

func (ps *parser) tok() Token { return ps.toks[ps.p] }

func (ps *parser) peek(n int) Kind {
	if ps.p+n < len(ps.toks) {
		return ps.toks[ps.p+n].Kind
	}
	return EOF
}

func (ps *parser) peekToken(n int) Token {
	if ps.p+n < len(ps.toks) {
		return ps.toks[ps.p+n]
	}
	return Token{Kind: EOF}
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
	ps.fail(p, "Zerulean uses 'match' in place of 'switch'")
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
		ps.fail(t.Pos, "expected %s, found %s", k, describe(t))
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
				ps.fail(ps.tok().Pos, "Zerulean does not use export; mark the declaration with itn or pub")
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
			// El = distingue una variable tipada de un método asociado Tipo:nombre(…).
			if ps.at(IDENT) && (ps.peek(1) == DEFINE || ps.typedNameBefore(ASSIGN)) {
				f.Globals = append(f.Globals, &GlobalDecl{DeclStmt: ps.decl(), Vis: vis, Attrs: attrs})
				return
			}
			if len(attrs) > 0 {
				switch ps.tok().Kind {
				case IDENT, LSS, AND, MUL:
				default:
					ps.fail(attrs[0].Pos, "an attribute must precede a declaration")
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
