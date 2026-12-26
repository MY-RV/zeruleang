package ir

import (
	"slices"
	"testing"
)

func TestWalkOptions(t *testing.T) {
	init := &Const{T: Bool}
	global := &Global{Value: init}
	body := &Block{}
	arrow := &Arrow{Func: &Func{Body: body}}
	root := []any{global, arrow}
	for _, tc := range []struct {
		opts WalkOptions
		want []any
	}{
		{WalkOptions{}, []any{arrow, body}},
		{WalkOptions{Globals: true}, []any{global, init, arrow, body}},
		{WalkOptions{SkipArrowBodies: true}, []any{arrow}},
		{WalkOptions{Globals: true, SkipArrowBodies: true}, []any{global, init, arrow}},
	} {
		var got []any
		tc.opts.Walk(root, func(node any) bool {
			got = append(got, node)
			return true
		})
		if !slices.Equal(got, tc.want) {
			t.Errorf("%+v: se esperaba %v, llegó %v", tc.opts, tc.want, got)
		}
	}
}
