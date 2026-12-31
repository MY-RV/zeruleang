package check

import (
	"reflect"
	"slices"
	"testing"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// Cada mapa debe participar en la prueba, incluso si se agrega fuera de
// flowLoans. Así un campo nuevo no puede pasar por comparar dos mapas vacíos.
func TestFlowState(t *testing.T) {
	v, other := &ir.Var{Name: "x"}, &ir.Var{Name: "y"}
	a := &ir.Arrow{Scope: "body"}
	p := fieldPlace{v, "a"}
	key := deferredPlace{p, "body"}
	receipt := taskReceipt{place: p}
	move := movedAt{to: assignmentTo("z")}
	origin := loan{v: other, path: "b"}
	s := &flowState{
		manual:      map[*ir.Var]activeState{v: {status: held, err: other}},
		optionTexts: map[*ir.Var]optionTexts{v: optionDefault},
		flowLoans: flowLoans{
			tokenLoans:  map[*ir.Var][]loan{v: {origin}},
			viewLoans:   map[*ir.Var][]loan{v: {origin}},
			ownerLoans:  map[*ir.Var][]loan{v: {origin}},
			arrowLoans:  map[*ir.Arrow][]loan{a: {origin}},
			staticViews: map[*ir.Var]bool{v: true},
		},
		unionFields:     map[fieldPlace]*ir.Var{p: other},
		writtenPresence: map[*ir.Var]bool{v: false},
		scheduled:       map[deferredPlace]movedAt{key: move},
		taskReceipts:    map[fieldPlace][]taskReceipt{p: {receipt}},
		waitedReceipts:  map[taskReceipt]bool{receipt: true},
		timed:           map[timedDelivery]bool{{v, true, receipt}: true},
		initialization:  map[*ir.Var]initialization{v: unassigned},
		fields:          map[fieldPlace]bool{p: false},
		moved:           map[*ir.Var]movedAt{v: move},
		known:           map[localPresence]bool{{v: v}: false, {v: v, inner: true}: true},
		pairs:           map[pairLink]bool{{v, other}: true},
		holes:           map[*ir.Var]map[string]movedAt{v: {"a": move}},
	}
	value := reflect.ValueOf(*s)
	for _, f := range reflect.VisibleFields(value.Type()) {
		if f.Type.Kind() == reflect.Map && value.FieldByIndex(f.Index).Len() == 0 {
			t.Fatalf("%s is not exercised in TestFlowState", f.Name)
		}
	}

	dead := newFlowState()
	dead.dead = true
	for name, got := range map[string]*flowState{"copy": s.copy(), "merge": merge(dead, s, dead)} {
		if !reflect.DeepEqual(got, s) {
			t.Fatalf("%s lost flow data: %#v", name, got)
		}
		got.tokenLoans[v][0].path = "changed"
		got.viewLoans[v][0].path = "changed"
		got.ownerLoans[v][0].path = "changed"
		got.arrowLoans[a][0].path = "changed"
		got.taskReceipts[p][0] = taskReceipt{}
		delete(got.holes[v], "a")
		got.invalidate(v)
		if len(got.optionTexts)+len(got.known)+len(got.writtenPresence)+len(got.fields)+len(got.unionFields)+len(got.pairs)+len(got.timed) != 0 || !got.staticViews[v] {
			t.Errorf("%s: the write must invalidate only facts about the value", name)
		}
		got.releaseBlock(a.Scope)
		got.releaseLocal(v)
		if !reflect.DeepEqual(got.flowLoans, newFlowState().flowLoans) {
			t.Errorf("%s: borrows remained outside their scope: %#v", name, got.flowLoans)
		}
		if s.optionTexts[v] != optionDefault || s.tokenLoans[v][0] != origin || s.viewLoans[v][0] != origin || s.ownerLoans[v][0] != origin || s.arrowLoans[a][0] != origin ||
			s.taskReceipts[p][0] != receipt || len(s.holes[v]) != 1 || !s.staticViews[v] || len(s.known) != 2 {
			t.Fatalf("%s modified the source path", name)
		}
	}

	joined := merge(s, newFlowState())
	if len(joined.timed) != 0 || len(joined.optionTexts) != 0 || !slices.Contains(joined.tokenLoans[v], origin) || !joined.moved[v].partial || !joined.holes[v]["a"].partial || !joined.scheduled[key].partial ||
		joined.initialization[v] != unassigned|assigned || !joined.waitedReceipts[receipt] {
		t.Error("conditional effects from a live path were lost")
	}
	if !merge(dead).dead || !merge().dead || !dead.copy().dead || dead.liveCopy().dead {
		t.Error("alcanzabilidad incorrecta")
	}
}

func TestMergeFlowLoans(t *testing.T) {
	v := &ir.Var{}
	a := &ir.Arrow{Scope: "outer"}
	x, y := loan{v: v, path: "x"}, loan{v: v, path: "y"}
	left, right := newFlowState(), newFlowState()
	left.viewLoans[v], left.ownerLoans[v], left.arrowLoans[a] = []loan{x}, []loan{x}, []loan{x}
	left.staticViews[v] = true
	right.viewLoans[v], right.ownerLoans[v], right.arrowLoans[a] = []loan{x, y}, []loan{y, x}, []loan{y}
	got := merge(left, right)
	if !slices.Equal(got.viewLoans[v], []loan{x, y}) || !slices.Equal(got.ownerLoans[v], []loan{x, y}) ||
		!slices.Equal(got.arrowLoans[a], []loan{y}) || got.staticViews[v] {
		t.Fatalf("merged borrows: %#v", got.flowLoans)
	}
	got.releaseBlock("inner")
	got.releaseOwner(v)
	if len(got.ownerLoans) != 0 || len(got.viewLoans) != 1 || len(got.arrowLoans) != 1 {
		t.Error("a borrow from another scope was released")
	}
}

func TestInvalidateFailureFrames(t *testing.T) {
	v, other := &ir.Var{}, &ir.Var{}
	p, q := fieldPlace{v, "a.b"}, fieldPlace{v, "other"}
	c := &checker{}
	c.st = newFlowState()
	c.st.unionFields = map[fieldPlace]*ir.Var{p: v, q: other}
	c.st.fields[p], c.st.fields[q] = true, true
	c.st.known[localPresence{v: v}] = true
	frame := c.st.copy()
	c.failureFrames = []*flowState{frame}
	c.invalidateFields(v, "a")
	for _, s := range []*flowState{c.st, frame} {
		if s.unionFields[p] != nil || s.unionFields[q] != other || len(s.fields) != 0 || len(s.known) != 1 {
			t.Fatal("incorrect invalidation by path")
		}
	}
	c.invalidate(v)
	for _, s := range []*flowState{c.st, frame} {
		if len(s.unionFields)+len(s.known) != 0 {
			t.Fatal("facts about the previous value remain")
		}
	}
}

func TestManualReleaseFlow(t *testing.T) {
	v, err := &ir.Var{Name: "a"}, &ir.Var{Name: "err"}
	start := newFlowState()
	start.manual[v] = activeState{status: held | missed, err: err}
	c := &checker{}
	c.st = start.copy()
	c.activePresence(err, false)
	if c.st.manual[v].status != held {
		t.Fatal("permit is missing after checking for success")
	}
	other := c.st.copy()
	other.manual[v] = activeState{status: released, err: err}
	c.st = merge(c.st, other)
	c.activePresence(err, false)
	if c.st.manual[v].status != held|released {
		t.Fatal("checking the error again revived the permit")
	}
	failed := start.copy()
	failed.invalidate(err)
	c.st = merge(start, failed)
	c.activePresence(err, false)
	if c.st.manual[v].status != held|missed {
		t.Fatal("a reassigned error established success")
	}
}
