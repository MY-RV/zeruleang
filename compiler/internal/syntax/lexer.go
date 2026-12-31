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
	MATCH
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
	VOID
	CLONE
	REF
	IREF
	VREF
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
	UNSAFE
	LOCK
	ASYNC
	FIBER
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
	TILDE
	QUESTION
	COALESCE
	DOT
	RANGE
	RANGE_INCL
	HASH
	AT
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
	"yield": YIELD, "async": ASYNC, "fiber": FIBER, "thread": THREAD, "raise": RAISE, "rescue": RESCUE, "defer": DEFER, "checked": CHECKED, "unsafe": UNSAFE, "lock": LOCK,
	"struct": STRUCT, "enum": ENUM, "match": MATCH,
	"if": IF, "elif": ELIF, "else": ELSE, "for": FOR, "in": IN,
	"return": RETURN, "break": BREAK, "continue": CONTINUE,
	"true": TRUE, "false": FALSE, "nil": NIL, "void": VOID, "clone": CLONE, "ref": REF, "iref": IREF, "vref": VREF,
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
	{"*", MUL}, {"/", QUO}, {"%", REM}, {"<", LSS}, {">", GTR}, {"!", NOT}, {"~", TILDE},
	{"|", OR}, {"^", XOR}, {"?", QUESTION}, {".", DOT}, {"#", HASH}, {"&", AND}, {"@", AT},
}

var kindNames = map[Kind]string{
	EOF: "end of file", NEWLINE: "end of line", IDENT: "name", INT: "integer",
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
	Label     string
	HasLabel  bool
	quote     byte // delimitador de un STRING
	semicolon bool // NEWLINE explícito
	lineStart bool // HASH de '#[' precedido solo por sangría
	Kind      Kind
	Text      string // nombre, dígitos, o contenido crudo de un string
	Suffix    string // sufijo numérico: i64, u8, f32…
	Pos       Pos
}

// Los límites son índices de las llaves en Token.Text, ya sin sangría.
// La tabla se comparte con los lexers anidados y se descarta al terminar el parseo.
type interpolation struct {
	pos         Pos
	open, close int
	tokens      []Token
}

type interpolations map[Pos][]interpolation

type lexer struct {
	stringsByPos interpolations
	positions    []Pos // bytes de una interpolación, incluida la llave final para EOF
	src          string
	off          int
	line, col    int
	toks         []Token
	errs         *[]Error
}

// Lex convierte src en tokens. start es la posición del primer byte (para strings
// interpolados). Inserta NEWLINE al final de línea como Go.
func Lex(src string, start Pos, errs *[]Error) []Token {
	return lex(src, start, errs, nil)
}

