package rust

import (
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/compiler/internal/check"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func TestLooseVariadicArgumentsStayOnStackAndBorrowElements(t *testing.T) {
	f, errs := syntax.Parse(`values(...items: text[]) { for item in items { stdo.line(item) } }
 main() { a := "first"; b := "second"; values(a, b); stdo.line(a); stdo.line(b) }`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	p, errs := check.Check(f)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	code := Emit(p, "variadic.zr")
	if !strings.Contains(code, "items: &[&str]") || !strings.Contains(code, " = &[") {
		t.Fatalf("variadic arguments did not lower to a borrowed stack slice:\n%s", code)
	}
	for _, allocation := range []string{"vec![", "Vec::new", ".clone()", ".to_string()"} {
		if strings.Contains(code, allocation) {
			t.Fatalf("loose borrowed arguments introduced %s:\n%s", allocation, code)
		}
	}
}

func TestGenericVariadicFunctionReferencesDoNotAllocateArgumentAdapters(t *testing.T) {
	f, errs := syntax.Parse(`size<T>(...items: T[]): usize {
  recursive: (...items: T[]) => usize = size
  return items.len()
 }
 generic<T>(value: T): usize { f: (...items: T[]) => usize = size; return f(value) }
 nested<T>(value: T[]): usize { f: (...items: T[][]) => usize = size; return f(value) }
 paired<T>(value: (T, i32)): usize { f: (...items: (T, i32)[]) => usize = size; return f(value) }
 invoke(f: (...items: i32[]) => usize): usize { return f(1, 2) }
 main() {
  numbers: (...items: i32[]) => usize = size
  words: (...items: text[]) => usize = size
  stdo.line(invoke(numbers))
  stdo.line(words("a", "b"))
  stdo.line(generic(1))
 }`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	p, errs := check.Check(f)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	code := Emit(p, "variadic-reference.zr")
	for _, allocation := range []string{"collect::<", "Vec::new", "vec![", ".to_string()"} {
		if strings.Contains(code, allocation) {
			t.Fatalf("generic variadic function reference introduced %s:\n%s", allocation, code)
		}
	}
}

func TestImportedGenericVariadicReferenceUsesItsDefiningModule(t *testing.T) {
	main, errs := syntax.Parse(`import { size as count } from "./lib"
 main() { f: (...items: i32[]) => usize = count; stdo.line(f(1, 2)) }`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	lib, errs := syntax.Parse(`itn size<T>(...items: T[]): usize { return finish(items.len()) }
 finish(n: usize): usize { return n }`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	main.Path, lib.Path = "main.zr", "lib.zr"
	main.Imports[0].Target = lib
	p, errs := check.CheckProgram([]*syntax.File{main, lib})
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	if len(p.Modules[1].Funcs) != 3 {
		t.Fatalf("specialization was not emitted in the defining module: %+v", p.Modules[1].Funcs)
	}
	code := Emit(p, "main.zr")
	if strings.Contains(code, "collect::<") {
		t.Fatalf("imported reference introduced an argument adapter allocation:\n%s", code)
	}
}
