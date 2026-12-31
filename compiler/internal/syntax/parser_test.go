package syntax

import (
	"strings"
	"testing"
)

func TestAttributeDeclarations(t *testing.T) {
	f, errs := Parse(`#[sglthrd]
  #[layout("\u000063")] // the value is already decoded
pub struct Point { x: i32 }
#[sglthrd]
import { Other } from "./other"
#[sglthrd]
type Shape = { x: i32 }
#[sglthrd]
interface Getter { get(): i32 }
#[sglthrd]
enum Choice { First }
#[sglthrd]
LIMIT! := 3
#[sglthrd]
read#done(): i32 {
  #[sglthrd]
  #inner { return#done 1 }
  return 2
}
#[sglthrd]`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	st := f.Structs[0]
	if st.Vis != "pub" || len(st.Attrs) != 2 {
		t.Fatalf("struct: %+v", st)
	}
	if attr := st.Attrs[1]; attr.Name != "layout" || attr.Pos != (Pos{2, 3}) || attr.Value == nil || *attr.Value != "c" {
		t.Fatalf("layout: %+v", attr)
	}
	for _, attrs := range [][]Attr{st.Attrs[:1], f.Imports[0].Attrs, f.Types[0].Attrs, f.Interfaces[0].Attrs,
		f.Enums[0].Attrs, f.Constants[0].Attrs, f.Funcs[0].Attrs} {
		if len(attrs) != 1 || attrs[0].Name != "sglthrd" || attrs[0].Value != nil {
			t.Fatalf("atributos: %+v", attrs)
		}
	}
	if len(f.MisplacedAttrs) != 2 || f.MisplacedAttrs[0].Pos.Line != 16 || f.MisplacedAttrs[1].Pos.Line != 20 {
		t.Fatalf("attributes outside a declaration: %+v", f.MisplacedAttrs)
	}
	fn := f.Funcs[0]
	b := fn.Body.Stmts[0].(*Block)
	if b.Label != "inner" || fn.Label != "done" || b.Stmts[0].(*ReturnStmt).Label != "done" {
		t.Fatalf("etiquetas: %+v, %+v", b, fn)
	}
}

func TestMalformedAttributeLine(t *testing.T) {
	for _, tt := range []struct{ src, msg string }{
		{`#[sglthrd] struct Bad { x: i32 }`, "an attribute must be on its own line"},
		{`#[sglthrd];`, "an attribute must be on its own line"},
		{`;#[sglthrd]`, "an attribute must be on its own line"},
		{`/* comentario */ #[sglthrd]`, "an attribute must be on its own line"},
		{`#[layout(`, "an attribute must be on its own line"},
		{`# [sglthrd]`, "write '#[' without spaces"},
		{`#[layout("{c}")]`, "double-quoted text without interpolation"},
		{"#[layout(`c`)]", "double-quoted text without interpolation"},
		{"#[sglthrd]\nreturn", "an attribute must precede a declaration"},
	} {
		t.Run(tt.src, func(t *testing.T) {
			f, errs := Parse(tt.src + "\nstruct Next { x: i32 }")
			if len(errs) != 1 || errs[0].Pos.Line != 1 || !strings.Contains(errs[0].Msg, tt.msg) {
				t.Fatalf("diagnostics: %v", errs)
			}
			if len(f.Structs) != 1 || f.Structs[0].Name != "Next" || len(f.Structs[0].Attrs) != 0 {
				t.Fatalf("recovery: %+v", f.Structs)
			}
		})
	}
}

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

func TestLockHeaderAST(t *testing.T) {
	f, errs := Parse(`main() {
  lock a {}
  lock (a, b) {}
  lock((a, b), { entry: "immediate" }) {}
  lock(r.write:{v: c}) {}
  lock(r.write:{v: c}) as {token} {}
  lock(r.write:{v: c}, { token: t }) {}
  lock(r.write:{v: c}) as {key} {}
  lock r.write:{v} as {token} {}
  lock ((r.write:{v}, b), {}) {}
}`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	stmts := f.Funcs[0].Body.Stmts
	lock := func(i int) *LockExpr { return stmts[i].(*ExprStmt).X.(*LockExpr) }
	if got := lock(0).X.(*Ident).Name; got != "a" {
		t.Fatalf("lock target: %q", got)
	}
	if tuple := lock(1).X.(*TupleExpr); len(tuple.Elems) != 2 || lock(1).Options != nil {
		t.Fatalf("target tuple: %+v", lock(1))
	}
	if tuple := lock(2).X.(*Paren).X.(*TupleExpr); len(tuple.Elems) != 2 || lock(2).Options.(*GroupLit).Fields[0].Name != "entry" {
		t.Fatalf("tuple with options: %+v", lock(2))
	}
	d := lock(3).X.(*LockDestructure)
	if d.X.(*Selector).Name != "write" || d.Fields[0].Field.Text != "v" || d.Fields[0].Name.Text != "c" || d.Pos != (Pos{5, 15}) {
		t.Fatalf("destructuring with an alias: %+v", d)
	}
	if got := lock(5).Options.(*GroupLit).Fields[0]; got.Name != "token" || got.Value.(*Ident).Name != "t" {
		t.Fatalf("token option: %+v", got)
	}
	for row, name := range map[int]string{4: "token", 6: "key", 7: "token"} {
		if got := lock(row).As; len(got.Names) != 1 || got.Names[0].Text != name || got.Names[0].Pos.Line != row+2 {
			t.Fatalf("as on line %d: %+v", row+2, got)
		}
	}
	if field := lock(7).X.(*LockDestructure).Fields[0]; field.Field != field.Name || field.Name.Text != "v" {
		t.Fatalf("desarme abreviado: %+v", field)
	}
	if first := lock(8).X.(*Paren).X.(*TupleExpr).Elems[0]; first.(*LockDestructure).Fields[0].Name.Text != "v" {
		t.Fatalf("destructuring a target in the tuple: %+v", first)
	}
}

func TestLockHeaderPreservesAmbiguousForms(t *testing.T) {
	f, errs := Parse(`main() {
  lock#guard(p): i32 (consume())
  lock({ return ref(1) }) {}
  lock(p, ({})) {}
  lock({ entry: "immediate" }, p) {}
  p as {token}
  p as { val: i32 }
}`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	stmts := f.Funcs[0].Body.Stmts
	expr := func(i int) Expr { return stmts[i].(*ExprStmt).X }
	typed := expr(0).(*LockExpr)
	if typed.Label != "guard" || typed.Type.Name != "i32" || typed.Body.Stmts[0].(*ExprStmt).X.(*Paren).X.(*Call).Fun.(*Ident).Name != "consume" {
		t.Fatalf("lock with label, type, and compact body: %+v", typed)
	}
	if _, ok := expr(1).(*LockExpr).X.(*BlockExpr); !ok {
		t.Fatalf("block as target: %T", expr(1).(*LockExpr).X)
	}
	if _, ok := expr(2).(*LockExpr).Options.(*Paren).X.(*GroupLit); !ok {
		t.Fatalf("options in parentheses: %+v", expr(2))
	}
	misplaced := expr(3).(*LockExpr)
	if _, ok := misplaced.X.(*TupleExpr).Elems[0].(*GroupLit); !ok || misplaced.Options != nil {
		t.Fatalf("misplaced options: %+v", misplaced)
	}
	if got := expr(4).(*AsBindingsExpr).Bindings.Names[0].Text; got != "token" {
		t.Fatalf("as outside the lock header: %q", got)
	}
	if typ := expr(5).(*AsExpr).Target; !typ.Group || typ.Fields[0].Name != "val" {
		t.Fatalf("conversion to an argument group: %+v", typ)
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
	f := parseTokens(src, toks, parts, &errs)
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
		{"{a $}", "unexpected character '$'", 11},
		{"{  }", "empty interpolation {}", 8},
		{"{a + * 2}", "expected an expression, found '*'", 13},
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

func TestBitPrecedence(t *testing.T) {
	f, errs := Parse(`main() { x := a || b && c == d | e ^ f & g << h + i * -j }`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	x := f.Funcs[0].Body.Stmts[0].(*DeclStmt).Value
	for _, op := range []Kind{LOR, LAND, EQL, OR, XOR, AND, SHL, ADD, MUL} {
		b, ok := x.(*Binary)
		if !ok || b.Op != op {
			t.Fatalf("expected %s, got %+v", op, x)
		}
		x = b.Y
	}
	if u, ok := x.(*Unary); !ok || u.Op != SUB {
		t.Fatalf("expected -j, got %+v", x)
	}
}

func TestPointerPrecedence(t *testing.T) {
	f, errs := Parse(`f(p: @Caja) {
 a := @this.caja
 b := @xs[0]
 c := @this.caja@.valor
 p@.valor = 1
 p@ = c@
}`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	fn := f.Funcs[0]
	if fn.Params[0].Type.Pointer.Name != "Caja" {
		t.Fatal("pointer type")
	}
	body := fn.Body.Stmts
	address := func(i int) Expr { return body[i].(*DeclStmt).Value.(*AddressExpr).X }
	if address(0).(*Selector).Name != "caja" || address(1).(*Index).X.(*Ident).Name != "xs" {
		t.Fatal("address does not cover the path")
	}
	if address(2).(*Selector).X.(*DerefExpr).X.(*Selector).Name != "caja" {
		t.Fatal("camino anidado")
	}
	if body[3].(*AssignStmt).Target.(*Selector).X.(*DerefExpr).X.(*Ident).Name != "p" ||
		body[4].(*AssignStmt).Target.(*DerefExpr).X.(*Ident).Name != "p" {
		t.Fatal("destino indirecto")
	}
}

func TestRefWord(t *testing.T) {
	f, errs := Parse("import { Ref } from \"zr:sync\"\n\nmain() { ref x; ref(x); ref (x, y); Ref:new(x) }")
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	for i, s := range f.Funcs[0].Body.Stmts {
		call := s.(*ExprStmt).X.(*Call)
		sel := call.Fun.(*Selector)
		if call.HandleWord != (i < 3) || len(call.Args) != 1 || sel.X.(*Ident).Name != "Ref" || !sel.Associated || sel.Name != "new" {
			t.Fatalf("ref %d: %+v", i, call)
		}
	}
	if _, errs := Parse("ref(): i32 => 1"); len(errs) == 0 {
		t.Fatal("ref must be a keyword")
	}
}

func TestForHeaderPatterns(t *testing.T) {
	f, errs := Parse(`main() {
  for (x, i in 10..) { break }
  for (x, i) in pares {}
  for#filas ((a, (_, b)), i in filas) { continue#filas }
  for (activo) {}
}`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	loop := func(i int) *ForStmt { return f.Funcs[0].Body.Stmts[i].(*ForStmt) }
	if s := loop(0); s.Value.Name.Text != "x" || s.Key.Text != "i" || s.Iter.(*RangeExpr).Hi != nil {
		t.Fatalf("range with position: %+v", s)
	}
	if s := loop(1); len(s.Value.Elems) != 2 || s.Value.Elems[1].Name.Text != "i" || s.Key.Text != "" {
		t.Fatalf("tuple without position: %+v", s)
	}
	if s := loop(2); s.Label != "filas" || s.Value.Elems[1].Elems[1].Name.Text != "b" || s.Key.Text != "i" {
		t.Fatalf("tuple with position: %+v", s)
	}
	if s := loop(3); s.Kind != ForCond {
		t.Fatalf("condition: %+v", s)
	}
}

func TestFlowBodySource(t *testing.T) {
	for _, call := range []string{`stdo.line("x")`, `f(clone name)`, `f(1u64)`, `stdo.line('\n')`, `año( /* x */ "a {x}" )`, `"x"`, `'\n'`} {
		_, errs := Parse("main() { if true " + call + " }")
		if len(errs) != 1 || !strings.Contains(errs[0].Msg, "use { "+call+" } or => "+call) {
			t.Errorf("%s: %v", call, errs)
		}
	}
}

func TestSuffixHints(t *testing.T) {
	for n, want := range map[string]string{"1.1xx": "use f32 or f64", "1xx": "byte"} {
		_, errs := Parse("main() { x := " + n + " }")
		if len(errs) == 0 || !strings.Contains(errs[0].Msg, want) {
			t.Errorf("%s: %v", n, errs)
		}
	}
}
