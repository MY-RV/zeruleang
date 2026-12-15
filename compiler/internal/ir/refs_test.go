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
