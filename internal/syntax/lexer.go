// Package syntax: lexer, AST y parser de zerulean.
package syntax

import (
	"fmt"
	"strings"
	"unicode"
	"unicode/utf8"
)

// Pos es línea y columna (1-based; la columna cuenta bytes).
type Pos struct{ Line, Col int }

func (p Pos) String() string { return fmt.Sprintf("%d:%d", p.Line, p.Col) }

type Severity string

const Warning Severity = "warning"

// Error es un diagnóstico con posición; la severidad vacía conserva error.
type Error struct {
	Severity Severity
	File     string
	Pos      Pos
	Msg      string
}

func (e Error) Error() string { return e.Pos.String() + ": " + e.Msg }

type Kind int

const (
	EOF Kind = iota
	NEWLINE
	IDENT
	INT
	FLOAT
	STRING

	// palabras clave
	STRUCT
	ENUM
	SWITCH
	IF
	ELIF
	ELSE
	FOR
	IN
	RETURN
	BREAK
	CONTINUE
	TRUE
	FALSE
	NIL
	CLONE
	PUB
	PRV
	LOC
	ITN
	IMPORT
	FROM
	AS
	EXPORT
	RAISE
	RESCUE
	DEFER
	CHECKED
	LOCK
	ASYNC
	THREAD
	YIELD

	// puntuación
	LPAREN
	RPAREN
	LBRACE
	RBRACE
	LBRACK
	RBRACK
	COMMA
	COLON
	DEFINE
	ASSIGN
	ADD_ASSIGN
	SUB_ASSIGN
	MUL_ASSIGN
	QUO_ASSIGN
	REM_ASSIGN
	ADD
	SUB
	MUL
	QUO
	REM
	EQL
	NEQ
	LSS
	LEQ
	GTR
	GEQ
	LAND
	LOR
	NOT
	QUESTION
	COALESCE
	DOT
	RANGE
	RANGE_INCL
	HASH
	ARROW
	AND
	OR
	XOR
	SHL
	SHR
	AND_ASSIGN
	OR_ASSIGN
	XOR_ASSIGN
	SHL_ASSIGN
	SHR_ASSIGN
	EXTEND
)

const PIPE Kind = OR

var keywords = map[string]Kind{
	"yield": YIELD, "async": ASYNC, "thread": THREAD, "raise": RAISE, "rescue": RESCUE, "defer": DEFER, "checked": CHECKED, "lock": LOCK,
	"struct": STRUCT, "enum": ENUM, "switch": SWITCH,
	"if": IF, "elif": ELIF, "else": ELSE, "for": FOR, "in": IN,
	"return": RETURN, "break": BREAK, "continue": CONTINUE,
	"true": TRUE, "false": FALSE, "nil": NIL, "clone": CLONE,
	"extend": EXTEND, "import": IMPORT, "from": FROM, "as": AS, "export": EXPORT,
	"pub": PUB, "prv": PRV, "loc": LOC, "itn": ITN,
}

// Ordenados de más largo a más corto.
var puncts = []struct {
	s string
	k Kind
}{
	{"..=", RANGE_INCL},
	{"<<=", SHL_ASSIGN}, {">>=", SHR_ASSIGN}, {"<<", SHL}, {">>", SHR}, {"&=", AND_ASSIGN}, {"|=", OR_ASSIGN}, {"^=", XOR_ASSIGN},
	{":=", DEFINE}, {"+=", ADD_ASSIGN}, {"-=", SUB_ASSIGN}, {"*=", MUL_ASSIGN},
	{"/=", QUO_ASSIGN}, {"%=", REM_ASSIGN}, {"==", EQL}, {"!=", NEQ}, {"<=", LEQ},
	{">=", GEQ}, {"&&", LAND}, {"||", LOR}, {"..", RANGE}, {"=>", ARROW}, {"??", COALESCE},
	{"(", LPAREN}, {")", RPAREN}, {"{", LBRACE}, {"}", RBRACE}, {"[", LBRACK},
	{"]", RBRACK}, {",", COMMA}, {":", COLON}, {"=", ASSIGN}, {"+", ADD}, {"-", SUB},
	{"*", MUL}, {"/", QUO}, {"%", REM}, {"<", LSS}, {">", GTR}, {"!", NOT},
	{"|", OR}, {"^", XOR}, {"?", QUESTION}, {".", DOT}, {"#", HASH}, {"&", AND},
}

