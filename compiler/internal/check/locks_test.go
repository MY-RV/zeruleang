package check

import (
	"testing"

	"github.com/my-rv/zeruleang/internal/syntax"
	"github.com/my-rv/zeruleang/stdlib"
)

func TestFailedLockDoesNotRefineFlow(t *testing.T) {
	refs, _ := stdlib.Source("zr:refs")
	prelude := moduleFile(t, "refs.zr", refs)
	prelude.Package = "zr:prelude"
	main := moduleFile(t, "main.zr", `import { Ref } from "zr:sync"

read(value: i32?) {
  key := Ref:new(1)
  lock(key.read) {
    if value == nil { return }
    stdo.line(value + 1)
  }
  stdo.line(value + 1)
}
main() { read(nil) }`)
	_, got := CheckProgramWithPrelude([]*syntax.File{main}, prelude)
	if len(got) != 2 || got[0].Severity != syntax.Warning || got[0].Pos.Line != 5 || got[0].Msg != "se ignora un Result; usa _ := para descartarlo" ||
		got[1].Severity == syntax.Warning || got[1].Pos.Line != 9 ||
		got[1].Msg != "value puede estar vacío; revisa value != nil antes" {
		t.Fatalf("expected ignored Result warning and an optional value error only after lock, got %v", got)
	}
}

func TestHandleNamesAcrossModules(t *testing.T) {
	refs, _ := stdlib.Source("zr:refs")
	prelude := moduleFile(t, "refs.zr", refs)
	prelude.Package = "zr:prelude"
	main := moduleFile(t, "main.zr", `import { crear, leer } from "./cajas"
struct Ref { stdo: i32 }
struct Lock { n: i32 }
struct Objeto { zr: Ref }
Objeto.leer(): i32 => zr.stdo
mostrar<T: Textable>(x: T) { stdo.line(x) }
main() {
  zr := Ref { stdo: 3 }
  dato := Lock { n: zr.stdo }
  r := ref dato.n
  leer(r)
  otro := crear()
  _ := lock otro.write as {token, key, release} {
    otro.write.v += 1
    stdo.line(key.anyPoisoned())
    _ := lock(r.read, { token }) { mostrar(r.read.v) }
    release()
  }
  i := iref dato.n
  mostrar(i.v)
  v := vref i
  _ := lock v.read { mostrar(v.read.v) }
}`)
	cajas := moduleFile(t, "cajas.zr", `import { Ref as Compartido, Lock as Candado } from "zr:sync"
itn crear(): Compartido<i32> => Compartido:new(2)
itn leer(r: Compartido<i32>) {
  llaves := Candado:keys(r.read:{v})
  _ := lock llaves { stdo.line(v) }
}`)
	main.Imports[0].Target = cajas
	p, errs := CheckProgramWithPrelude([]*syntax.File{main, cajas}, prelude)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	if p.Modules[1].Funcs[0].Ret != p.Modules[1].Funcs[1].Params[0].Type {
		t.Fatal("se perdió la identidad de Ref<i32>")
	}
}
