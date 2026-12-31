package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
	"strings"
	"testing"
)

func moduleFile(t *testing.T, path, src string) *syntax.File {
	t.Helper()
	f, errs := syntax.Parse(src)
	if len(errs) > 0 {
		t.Fatal(errs)
	}
	f.Path = path
	return f
}

func TestGenericExtensionRecursion(t *testing.T) {
	main := moduleFile(t, "main.zr", `extend { countDown } from "./ops.ext"
main() { xs := [1]; stdo.line(xs.countDown(2)) }`)
	ext := moduleFile(t, "ops.ext.zr", `<T>T[].countDown(n: i32): i32 {
 if n == 0 { return 0 }
 return this.countDown(n - 1)
}`)
	main.Imports[0].Target = ext
	_, errs := CheckProgram([]*syntax.File{main, ext})
	for _, err := range errs {
		if err.Severity != syntax.Warning {
			t.Fatal(err)
		}
	}
}

func TestCyclicModulesAndAliasedMethods(t *testing.T) {
	a := moduleFile(t, "main.zr", `import { Job as Work } from "./jobs"
itn value(): i32 { return 7 }
main() { j := Work:new(); stdo.line(j.read()) }`)
	b := moduleFile(t, "jobs.zr", `import { value } from "./main"
itn struct Job { prv id: i32 }
itn Job:new(): Job { return Job { id: value() } }
itn Job.read(): i32 { return this.id }`)
	a.Imports[0].Target = b
	b.Imports[0].Target = a
	p, errs := CheckProgram([]*syntax.File{a, b})
	if len(errs) > 0 {
		t.Fatal(errs)
	}
	if len(p.Modules) != 2 || p.Modules[0].Imports[0].Decl != p.Modules[1].Structs[0] {
		t.Fatal("import lost declaration identity")
	}
}

func TestPrivateOptionalConstructionAndImportShadow(t *testing.T) {
	a := moduleFile(t, "main.zr", `import { Job } from "./jobs"
main() { j := Job {}; Job := 1 }`)
	b := moduleFile(t, "jobs.zr", `itn struct Job { prv hidden?: i32 }`)
	a.Imports[0].Target = b
	_, errs := CheckProgram([]*syntax.File{a, b})
	private, shadow := false, false
	for _, e := range errs {
		if e.File != "main.zr" {
			t.Fatalf("wrong diagnostic source: %+v", e)
		}
		private = private || strings.Contains(e.Msg, "is prv")
		shadow = shadow || strings.Contains(e.Msg, "with as")
	}
	if !private || !shadow {
		t.Fatalf("missing privacy/shadow diagnostic: %+v", errs)
	}
}
