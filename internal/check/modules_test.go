package check

import (
	"github.com/my-rv/zeruleang/internal/syntax"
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

func TestCyclicModulesAndAliasedMethods(t *testing.T) {
	a := moduleFile(t, "main.zr", `import { Job as Work } from "./jobs"
itn value(): i32 { return 7 }
main() { j := Work:new(); stdo.line(j.read()) }`)
	b := moduleFile(t, "jobs.zr", `import { value } from "./main"
itn struct Job { prv id: i32 }
Job:new(): Job { return Job { id: value() } }
Job.read(): i32 { return this.id }`)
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
		private = private || strings.Contains(e.Msg, "es prv")
		shadow = shadow || strings.Contains(e.Msg, "con as")
	}
	if !private || !shadow {
		t.Fatalf("missing privacy/shadow diagnostic: %+v", errs)
	}
}
