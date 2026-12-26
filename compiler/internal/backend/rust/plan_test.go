package rust

import (
	"maps"
	"slices"
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/internal/ir"
)

func TestPlanReusable(t *testing.T) {
	p := checkWithRefs(t, `import { Ref } from "zr:sync"

struct Item { n: i32 }
struct Holder<T> { value: T }
struct Other { n: i32 }
enum Status { Ready }
values(): Yield<i32> { yield 1 }
main() {
  key := Ref:new(Holder<Item> { value: Item { n: 1 } })
  _ := lock(key.read:{v}) { stdo.line(v.value.n) }
  for n in values() { stdo.line(n) }
}`)
	for _, runtime := range []string{"std", "tokio"} {
		pl := planProgram(p, Options{Runtime: runtime})
		if !pl.usesRuntime || !pl.usesHandles || !pl.needsZrrt || !pl.usesTasks || !pl.usesYield || pl.needsTokio != (runtime == "tokio") {
			t.Fatalf("incomplete runtime plan for %s", runtime)
		}
		names := maps.Clone(pl.reserved.names)
		first := emitProgram(pl, "plan.zr")
		second := emitProgram(pl, "plan.zr")
		if strings.Contains(first.Code, "SharedGuard") || strings.Contains(first.Code, "Storage::") || strings.Contains(first.Code, "__zr_pieces_") {
			t.Fatal("se emitió almacenamiento por piezas para una caja")
		}
		if first.Code != second.Code || !maps.Equal(names, pl.reserved.names) {
			t.Fatal("emission changed the plan's name reservations")
		}
		if !strings.HasPrefix(first.Code, "#![forbid(unsafe_code)]\n") || first.NeedsTokio != pl.needsTokio {
			t.Fatal("missing safety header or incorrect runtime")
		}
	}
}

func TestPlanCallbackFutures(t *testing.T) {
	body := func(x ir.Expr) *ir.Block {
		return &ir.Block{Stmts: []ir.Stmt{&ir.ExprStmt{X: x}}}
	}
	sig := &ir.Function{Ret: ir.Void}
	invoke := &ir.Invoke{T: sig, Waits: true, Fun: &ir.VarRef{Var: &ir.Var{Type: sig}}}
	a := &ir.Func{Name: "a", Waits: true, Ret: ir.Void}
	b := &ir.Func{Name: "b", Waits: true, Ret: ir.Void}
	a.Body = body(&ir.Call{Func: b})
	b.Body = body(&ir.Call{Func: a})
	b.Body.Stmts = append(b.Body.Stmts, &ir.ExprStmt{X: invoke})
	outer := &ir.Func{Name: "outer", Waits: true, Ret: ir.Void, Body: &ir.Block{}}
	for _, x := range []ir.Expr{
		&ir.Task{T: ir.AsyncOf(ir.Void), Body: body(invoke)},
		&ir.Generator{T: ir.YieldOf(ir.I32), Body: body(&ir.Call{Func: a})},
		&ir.Arrow{T: sig, Awaitable: true, Func: &ir.Func{Body: body(invoke)}},
	} {
		outer.Body.Stmts = append(outer.Body.Stmts, &ir.ExprStmt{X: x})
	}
	pl := planProgram(&ir.Program{Funcs: []*ir.Func{outer, a, b}}, Options{})
	if !pl.localFutures[a] || !pl.localFutures[b] || pl.localFutures[outer] {
		t.Fatal("callback propagation lost a cycle or crossed a nested body")
	}
}

func TestPlanCloneSignatures(t *testing.T) {
	clone := func(ret ir.Type) *ir.Clone {
		return &ir.Clone{X: &ir.VarRef{Var: &ir.Var{Type: &ir.Function{Ret: ret}, CloneCallback: true}}}
	}
	iter, inner := clone(ir.I32), clone(ir.Bool)
	loop := &ir.Loop{Iter: iter, Body: &ir.Block{Stmts: []ir.Stmt{&ir.ExprStmt{X: inner}}}}
	f := &ir.Func{Body: &ir.Block{Stmts: []ir.Stmt{loop}}}
	pl := planProgram(&ir.Program{Funcs: []*ir.Func{f}}, Options{})
	want := []*ir.Function{inner.Type().(*ir.Function), iter.Type().(*ir.Function)}
	if !slices.Equal(pl.cloneSignatures[f.Body], want) {
		t.Fatal("clone adapters must keep first-use order without duplicates")
	}
}

type unknownExpr struct{ ir.Expr }
type unknownStmt struct{ ir.Stmt }
type unknownType struct{ ir.Type }

func TestScanUnknownNode(t *testing.T) {
	for _, tc := range []struct {
		stmt ir.Stmt
		want string
	}{
		{&ir.ExprStmt{X: &unknownExpr{&ir.Const{T: ir.Bool}}}, "scan expr *rust.unknownExpr"},
		{&unknownStmt{}, "scan stmt *rust.unknownStmt"},
		{&ir.ExprStmt{X: &ir.Const{T: &unknownType{ir.Bool}}}, "scan type *rust.unknownType"},
	} {
		t.Run(tc.want, func(t *testing.T) {
			defer func() {
				if got := recover(); got != tc.want {
					t.Fatalf("se esperaba %q, llegó %v", tc.want, got)
				}
			}()
			f := &ir.Func{Body: &ir.Block{Stmts: []ir.Stmt{tc.stmt}}}
			planProgram(&ir.Program{Funcs: []*ir.Func{f}}, Options{})
		})
	}
}
