// Package syntax: lexer, AST y parser de zerulean.
package syntax

import (
	"fmt"
	"strconv"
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
	RUNE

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
	IDENTICAL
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
	{"===", IDENTICAL},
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
	FLOAT: "decimal", STRING: "text", RUNE: "rune",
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
	ContentPositions []Pos // source positions of string content after dedent
	Label            string
	HasLabel         bool
	Kind             Kind
	Text             string // nombre, dígitos, o contenido crudo de un string
	Suffix           string // sufijo numérico: i64, u8, f32…
	Pos              Pos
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
	if !utf8.ValidString(src) {
		for l.off < len(src) {
			_, n := utf8.DecodeRuneInString(src[l.off:])
			if n == 1 && src[l.off] >= 0x80 {
				l.errf(l.pos(), "el archivo no es UTF-8 válido")
				break
			}
			l.advance(n)
		}
		l.emit(EOF, "", l.pos())
		return l.toks
	}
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
	case IDENT, INT, FLOAT, STRING, RUNE, TRUE, FALSE, NIL, RETURN, BREAK, CONTINUE,
		RPAREN, RBRACK, RBRACE, QUESTION:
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
		case c == '"' || c == '`':
			l.lexString(p)
		case c == '\'':
			l.lexRune(p)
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
				if l.off < len(l.src) && l.src[l.off] == '#' && (k == RETURN || k == BREAK || k == CONTINUE || k == IF || k == ELIF || k == ELSE || k == SWITCH || k == FOR || k == DEFER || k == CHECKED || k == LOCK || k == ASYNC || k == THREAD) {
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
	"i8": true, "i16": true, "i32": true, "i64": true, "i128": true, "isize": true,
	"u8": true, "u16": true, "u32": true, "u64": true, "u128": true, "usize": true,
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
			l.errf(p, "sufijo numérico desconocido %q (usa i8…i128, isize, u8…u128, usize, f32, f64)", suffix)
			suffix = ""
		}
	}
	l.toks = append(l.toks, Token{Kind: kind, Text: text, Suffix: suffix, Pos: p})
}

// escape decodes one escape at i. Width is measured in source bytes.
func escape(src string, i int, runeLiteral bool) (string, int, string) {
	if i+1 >= len(src) {
		return "", 1, "escape sin terminar"
	}
	c := src[i+1]
	switch c {
	case 'n':
		return "\n", 2, ""
	case 't':
		return "\t", 2, ""
	case 'r':
		return "\r", 2, ""
	case '0':
		return "\x00", 2, ""
	case '\\', '"', '{', '}':
		return string(c), 2, ""
	case '\'':
		if runeLiteral {
			return "'", 2, ""
		}
	case 'x', 'u':
		digits := 2
		if c == 'u' {
			digits = 6
		}
		end := i + 2 + digits
		for j := i + 2; j < end; j++ {
			if j >= len(src) {
				return "", len(src) - i, fmt.Sprintf("\\%c necesita exactamente %d dígitos hexadecimales", c, digits)
			}
			if !strings.ContainsRune("0123456789abcdefABCDEF", rune(src[j])) {
				return "", j - i, fmt.Sprintf("\\%c necesita exactamente %d dígitos hexadecimales", c, digits)
			}
		}
		n, _ := strconv.ParseUint(src[i+2:end], 16, 32)
		if c == 'x' && n > 0x7f {
			return "", end - i, "\\x solo admite 00–7F: text siempre es UTF-8 válido"
		}
		if c == 'u' && !utf8.ValidRune(rune(n)) {
			return "", end - i, "\\u necesita un escalar Unicode válido (sin surrogates y hasta 10FFFF)"
		}
		return string(rune(n)), end - i, ""
	}
	return "", 2, fmt.Sprintf("escape desconocido \\%c", c)
}

func (l *lexer) lexRune(p Pos) {
	l.advance(1)
	var value strings.Builder
	closed := false
	for l.off < len(l.src) && l.src[l.off] != '\n' {
		c := l.src[l.off]
		if c == '\'' {
			l.advance(1)
			closed = true
			break
		}
		if c == '\\' {
			v, n, msg := escape(l.src, l.off, true)
			if msg != "" {
				l.errf(l.pos(), "%s", msg)
			}
			value.WriteString(v)
			l.advance(n)
		} else {
			r, n := utf8.DecodeRuneInString(l.src[l.off:])
			value.WriteRune(r)
			l.advance(n)
		}
	}
	if !closed {
		l.errf(p, "literal rune sin cerrar")
	}
	if utf8.RuneCountInString(value.String()) != 1 {
		l.errf(p, "un literal rune debe contener exactamente un escalar Unicode")
	}
	l.emit(RUNE, value.String(), p)
}

