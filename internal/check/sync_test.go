package check

import (
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/internal/ir"
)

func TestSyncImportsAndLazyGenerators(t *testing.T) {
	f := moduleFile(t, "main.zr", `import { Queue as Jobs, Topic } from "zr:sync"
naturals(): Yield<i32> {
  for i in 0.. { yield i }
}
main() {
  jobs := Jobs<i32>:new({ size: 2, consume: "last" })
  jobs.post(3)
  jobs.close()
  for j in jobs { stdo.line(j) }
  events := Topic<string>:new({ size: 1, preserve: "newest" })
  events.subscribe((s) => stdo.line(s))
  view := events.view()
  events.post("ready")
  events.close()
  for event in view { stdo.line(event) }
  evens := Yield<i32>:new(() => {
    for n in 0..4 { yield n * 2 }
  })
  for n in evens { stdo.line(n) }
  for n in naturals() { if n > 3 { break } }
}`)
	p, errs := Check(f)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	if p.Funcs[0].Waits {
		t.Fatal("constructing a generator must not wait")
	}
	if !p.Funcs[1].Waits {
		t.Fatal("sync operations must infer waiting")
	}
	g, ok := p.Funcs[0].Body.Stmts[0].(*ir.Return).Value.(*ir.Generator)
	if !ok || g.T != ir.SyncOf("Yield", ir.I32) {
		t.Fatal("named generator did not lower to lazy Yield")
	}
	loop := g.Body.Stmts[0].(*ir.Loop)
	if loop.Hi != nil {
		t.Fatal("open-ended range acquired an upper bound")
	}
}

func TestSyncValidation(t *testing.T) {
	cases := []struct{ source, want string }{
		{`import { Missing } from "zr:sync"
main() {}`, "Missing no existe en zr:sync"},
		{`import { Queue } from "zr:missing"
main() {}`, "módulo estándar desconocido zr:missing"},
		{`main() { q: Queue<i32> = 1 }`, "tipo desconocido Queue"},
		{`import { Queue as Yield } from "zr:sync"
main() {}`, "Yield ya existe"},
		{`import { Queue } from "zr:sync"
main() { q := Queue<i32>:new({ preserve: "newest" }) }`, "preserve necesita size"},
		{`import { Queue } from "zr:sync"
main() { q := Queue<i32>:new({ size: 0, preserve: "oldest" }) }`, "preserve necesita size positivo"},
		{`import { Queue } from "zr:sync"
main() { q := Queue<i32>:new({ size: "unbounded", preserve: "oldest" }) }`, "preserve necesita size acotado"},
		{`import { Queue } from "zr:sync"
main() { q := Queue<i32>:new({ size: -1 }) }`, "no cabe en u32"},
		{`import { Queue } from "zr:sync"
main() { q := Queue<i32>:new({ consume: "random" }) }`, "consume necesita"},
		{`import { Queue } from "zr:sync"
main() { q := Queue<i32>:new({ size: 1 }); q.post("wrong") }`, "string"},
		{`main() { yield 1 }`, "yield solo se usa"},
		{`main() { g := Yield<i32>:new(() => { yield "wrong" }) }`, "string"},
		{`main() { g := Yield<i32>:new(() => { f := () => { yield 1 } }) }`, "yield solo se usa"},
		{`main() { g := Yield<i32>:new(() => { yield 1 }); other := clone g }`, "clone de una función"},
		{`values(x: string): Yield<string> { yield x }
escape(): Yield<string> {
  local := "mi" + " texto"
  return values(local)
}
main() {}`, "préstamo de local local"},
	}
	for _, tt := range cases {
		t.Run(tt.want, func(t *testing.T) {
			f := moduleFile(t, "main.zr", tt.source)
			_, errs := Check(f)
			for _, e := range errs {
				if strings.Contains(e.Msg, tt.want) {
					return
				}
			}
			t.Fatalf("missing %q: %+v", tt.want, errs)
		})
	}
}

func TestSyncTaskCallsAndGenericTypes(t *testing.T) {
	f := moduleFile(t, "main.zr", `import { Queue } from "zr:sync"
post<T>(q: Queue<T>, value: *T) { q.post(value) }
main() {
  q := Queue<string>:new({ size: 2 })
  q2 := clone q
  task := async q2.post("one")
  task.wait()
  post(q, "two")
  q.close()
  for value in q { stdo.line(value) }
}`)
	p, errs := Check(f)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	if !p.Funcs[0].Waits {
		t.Fatal("generic producer did not infer waiting")
	}
	var task *ir.TaskCall
	ir.Walk(p.Funcs[1].Body, func(node any) bool {
		if x, ok := node.(*ir.TaskCall); ok {
			task = x
		}
		return true
	})
	if task == nil || task.Sync == nil || len(task.Inputs) != 2 {
		t.Fatal("sync direct launcher did not stage its inputs")
	}
}

func TestYieldFactoriesAndForwarders(t *testing.T) {
	f := moduleFile(t, "main.zr", `make(): Yield<i32> { return Yield<i32>:new(() => { yield 1 }) }
identity(g: *Yield<i32>): Yield<i32> { return g }
empty(): Yield<i32> {}
main() {
 for n in identity(make()) { stdo.line(n) }
 for n in empty() { stdo.line(n) }
}`)
	p, errs := Check(f)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	if _, ok := p.Funcs[0].Body.Stmts[0].(*ir.Return).Value.(*ir.Generator); !ok {
		t.Fatal("factory lost generator value")
	}
	if _, ok := p.Funcs[1].Body.Stmts[0].(*ir.Return).Value.(*ir.VarRef); !ok {
		t.Fatal("forwarder acquired a generator body")
	}
	if _, ok := p.Funcs[2].Body.Stmts[0].(*ir.Return).Value.(*ir.Generator); !ok {
		t.Fatal("empty generator lost lazy body")
	}
}
