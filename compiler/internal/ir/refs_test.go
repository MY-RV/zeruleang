package ir

import "testing"

func TestSameSharedKeyStoragePaths(t *testing.T) {
	root := &Var{Name: "state"}
	other := &Var{Name: "state"}
	left, right := &Field{Name: "left"}, &Field{Name: "right"}
	key := &Field{Name: "key"}
	path := func(v *Var, fields ...*Field) Expr {
		return &SharedAccess{Key: &VarRef{Var: v}, Fields: fields}
	}
	nested := path(root, left, key)
	field := &FieldRef{X: &VarRef{Var: root}, Field: key}

	for _, tc := range []struct {
		name string
		a, b Expr
		want bool
	}{
		{"same path", nested, path(root, left, key), true},
		{"different root with same name", nested, path(other, left, key), false},
		{"sibling with same leaf", nested, path(root, right, key), false},
		{"same field name", nested, path(root, left, &Field{Name: "key"}), false},
		{"parent", nested, path(root, left), false},
		{"same field", field, &FieldRef{X: &VarRef{Var: root}, Field: key}, true},
		{"different owner", field, &FieldRef{X: &VarRef{Var: other}, Field: key}, false},
		{"key and contents", field, &SharedAccess{Key: field}, false},
	} {
		if SameSharedKey(tc.a, tc.b) != tc.want || SameSharedKey(tc.b, tc.a) != tc.want {
			t.Errorf("%s: expected SameSharedKey to be %t in both directions", tc.name, tc.want)
		}
	}
}

func TestSharedRelation(t *testing.T) {
	root := &VarRef{Var: &Var{Name: "state"}}
	left, right := &Field{Name: "left"}, &Field{Name: "right"}
	leaf := &Field{Name: "leaf"}
	access := func(key Expr, fields ...*Field) *SharedAccess {
		return &SharedAccess{Key: key, Fields: fields}
	}
	piece := access(root, left)
	child := access(root, left, leaf)
	for _, tc := range []struct {
		name             string
		a, b             *SharedAccess
		want             AccessRelation
		covers, overlaps bool
	}{
		{"whole", access(root), access(root), SharedEqual, true, true},
		{"same piece", piece, access(&VarRef{Var: root.Var}, left), SharedEqual, true, true},
		{"whole covers child", access(root), child, SharedAncestor, true, true},
		{"parent", piece, child, SharedAncestor, true, true},
		{"child", child, piece, SharedDescendant, false, true},
		{"siblings", child, access(root, right, leaf), SharedIndependent, false, false},
		{"different field with same name", piece, access(root, &Field{Name: "left"}), SharedIndependent, false, false},
		{"different key with same name", piece, access(&VarRef{Var: &Var{Name: "state"}}, left), SharedIndependent, false, false},
		{"key and contents", piece, access(piece), SharedIndependent, false, false},
		{"nested key", access(piece), access(access(root, left), leaf), SharedAncestor, true, true},
	} {
		got := SharedRelation(tc.a, tc.b)
		if got != tc.want || got.Covers() != tc.covers || got.Overlaps() != tc.overlaps {
			t.Errorf("%s: got relation %d, covers %t, overlaps %t", tc.name, got, got.Covers(), got.Overlaps())
		}
	}
}