// lexString leaves escapes raw for the parser, validates them here, and records
// original byte positions so dedenting never shifts interpolation diagnostics.
func (l *lexer) lexString(p Pos) {
	delimiter := l.src[l.off]
	l.advance(1)
	start := l.off
	var positions []Pos
	for {
		if l.off >= len(l.src) || delimiter == '"' && l.src[l.off] == '\n' {
			l.errf(p, "text sin cerrar")
			l.emitString(l.src[start:l.off], positions, p, delimiter)
			return
		}
		c := l.src[l.off]
		if c == delimiter {
			l.emitString(l.src[start:l.off], positions, p, delimiter)
			l.advance(1)
			return
		}
		if c == '\\' {
			_, n, msg := escape(l.src, l.off, false)
			if msg != "" {
				l.errf(l.pos(), "%s", msg)
			}
			// Do not consume a closing quote or newline after an incomplete escape.
			n = min(n, len(l.src)-l.off)
			for j := 0; j < n; j++ {
				positions = append(positions, l.pos())
				l.advance(1)
			}
			continue
		}
		if c == '{' && l.off+1 < len(l.src) && l.src[l.off+1] == '{' || c == '}' && l.off+1 < len(l.src) && l.src[l.off+1] == '}' {
			l.errf(l.pos(), "usa \\{ y \\}")
			for j := 0; j < 2; j++ {
				positions = append(positions, l.pos())
				l.advance(1)
			}
			continue
		}
		if c == '{' {
			scan := l.src
			if delimiter == '"' {
				if end := strings.IndexByte(l.src[l.off:], '\n'); end >= 0 {
					scan = l.src[:l.off+end]
				}
			}
			end := matchBrace(scan, l.off)
			if end < 0 {
				l.errf(l.pos(), "{ sin cerrar en el text (para una llave literal usa \\{)")
				positions = append(positions, l.pos())
				l.advance(1)
				continue
			}
			// Lex the interpolation separately to validate nested literals and UTF-8.
			var nested []Error
			Lex(l.src[l.off+1:end], Pos{l.line, l.col + 1}, &nested)
			*l.errs = append(*l.errs, nested...)
			for l.off <= end {
				positions = append(positions, l.pos())
				l.advance(1)
			}
			continue
		}
		if c == '}' {
			l.errf(l.pos(), "} suelto en el text (para una llave literal usa \\})")
		}
		positions = append(positions, l.pos())
		l.advance(1)
	}
}

func (l *lexer) emitString(raw string, positions []Pos, p Pos, delimiter byte) {
	trailing := l.src[l.off:]
	if len(trailing) > 0 {
		trailing = trailing[1:]
	}
	if end := strings.IndexByte(trailing, '\n'); end >= 0 {
		trailing = trailing[:end]
	}
	if delimiter == '`' && strings.Trim(trailing, " \t\r") == "" {
		first := strings.IndexByte(raw, '\n')
		last := strings.LastIndexByte(raw, '\n')
		if first >= 0 && strings.Trim(raw[:first], " \t\r") == "" && strings.Trim(raw[last+1:], " \t\r") == "" {
			prefix := strings.TrimSuffix(raw[last+1:], "\r")
			if strings.Contains(prefix, " ") && strings.Contains(prefix, "\t") {
				l.errf(p, "la sangría del cierre no puede mezclar tabs y espacios")
			}
			var b strings.Builder
			var mapped []Pos
			// A single newline is both the opening and closing boundary.
			if last > first {
				end := last
				if end > 0 && raw[end-1] == '\r' {
					end--
				}
				for off := first + 1; off < end; {
					lineEnd := off
					for lineEnd < end && raw[lineEnd] != '\n' {
						lineEnd++
					}
					body := raw[off:lineEnd]
					n := len(prefix)
					if strings.HasPrefix(body, prefix) {
						off += n
					} else if strings.Trim(body, " \t\r") == "" {
						off = lineEnd
					} else {
						l.errf(positions[off], "la línea tiene menos sangría que el cierre o no coincide con su prefijo")
					}
					b.WriteString(raw[off:lineEnd])
					mapped = append(mapped, positions[off:lineEnd]...)
					if lineEnd < end {
						b.WriteByte('\n')
						mapped = append(mapped, positions[lineEnd])
					}
					off = lineEnd + 1
				}
			}
			raw, positions = b.String(), mapped
		}
	}
	l.toks = append(l.toks, Token{Kind: STRING, Text: raw, Pos: p, ContentPositions: positions})
}