var kindNames = map[Kind]string{
	EOF: "fin de archivo", NEWLINE: "fin de línea", IDENT: "nombre", INT: "entero",
	FLOAT: "decimal", STRING: "string",
}

func (k Kind) String() string {
	if s, ok := kindNames[k]; ok {
		return s
	}
	for w, kk := range keywords {
		if kk == k {
			return "'" + w + "'"
		}
	}
	for _, p := range puncts {
		if p.k == k {
			return "'" + p.s + "'"
		}
	}
	return fmt.Sprintf("token(%d)", int(k))
}

type Token struct {
	Label    string
	HasLabel bool
	Kind     Kind
	Text     string // nombre, dígitos, o contenido crudo de un string
	Suffix   string // sufijo numérico: i64, u8, f32…
	Pos      Pos
}

type lexer struct {
	src       string
	off       int
	line, col int
	toks      []Token
	errs      *[]Error
}

// Lex convierte src en tokens. start es la posición del primer byte (para strings
// interpolados). Inserta NEWLINE al final de línea como Go.
func Lex(src string, start Pos, errs *[]Error) []Token {
	l := &lexer{src: src, line: start.Line, col: start.Col, errs: errs}
	l.run()
	return l.toks
}

func (l *lexer) pos() Pos { return Pos{l.line, l.col} }

func (l *lexer) errf(p Pos, f string, a ...any) {
	*l.errs = append(*l.errs, Error{Pos: p, Msg: fmt.Sprintf(f, a...)})
}

func (l *lexer) advance(n int) {
	for i := 0; i < n && l.off < len(l.src); i++ {
		if l.src[l.off] == '\n' {
			l.line++
			l.col = 1
		} else {
			l.col++
		}
		l.off++
	}
}

func (l *lexer) emit(k Kind, text string, p Pos) {
	l.toks = append(l.toks, Token{Kind: k, Text: text, Pos: p})
}

func (l *lexer) needSemi() bool {
	if len(l.toks) == 0 {
		return false
	}
	switch l.toks[len(l.toks)-1].Kind {
	case IDENT, INT, FLOAT, STRING, TRUE, FALSE, NIL, RETURN, BREAK, CONTINUE,
		RPAREN, RBRACK, RBRACE:
		return true
	}
	return false
}

func (l *lexer) run() {
	for {
		for l.off < len(l.src) && (l.src[l.off] == ' ' || l.src[l.off] == '\t' || l.src[l.off] == '\r') {
			l.advance(1)
		}
		if l.off >= len(l.src) {
			if l.needSemi() {
				l.emit(NEWLINE, "", l.pos())
			}
			l.emit(EOF, "", l.pos())
			return
		}
		p := l.pos()
		c := l.src[l.off]
		rest := l.src[l.off:]
		switch {
		case c == ';':
			l.emit(NEWLINE, "", p)
			l.advance(1)
		case c == '\n':
			if l.needSemi() {
				l.emit(NEWLINE, "", p)
			}
			l.advance(1)
		case strings.HasPrefix(rest, "//"):
			for l.off < len(l.src) && l.src[l.off] != '\n' {
				l.advance(1)
			}
		case strings.HasPrefix(rest, "/*"):
			end := strings.Index(rest[2:], "*/")
			if end < 0 {
				l.errf(p, "comentario /* sin cerrar")
				l.advance(len(rest))
				continue
			}
			body := rest[:end+4]
			if strings.Contains(body, "\n") && l.needSemi() {
				l.emit(NEWLINE, "", p)
			}
			l.advance(len(body))
		case c == '"':
			l.lexString(p)
		case c >= '0' && c <= '9':
			l.lexNumber(p)
		case isIdentStart(rest):
			start := l.off
			for l.off < len(l.src) && isIdentPart(l.src[l.off:]) {
				_, sz := utf8.DecodeRuneInString(l.src[l.off:])
				l.advance(sz)
			}
			word := l.src[start:l.off]
			if k, ok := keywords[word]; ok {
				l.emit(k, word, p)
				if l.off < len(l.src) && l.src[l.off] == '#' && (k == RETURN || k == BREAK || k == CONTINUE || k == IF || k == SWITCH || k == FOR || k == DEFER || k == CHECKED || k == LOCK || k == ASYNC || k == THREAD) {
					l.advance(1)
					start := l.off
					for l.off < len(l.src) && isIdentPart(l.src[l.off:]) {
						_, sz := utf8.DecodeRuneInString(l.src[l.off:])
						l.advance(sz)
					}
					t := &l.toks[len(l.toks)-1]
					t.HasLabel, t.Label = true, l.src[start:l.off]
					if t.Label == "" && k != RETURN && k != DEFER {
						l.errf(p, "falta nombre después de %s#", word)
					}
					if t.Label != "" && !isIdentStart(t.Label) {
						l.errf(p, "la etiqueta debe empezar con una letra o _")
					}
				}
			} else {
				l.emit(IDENT, word, p)
			}
		default:
			matched := false
			for _, pu := range puncts {
				if strings.HasPrefix(rest, pu.s) {
					l.emit(pu.k, pu.s, p)
					l.advance(len(pu.s))
					matched = true
					break
				}
			}
			if !matched {
				r, sz := utf8.DecodeRuneInString(rest)
				l.errf(p, "carácter inesperado %q", r)
				l.advance(sz)
			}
		}
	}
}