func lex(src string, start Pos, errs *[]Error, parts interpolations) []Token {
	l := &lexer{src: src, line: start.Line, col: start.Col, errs: errs, stringsByPos: parts}
	if !utf8.ValidString(src) {
		for l.off < len(src) {
			_, n := utf8.DecodeRuneInString(src[l.off:])
			if n == 1 && src[l.off] >= 0x80 {
				l.errf(l.pos(), "file is not valid UTF-8")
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

func (l *lexer) pos() Pos {
	if l.positions != nil {
		return l.positions[l.off]
	}
	return Pos{l.line, l.col}
}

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
	case IDENT, INT, FLOAT, STRING, RUNE, TRUE, FALSE, NIL, VOID, RETURN, BREAK, CONTINUE,
		RPAREN, RBRACK, RBRACE, QUESTION, AT:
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
			l.toks = append(l.toks, Token{Kind: NEWLINE, Pos: p, semicolon: true})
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
				l.errf(p, "unclosed /* comment")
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
				if l.off < len(l.src) && l.src[l.off] == '#' && (k == RETURN || k == BREAK || k == CONTINUE || k == IF || k == ELIF || k == ELSE || k == MATCH || k == FOR || k == DEFER || k == CHECKED || k == LOCK || k == ASYNC || k == FIBER || k == THREAD) {
					l.advance(1)
					start := l.off
					for l.off < len(l.src) && isIdentPart(l.src[l.off:]) {
						_, sz := utf8.DecodeRuneInString(l.src[l.off:])
						l.advance(sz)
					}
					t := &l.toks[len(l.toks)-1]
					t.HasLabel, t.Label = true, l.src[start:l.off]
					if t.Label == "" && k != RETURN && k != DEFER {
						l.errf(p, "missing name after %s#", word)
					}
					if t.Label != "" && !isIdentStart(t.Label) {
						l.errf(p, "label must start with a letter or _")
					}
				}
			} else if word == "switch" {
				if l.off < len(l.src) && l.src[l.off] == '#' {
					l.errf(p, "Zerulean uses 'match' in place of 'switch'")
				}
				l.emit(IDENT, word, p)
			} else {
				l.emit(IDENT, word, p)
			}
		default:
			matched := false
			for _, pu := range puncts {
				if strings.HasPrefix(rest, pu.s) {
					l.emit(pu.k, pu.s, p)
					if pu.k == HASH && strings.HasPrefix(rest, "#[") {
						line := strings.LastIndexByte(l.src[:l.off], '\n') + 1
						l.toks[len(l.toks)-1].lineStart = strings.Trim(l.src[line:l.off], " \t\r") == ""
					}
					l.advance(len(pu.s))
					matched = true
					break
				}
			}
			if !matched {
				r, sz := utf8.DecodeRuneInString(rest)
				l.errf(p, "unexpected character %q", r)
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

func isHexDigit(c byte) bool {
	return isDigit(c) || c >= 'a' && c <= 'f' || c >= 'A' && c <= 'F'
}

var numSuffixes = map[string]bool{
	"i8": true, "i16": true, "i32": true, "i64": true, "i128": true, "isize": true,
	"byte": true, "u8": true, "u16": true, "u32": true, "u64": true, "u128": true, "usize": true,
	"f32": true, "f64": true,
}

func (l *lexer) lexNumber(p Pos) {
	start := l.off
	// 0byte es un cero con sufijo.
	if strings.HasPrefix(l.src[start:], "0b") && !strings.HasPrefix(l.src[start:], "0byte") {
		l.lexBinaryNumber(p)
		return
	}
	if strings.HasPrefix(l.src[start:], "0x") {
		l.lexHexNumber(p)
		return
	}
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
	suffix := l.scanNumberSuffix()
	if suffix != "" && !numSuffixes[suffix] {
		if kind == FLOAT {
			l.errf(p, "unknown numeric suffix %q; use f32 or f64", suffix)
		} else {
			l.errf(p, "unknown numeric suffix %q; use i8…i128, isize, byte, u8…u128, usize, f32 or f64", suffix)
		}
		suffix = ""
	}
	l.toks = append(l.toks, Token{Kind: kind, Text: text, Suffix: suffix, Pos: p})
}

func (l *lexer) lexHexNumber(p Pos) {
	start := l.off
	l.advance(2)
	for l.off < len(l.src) && (isHexDigit(l.src[l.off]) || l.src[l.off] == '_') {
		l.advance(1)
	}
	end := l.off
	suffix := l.scanNumberSuffix()
	// La b de byte se consume como dígito antes de encontrar el sufijo.
	if suffix == "yte" && l.src[end-1] == 'b' {
		end--
		suffix = "byte"
	}
	digits := l.src[start+2 : end]
	switch {
	case strings.HasPrefix(digits, "_") || strings.HasSuffix(digits, "_") || strings.Contains(digits, "__"):
		l.errf(p, "invalid separator in hexadecimal literal %q (use _ between digits)", l.src[start:l.off])
	case digits == "" || suffix != "" && !numSuffixes[suffix]:
		l.errf(p, "invalid hexadecimal literal %q", l.src[start:l.off])
	default:
		l.toks = append(l.toks, Token{Kind: INT, Text: l.src[start:end], Suffix: suffix, Pos: p})
		return
	}
	l.emit(INT, "0", p)
}

func (l *lexer) lexBinaryNumber(p Pos) {
	start := l.off
	l.advance(2)
	for l.off < len(l.src) && (isDigit(l.src[l.off]) || l.src[l.off] == '_') {
		l.advance(1)
	}
	end := l.off
	suffix := l.scanNumberSuffix()
	digits := l.src[start+2 : end]
	switch {
	case strings.HasPrefix(digits, "_") || strings.HasSuffix(digits, "_") || strings.Contains(digits, "__"):
		l.errf(p, "invalid separator in binary literal %q (use _ between digits)", l.src[start:l.off])
	case digits == "" || strings.Trim(digits, "01_") != "" || suffix != "" && !numSuffixes[suffix]:
		l.errf(p, "invalid binary literal %q", l.src[start:l.off])
	default:
		l.toks = append(l.toks, Token{Kind: INT, Text: l.src[start:end], Suffix: suffix, Pos: p})
		return
	}
	l.emit(INT, "0", p)
}

func (l *lexer) scanNumberSuffix() string {
	if l.off >= len(l.src) || !isIdentStart(l.src[l.off:]) {
		return ""
	}
	start := l.off
	for l.off < len(l.src) && isIdentPart(l.src[l.off:]) {
		_, sz := utf8.DecodeRuneInString(l.src[l.off:])
		l.advance(sz)
	}
	return l.src[start:l.off]
}

// escape decodes one escape at i. Width is measured in source bytes.
func escape(src string, i int, runeLiteral bool) (string, int, string) {
	if i+1 >= len(src) {
		return "", 1, "unterminated escape"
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
	case 'U':
		return "", 2, "unknown escape \\U; use \\u with six hexadecimal digits"
	case 'x', 'u':
		digits := 2
		if c == 'u' {
			digits = 6
		}
		end := i + 2 + digits
		const hex = "0123456789abcdefABCDEF"
		widthError := func(n int) (string, int, string) {
			return "", n, fmt.Sprintf("\\%c needs exactly %d hexadecimal digits", c, digits)
		}
		for j := i + 2; j < end; j++ {
			if j >= len(src) || !strings.ContainsRune(hex, rune(src[j])) {
				return widthError(j - i)
			}
		}
		if c != 'x' && end < len(src) && strings.ContainsRune(hex, rune(src[end])) {
			return widthError(end - i)
		}
		n, _ := strconv.ParseUint(src[i+2:end], 16, 32)
		if c == 'x' && n > 0x7f {
			return "", end - i, "\\x only accepts 00–7F: text is always valid UTF-8"
		}
		if c != 'x' && !utf8.ValidRune(rune(n)) {
			return "", end - i, fmt.Sprintf("\\%c needs a valid Unicode scalar (no surrogates, at most 10FFFF)", c)
		}
		return string(rune(n)), end - i, ""
	}
	return "", 2, fmt.Sprintf("unknown escape \\%c", c)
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
		l.errf(p, "unclosed rune literal")
	}
	if utf8.RuneCountInString(value.String()) != 1 {
		l.errf(p, "a rune literal must contain exactly one Unicode scalar")
	}
	l.emit(RUNE, value.String(), p)
}

// lexString leaves escapes raw for the parser, validates them here, and records
// original byte positions so dedenting never shifts interpolation diagnostics.
func (l *lexer) lexString(p Pos) {
	delimiter := l.src[l.off]
	indent := 0
	if delimiter == '`' {
		line := l.src[strings.LastIndexByte(l.src[:l.off], '\n')+1 : l.off]
		indent = len(line) - len(strings.TrimLeft(line, " \t"))
	}
	l.advance(1)
	start := l.off
	var positions []Pos
	var spans []interpolation
	consume := func(n int) {
		if delimiter == '"' {
			l.advance(n)
			return
		}
		for j := 0; j < n; j++ {
			positions = append(positions, l.pos())
			l.advance(1)
		}
	}
	var scan string
	for {
		if l.off >= len(l.src) || delimiter == '"' && l.src[l.off] == '\n' {
			l.errf(p, "unclosed text literal")
			l.emitString(l.src[start:l.off], positions, spans, p, delimiter, indent)
			return
		}
		c := l.src[l.off]
		if c == delimiter {
			l.emitString(l.src[start:l.off], positions, spans, p, delimiter, indent)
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
			consume(n)
			continue
		}
		if c == '{' && l.off+1 < len(l.src) && l.src[l.off+1] == '{' || c == '}' && l.off+1 < len(l.src) && l.src[l.off+1] == '}' {
			l.errf(l.pos(), "use \\{ and \\}")
			consume(2)
			continue
		}
		if c == '{' {
			if scan == "" {
				scan = l.src
				if delimiter == '"' {
					if end := strings.IndexByte(l.src[l.off:], '\n'); end >= 0 {
						scan = l.src[:l.off+end]
					}
				}
			}
			end := matchBrace(scan, l.off)
			if end < 0 {
				l.errf(l.pos(), "unclosed { in text (use \\{ for a literal brace)")
				consume(1)
				continue
			}
			spans = append(spans, interpolation{pos: l.pos(), open: l.off - start, close: end - start})
			consume(end - l.off + 1)
			continue
		}
		if c == '}' {
			l.errf(l.pos(), "unmatched } in text (use \\} for a literal brace)")
		}
		consume(1)
	}
}

func (l *lexer) emitString(raw string, positions []Pos, spans []interpolation, p Pos, delimiter byte, indent int) {
	if first := strings.IndexByte(raw, '\n'); delimiter == '`' && first >= 0 {
		original := positions
		raw, positions = l.dedentString(raw, positions, first, indent)
		// Quitar sangría solo elimina blancos. Las llaves sobreviven en orden.
		cursor := 0
		locate := func(pos Pos) int {
			for positions[cursor] != pos {
				cursor++
			}
			return cursor
		}
		for i, span := range spans {
			spans[i].open = locate(original[span.open])
			spans[i].close = locate(original[span.close])
		}
	}
	for i, span := range spans {
		// La fuente ya pasó la validación UTF-8. El sublexer comparte las
		// posiciones originales y emite EOF en la llave de cierre.
		start := span.open + 1
		sub := lexer{
			src: raw[start:span.close], line: span.pos.Line, col: span.pos.Col + 1,
			toks: make([]Token, 0, 3), // Una expresión simple, NEWLINE y EOF.
			errs: l.errs, stringsByPos: l.stringsByPos,
		}
		if positions != nil {
			sub.positions = positions[start : span.close+1]
		}
		sub.run()
		spans[i].tokens = sub.toks
	}
	if len(spans) > 0 && l.stringsByPos != nil {
		l.stringsByPos[p] = spans
	}
	l.toks = append(l.toks, Token{Kind: STRING, Text: raw, Pos: p, quote: delimiter})
}

func (l *lexer) dedentString(raw string, positions []Pos, first, indent int) (string, []Pos) {
	end := len(raw)
	last := strings.LastIndexByte(raw, '\n')
	if strings.Trim(raw[last+1:], " \t\r") == "" {
		end = last
		if end > 0 && raw[end-1] == '\r' {
			end--
		}
	}
	var b strings.Builder
	var mapped []Pos
	if strings.Trim(raw[:first], " \t\r") != "" {
		start := min(first+1, end)
		b.WriteString(raw[:start])
		mapped = append(mapped, positions[:start]...)
	}
	for off := first + 1; off < end; {
		lineEnd := end
		if next := strings.IndexByte(raw[off:end], '\n'); next >= 0 {
			lineEnd = off + next
		}
		body := raw[off:lineEnd]
		n := len(body) - len(strings.TrimLeft(body, " \t"))
		if n >= indent {
			off += indent
		} else if strings.Trim(body, " \t\r") == "" {
			off = lineEnd
		} else {
			*l.errs = append(*l.errs, Error{
				Pos: positions[off], Severity: Warning,
				Msg: "line is indented less than the opening; align it with the first line",
			})
			off += n
		}
		offEnd := min(lineEnd+1, end)
		b.WriteString(raw[off:offEnd])
		mapped = append(mapped, positions[off:offEnd]...)
		off = offEnd
	}
	return b.String(), mapped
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
		case '"', '\'', '`':
			j = quotedEnd(s, j)
			if j < 0 {
				return -1
			}
		case '/':
			if j+1 < len(s) && s[j+1] == '/' {
				for j < len(s) && s[j] != '\n' {
					j++
				}
			}
			if j+1 < len(s) && s[j+1] == '*' {
				end := strings.Index(s[j+2:], "*/")
				if end < 0 {
					return -1
				}
				j += end + 3
			}
		}
	}
	return -1
}

// quotedEnd skips a nested literal, including interpolations of its own.
func quotedEnd(s string, start int) int {
	delimiter := s[start]
	for j := start + 1; j < len(s); j++ {
		if s[j] == '\\' {
			j++
			continue
		}
		if s[j] == delimiter {
			return j
		}
		if s[j] == '{' && delimiter != '\'' {
			j = matchBrace(s, j)
			if j < 0 {
				return -1
			}
		}
	}
	return -1
}

// stringLiteral decodifica un tramo fuera de las interpolaciones. Las llaves
// sueltas ya se diagnosticaron en lexString. Una apertura sin cierre corta
// la recuperación del texto en la última expresión completa.
func stringLiteral(s string) (string, bool) {
	if !strings.ContainsAny(s, "\\{}") {
		return s, true
	}
	var lit strings.Builder
	for i := 0; i < len(s); {
		switch s[i] {
		case '\\':
			v, n, _ := escape(s, i, false)
			lit.WriteString(v)
			i += n
		case '{':
			if i+1 >= len(s) || s[i+1] != '{' {
				return "", false
			}
			i += 2
		case '}':
			i++
		default:
			lit.WriteByte(s[i])
			i++
		}
	}
	return lit.String(), true
}
