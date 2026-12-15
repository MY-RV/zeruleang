package syntax

import (
	"strings"
	"testing"
)

func TestStructsAndMethods(t *testing.T) {
	f, errs := Parse(`Job.describe(): text { return "{this.name}" }
&Job.rename(n: text) { this.name = n }
*Job.finish(): text { return this.name }
Job:new(id: i64, name: text): Job { return Job { id, name } }
struct Job {
  id!: i64; name: text
  extra?: text
}
main() {
  j := Job:new(1, "build")
  j.rename("deploy")
  j.id += 1
}
`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	if len(f.Structs) != 1 || len(f.Structs[0].Fields) != 3 {
		t.Fatalf("structs: %+v", f.Structs)
	}
	fields := f.Structs[0].Fields
	if !fields[0].Fixed || fields[1].Fixed || !fields[2].Optional {
		t.Fatalf("field flags: %+v", fields)
	}
	if f.Funcs[0].Receiver != "Job" || f.Funcs[1].ReceiverMark != "&" || f.Funcs[2].ReceiverMark != "*" || !f.Funcs[3].Associated {
		t.Fatalf("method signatures: %+v", f.Funcs)
	}
	lit := f.Funcs[3].Body.Stmts[0].(*ReturnStmt).Value.(*StructLit)
	if len(lit.Fields) != 2 || lit.Fields[0].Value.(*Ident).Name != "id" {
		t.Fatalf("literal: %+v", lit)
	}
	call := f.Funcs[4].Body.Stmts[0].(*DeclStmt).Value.(*Call)
	if !call.Fun.(*Selector).Associated {
		t.Fatal("associated call parsed as instance selector")
	}
}

func TestStructLiteralHeadAndTernary(t *testing.T) {
	f, errs := Parse(`struct Point { x: i32 }
Point:new(): Point { return Point { x: 1 } }
value(): i32 { return 2 }
main() {
  a := true ? 1 : value()
  b := true ? Point:new() : Point { x: 2 }
  if true { stdo.line(a) }
  if check(Point { x: 1 }) { stdo.line(a) }
  for (Point { x: 1 }).x > 0 { break }
}
`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	body := f.Funcs[2].Body.Stmts
	a := body[0].(*DeclStmt).Value.(*Ternary)
	if _, ok := a.B.(*Call); !ok {
		t.Fatalf("ternary else: %T", a.B)
	}
	b := body[1].(*DeclStmt).Value.(*Ternary)
	if !b.A.(*Call).Fun.(*Selector).Associated {
		t.Fatal("associated call in ternary middle")
	}
	_, errs = Parse("struct Point { x: i32 }\nmain() { if Point { x: 1 }.x > 0 { } }")
	if len(errs) == 0 {
		t.Fatal("unparenthesized literal in if head accepted")
	}
}

func TestImportsAndVisibility(t *testing.T) {
	f, errs := Parse(`main() { j := Work { name: "x" } }
import { Job as Work, greet } from "./util/jobs"
itn struct Job { prv id: i32; pub name: text; loc note?: text }
prv Job.secret(): i32 { return this.id }
`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	if len(f.Imports) != 1 || f.Imports[0].Path != "./util/jobs" || f.Imports[0].Names[0].Alias != "Work" {
		t.Fatalf("imports: %+v", f.Imports)
	}
	st := f.Structs[0]
	if st.Vis != "itn" || st.Fields[0].Vis != "prv" || st.Fields[1].Vis != "pub" || st.Fields[2].Vis != "loc" || f.Funcs[1].Vis != "prv" {
		t.Fatalf("visibility: %+v", st)
	}
	if _, ok := f.Funcs[0].Body.Stmts[0].(*DeclStmt).Value.(*StructLit); !ok {
		t.Fatal("imported alias literal before import not parsed")
	}
}

func TestMultilineTextIndentation(t *testing.T) {
	cases := []struct{ name, indent, literal, want string }{
		{"spaces", "    ", "`\n    first\n      second\n\n    last\n      `", "first\n  second\n\nlast"},
		{"tabs", "\t", "`\n\tfirst\n\t\tsecond\n\t`", "first\n\tsecond"},
		{"inline opening", "  ", "`first\n    second\n  `", "first\n  second"},
		{"inline closing", "  ", "`\n  first`", "first"},
		{"trailing code", "  ", "`\n  first\n  ` + \"suffix\"", "first"},
		{"empty", "  ", "`\n  `", ""},
		{"whitespace line", "    ", "`\n    first\n  \n    last\n    `", "first\n\nlast"},
	}
	for _, tt := range cases {
		t.Run(tt.name, func(t *testing.T) {
			f, errs := Parse("main() {\n" + tt.indent + "value := " + tt.literal + "\n}")
			if len(errs) != 0 {
				t.Fatal(errs)
			}
			expr := f.Funcs[0].Body.Stmts[0].(*DeclStmt).Value
			if binary, ok := expr.(*Binary); ok {
				expr = binary.X
			}
			lit := expr.(*StringLit)
			got := ""
			for _, p := range lit.Parts {
				got += p.Lit
			}
			if got != tt.want {
				t.Fatalf("want %q, got %q", tt.want, got)
			}
		})
	}
}

func TestMalformedLiteralsDoNotPanic(t *testing.T) {
	for _, src := range []string{"\"{x\"", "\"{\"", "\"\\u", "\"\\x", "'\\u'", "'", "`{missing`,", "\"{f(\"unterminated)}\"", "\"{x\n}\""} {
		_, errs := Parse("main() { x := " + src + "\n}")
		if len(errs) == 0 {
			t.Errorf("accepted malformed %q", src)
		}
	}
}

func TestParserConsumesInterpolationTokens(t *testing.T) {
	src := `main() { s := "año \{x\} {saludar("hola {nombre}" /* } */)} {id}" }`
	var errs []Error
	parts := make(interpolations)
	toks := lex(src, Pos{1, 1}, &errs, parts)
	if len(errs) != 0 || len(parts) != 2 {
		t.Fatalf("strings: %v, errors: %v", parts, errs)
	}
	outer := parts[toks[6].Pos]
	if len(outer) != 2 || len(outer[0].tokens) < 3 {
		t.Fatalf("interpolations: %+v", outer)
	}
	inner := parts[outer[0].tokens[2].Pos]
	if len(inner) != 1 || inner[0].tokens[0].Text != "nombre" {
		t.Fatalf("inner interpolation: %+v", inner)
	}
	// Si el parser volviera a leer el texto original, obtendría "nombre".
	inner[0].tokens[0].Text = "otro"
	f := parseTokens(toks, parts, &errs)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	s := f.Funcs[0].Body.Stmts[0].(*DeclStmt).Value.(*StringLit)
	if len(s.Parts) != 4 || s.Parts[0].Lit != "año {x} " || s.Parts[3].Expr.(*Ident).Name != "id" {
		t.Fatalf("parts: %+v", s.Parts)
	}
	arg := s.Parts[1].Expr.(*Call).Args[0].(*StringLit)
	if got := arg.Parts[1].Expr.(*Ident).Name; got != "otro" {
		t.Fatalf("nested name: %s", got)
	}
}

func TestInterpolationUsesFileTypeNames(t *testing.T) {
	f, toks, errs := ParseWithTokens(`main() { v := "{true ? Point:new() : value()}" }
struct Point { x: i32 }`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	if toks[6].Kind != STRING || toks[7].Kind != RBRACE {
		t.Fatalf("interpolation leaked into outer tokens: %+v", toks)
	}
	s := f.Funcs[0].Body.Stmts[0].(*DeclStmt).Value.(*StringLit)
	if !s.Parts[0].Expr.(*Ternary).A.(*Call).Fun.(*Selector).Associated {
		t.Fatal("type declared after interpolation was not recognized")
	}
}

func TestInterpolationOriginalPositions(t *testing.T) {
	src := "main() {\n  s := `\n  año {f(\"{nombre}\")}\n  {id}\n  `\n}"
	f, errs := Parse(src)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	s := f.Funcs[0].Body.Stmts[0].(*DeclStmt).Value.(*StringLit)
	inner := s.Parts[1].Expr.(*Call).Args[0].(*StringLit)
	if inner.Parts[0].Expr.ExprPos() != (Pos{3, 13}) || s.Parts[3].Expr.ExprPos() != (Pos{4, 4}) {
		t.Fatalf("positions after dedent: %v, %v", inner.Parts[0].Expr.ExprPos(), s.Parts[3].Expr.ExprPos())
	}
	for _, tt := range []struct {
		value, msg string
		col        int
	}{
		{"{a @}", "carácter inesperado '@'", 11},
		{"{  }", "interpolación vacía {}", 8},
		{"{a + * 2}", "esperaba una expresión, encontré '*'", 13},
	} {
		_, errs := Parse("main() {\n  s := `\n  año " + tt.value + "\n  `\n}")
		if len(errs) != 1 || errs[0].Msg != tt.msg || errs[0].Pos != (Pos{3, tt.col}) {
			t.Errorf("%s: %v", tt.value, errs)
		}
	}
}

func TestInterpolationRecovery(t *testing.T) {
	for _, tt := range []struct{ text, want string }{
		{`{{old}}`, "old"},
		{`}`, ""},
		{`\q`, ""},
		{`start {missing`, ""},
	} {
		f, errs := Parse(`main() { s := "` + tt.text + `" }`)
		if len(errs) == 0 {
			t.Fatalf("accepted malformed text %q", tt.text)
		}
		parts := f.Funcs[0].Body.Stmts[0].(*DeclStmt).Value.(*StringLit).Parts
		if tt.want == "" && len(parts) != 0 || tt.want != "" && (len(parts) != 1 || parts[0].Lit != tt.want) {
			t.Errorf("recovered %q as %+v", tt.text, parts)
		}
	}
}

func BenchmarkParseStrings(b *testing.B) {
	for _, tc := range []struct {
		name  string
		depth int
	}{{"literal", 0}, {"short", 1}, {"nest4", 4}, {"nest8", 8}} {
		b.Run(tc.name, func(b *testing.B) {
			expr := `"abc"`
			if tc.depth > 0 {
				expr = strings.Repeat(`"{`, tc.depth) + "1" + strings.Repeat(`}"`, tc.depth)
			}
			src := "main() {\n" + strings.Repeat("v := "+expr+"\n", 128) + "}\n"
			b.ReportAllocs()
			for b.Loop() {
				if _, errs := Parse(src); len(errs) > 0 {
					b.Fatal(errs)
				}
			}
		})
	}
}