func isIdentStart(s string) bool {
	r, _ := utf8.DecodeRuneInString(s)
	return r == '_' || unicode.IsLetter(r)
}

func isIdentPart(s string) bool {
	r, _ := utf8.DecodeRuneInString(s)
	return r == '_' || unicode.IsLetter(r) || unicode.IsDigit(r)
}

func isDigit(c byte) bool { return c >= '0' && c <= '9' }

var numSuffixes = map[string]bool{
	"i8": true, "i16": true, "i32": true, "i64": true,
	"u8": true, "u16": true, "u32": true, "u64": true, "usize": true,
	"f32": true, "f64": true,
}

func (l *lexer) lexNumber(p Pos) {
	start := l.off
	for l.off < len(l.src) && (isDigit(l.src[l.off]) || l.src[l.off] == '_') {
		l.advance(1)
	}
	kind := INT
	if l.off+1 < len(l.src) && l.src[l.off] == '.' && isDigit(l.src[l.off+1]) {
		kind = FLOAT
		l.advance(1)
		for l.off < len(l.src) && (isDigit(l.src[l.off]) || l.src[l.off] == '_') {
			l.advance(1)
		}
	}
	if l.off < len(l.src) && (l.src[l.off] == 'e' || l.src[l.off] == 'E') {
		j := l.off + 1
		if j < len(l.src) && (l.src[j] == '+' || l.src[j] == '-') {
			j++
		}
		if j < len(l.src) && isDigit(l.src[j]) {
			kind = FLOAT
			l.advance(j - l.off)
			for l.off < len(l.src) && isDigit(l.src[l.off]) {
				l.advance(1)
			}
		}
	}
	text := l.src[start:l.off]
	suffix := ""
	if l.off < len(l.src) && isIdentStart(l.src[l.off:]) {
		s := l.off
		for l.off < len(l.src) && isIdentPart(l.src[l.off:]) {
			l.advance(1)
		}
		suffix = l.src[s:l.off]
		if !numSuffixes[suffix] {
			l.errf(p, "sufijo numérico desconocido %q (usa i8…i64, u8…u64, f32, f64)", suffix)
			suffix = ""
		}
	}
	l.toks = append(l.toks, Token{Kind: kind, Text: text, Suffix: suffix, Pos: p})
}

// lexString lee "…". Dentro de {…} puede haber strings anidados: "a {f("x")} b".
func (l *lexer) lexString(p Pos) {
	l.advance(1) // "
	start := l.off
	depth := 0
	for {
		if l.off >= len(l.src) || l.src[l.off] == '\n' {
			l.errf(p, "string sin cerrar")
			l.emit(STRING, l.src[start:l.off], p)
			return
		}
		c := l.src[l.off]
		switch {
		case c == '\\':
			l.advance(2)
			continue
		case c == '{' && depth == 0 && l.off+1 < len(l.src) && l.src[l.off+1] == '{':
			l.advance(2)
			continue
		case c == '{':
			depth++
		case c == '}' && depth > 0:
			depth--
		case c == '"' && depth > 0:
			l.skipNested()
			continue
		case c == '"':
			l.emit(STRING, l.src[start:l.off], p)
			l.advance(1)
			return
		}
		l.advance(1)
	}
}

// skipNested salta un string anidado dentro de una interpolación.
func (l *lexer) skipNested() {
	l.advance(1)
	for l.off < len(l.src) && l.src[l.off] != '\n' {
		switch l.src[l.off] {
		case '\\':
			l.advance(2)
			continue
		case '"':
			l.advance(1)
			return
		}
		l.advance(1)
	}
}
