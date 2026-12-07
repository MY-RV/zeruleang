package syntax

import "testing"

func TestStructsAndMethods(t *testing.T) {
	f, errs := Parse(`Job.describe(): string { return "{this.name}" }
&Job.rename(n: string) { this.name = n }
*Job.finish(): string { return this.name }
Job:new(id: i64, name: string): Job { return Job { id, name } }
struct Job {
  id!: i64; name: string
  extra?: string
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
