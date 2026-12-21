package syntax

import (
	"flag"
	"fmt"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"
)

var updateLex = flag.Bool("update", false, "regenera los goldens del lexer")

var tokenKindNames = map[Kind]string{
	EOF:        "EOF",
	NEWLINE:    "NEWLINE",
	IDENT:      "IDENT",
	INT:        "INT",
	FLOAT:      "FLOAT",
	STRING:     "STRING",
	RUNE:       "RUNE",
	STRUCT:     "STRUCT",
	ENUM:       "ENUM",
	MATCH:      "MATCH",
	IF:         "IF",
	ELIF:       "ELIF",
	ELSE:       "ELSE",
	FOR:        "FOR",
	IN:         "IN",
	RETURN:     "RETURN",
	BREAK:      "BREAK",
	CONTINUE:   "CONTINUE",
	TRUE:       "TRUE",
	FALSE:      "FALSE",
	NIL:        "NIL",
	CLONE:      "CLONE",
	PUB:        "PUB",
	PRV:        "PRV",
	LOC:        "LOC",
	ITN:        "ITN",
	IMPORT:     "IMPORT",
	FROM:       "FROM",
	AS:         "AS",
	EXPORT:     "EXPORT",
	RAISE:      "RAISE",
	RESCUE:     "RESCUE",
	DEFER:      "DEFER",
	CHECKED:    "CHECKED",
	LOCK:       "LOCK",
	ASYNC:      "ASYNC",
	FIBER:      "FIBER",
	THREAD:     "THREAD",
	YIELD:      "YIELD",
	LPAREN:     "LPAREN",
	RPAREN:     "RPAREN",
	LBRACE:     "LBRACE",
	RBRACE:     "RBRACE",
	LBRACK:     "LBRACK",
	RBRACK:     "RBRACK",
	COMMA:      "COMMA",
	COLON:      "COLON",
	DEFINE:     "DEFINE",
	ASSIGN:     "ASSIGN",
	ADD_ASSIGN: "ADD_ASSIGN",
	SUB_ASSIGN: "SUB_ASSIGN",
	MUL_ASSIGN: "MUL_ASSIGN",
	QUO_ASSIGN: "QUO_ASSIGN",
	REM_ASSIGN: "REM_ASSIGN",
	ADD:        "ADD",
	SUB:        "SUB",
	MUL:        "MUL",
	QUO:        "QUO",
	REM:        "REM",
	EQL:        "EQL",
	IDENTICAL:  "IDENTICAL",
	NEQ:        "NEQ",
	LSS:        "LSS",
	LEQ:        "LEQ",
	GTR:        "GTR",
	GEQ:        "GEQ",
	LAND:       "LAND",
	LOR:        "LOR",
	NOT:        "NOT",
	QUESTION:   "QUESTION",
	COALESCE:   "COALESCE",
	DOT:        "DOT",
	RANGE:      "RANGE",
	RANGE_INCL: "RANGE_INCL",
	HASH:       "HASH",
	ARROW:      "ARROW",
	AND:        "AND",
	OR:         "OR",
	XOR:        "XOR",
	SHL:        "SHL",
	SHR:        "SHR",
	AND_ASSIGN: "AND_ASSIGN",
	OR_ASSIGN:  "OR_ASSIGN",
	XOR_ASSIGN: "XOR_ASSIGN",
	SHL_ASSIGN: "SHL_ASSIGN",
	SHR_ASSIGN: "SHR_ASSIGN",
	EXTEND:     "EXTEND",
}

func TestUnknownUnicodeNumberSuffix(t *testing.T) {
	var errs []Error
	toks := Lex("1ñ+2", Pos{1, 1}, &errs)
	if len(errs) != 1 || !strings.Contains(errs[0].Msg, `sufijo numérico desconocido "ñ"`) {
		t.Fatalf("diagnósticos: %v", errs)
	}
	if len(toks) < 2 || toks[0].Kind != INT || toks[1].Kind != ADD || toks[1].Pos != (Pos{1, 4}) {
		t.Fatalf("tokens después del sufijo: %+v", toks)
	}
}

func TestInvalidUTF8InString(t *testing.T) {
	var errs []Error
	Lex("\"a\xff\"", Pos{1, 1}, &errs)
	if len(errs) != 1 || errs[0].Pos != (Pos{1, 3}) || errs[0].Msg != "el archivo no es UTF-8 válido" {
		t.Fatalf("diagnósticos: %v", errs)
	}
}

func TestLexerGoldens(t *testing.T) {
	files, err := filepath.Glob("testdata/*.zr")
	if err != nil || len(files) == 0 {
		t.Fatalf("fixtures: %v (%d)", err, len(files))
	}
	for _, path := range files {
		t.Run(filepath.Base(path), func(t *testing.T) {
			src, err := os.ReadFile(path)
			if err != nil {
				t.Fatal(err)
			}
			var errs []Error
			toks := Lex(string(src), Pos{1, 1}, &errs)
			var warnings []Error
			failures := errs[:0]
			for _, e := range errs {
				if e.Severity == Warning {
					warnings = append(warnings, e)
				} else {
					failures = append(failures, e)
				}
			}
			var b strings.Builder
			ext := ".tokens"
			if len(failures) > 0 {
				ext = ".err"
				for _, e := range failures {
					fmt.Fprintln(&b, e.Error())
				}
			} else {
				for _, tok := range toks {
					text := tok.Text + tok.Suffix
					if tok.HasLabel {
						text += "#" + tok.Label
					}
					name, ok := tokenKindNames[tok.Kind]
					if !ok {
						t.Fatalf("missing token kind %v", tok.Kind)
					}
					fmt.Fprintf(&b, "%s %s %s\n", tok.Pos, name, strconv.Quote(text))
				}
			}
			for _, warning := range warnings {
				fmt.Fprintf(&b, "%s: warning: %s\n", warning.Pos, warning.Msg)
			}
			golden := strings.TrimSuffix(path, ".zr") + ext
			if *updateLex {
				if err := os.WriteFile(golden, []byte(b.String()), 0644); err != nil {
					t.Fatal(err)
				}
			}
			expected, err := os.ReadFile(golden)
			if err != nil {
				t.Fatal(err)
			}
			if string(expected) != b.String() {
				t.Fatalf("%s differs; run go test ./internal/syntax -update\nwant:\n%s\ngot:\n%s", golden, expected, b.String())
			}
			other := strings.TrimSuffix(path, ".zr") + ".err"
			if ext == ".err" {
				other = strings.TrimSuffix(path, ".zr") + ".tokens"
			}
			if _, err := os.Stat(other); err == nil {
				t.Fatalf("unexpected second golden %s", other)
			} else if !os.IsNotExist(err) {
				t.Fatal(err)
			}
		})
	}
}
