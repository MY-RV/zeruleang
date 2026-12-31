package check

import (
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

func TestLazyGenerators(t *testing.T) {
	f := moduleFile(t, "main.zr", `naturals(): Yield<i32> {
  for i in 0.. { yield i }
}
main() {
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
		t.Fatal("iterating a generator must infer waiting")
	}
	g, ok := p.Funcs[0].Body.Stmts[0].(*ir.Return).Value.(*ir.Generator)
	if !ok || g.T != ir.YieldOf(ir.I32) {
		t.Fatal("named generator did not lower to lazy Yield")
	}
	loop := g.Body.Stmts[0].(*ir.Loop)
	if loop.Hi != nil {
		t.Fatal("open-ended range acquired an upper bound")
	}
}

func TestYieldValidation(t *testing.T) {
	cases := []struct{ source, want string }{
		{`main() { yield 1 }`, "yield is only allowed"},
		{`main() { g := Yield<i32>:new(() => { yield "wrong" }) }`, "text"},
		{`main() { g := Yield<i32>:new(() => { f := () => { yield 1 } }) }`, "yield is only allowed"},
		{`main() { g := Yield<i32>:new(() => { yield 1 }); other := clone g }`, "Yield cannot be cloned; create another iterator from the same source"},
		{`values(x: text): Yield<text> { yield x }
escape(): Yield<text> {
  local := "mi" + " texto"
  return values(local)
}
main() {}`, "borrow of local local"},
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

func TestYieldTaskCallsAndGenericTypes(t *testing.T) {
	f := moduleFile(t, "main.zr", `read<T>(values: *Yield<T>): T? {
  for value in values { return value }
  return nil
}
main() {
  values := Yield<text>:new(() => { yield "one" })
  task := async read(values)
  received, err := task.wait()
  if err == nil { stdo.line(received) }
  stdo.line(read(Yield<text>:new(() => { yield "two" })))
}`)
	p, errs := Check(f)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	if !p.Funcs[0].Waits {
		t.Fatal("a generic for over Yield must infer waiting")
	}
	var task *ir.Task
	ir.Walk(p.Funcs[1].Body, func(node any) bool {
		if x, ok := node.(*ir.Task); ok {
			task = x
		}
		return true
	})
	if task == nil || len(task.Captures) != 1 || !ir.Waits(task.Body) {
		t.Fatal("a task reading a Yield must capture its cursor and wait inside the task")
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
