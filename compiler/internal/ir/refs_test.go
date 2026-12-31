package ir

import "testing"

func TestSameSharedKeyPortilla(t *testing.T) {
	root, another := &Var{Name: "caja"}, &Var{Name: "caja"}
	read, write := &Field{Name: "read"}, &Field{Name: "write"}
	port := func(v *Var, field *Field) Expr {
		return &FieldRef{X: &VarRef{Var: v}, Field: field}
	}
	for _, tc := range []struct {
		name string
		b    Expr
		want bool
	}{
		{"misma portilla", port(root, read), true},
		{"another permit from the same handle", port(root, write), false},
		{"another handle with the same name", port(another, read), false},
	} {
		a := port(root, read)
		if SameSharedKey(a, tc.b) != tc.want || SameSharedKey(tc.b, a) != tc.want {
			t.Errorf("%s: expected %t in both directions", tc.name, tc.want)
		}
	}
}

func TestSameSharedKeyStoragePaths(t *testing.T) {
	root := &Var{Name: "state"}
	other := &Var{Name: "state"}
	left, right := &Field{Name: "left"}, &Field{Name: "right"}
	key := &Field{Name: "key"}
	path := func(v *Var, fields ...*Field) Expr {
		var x Expr = &VarRef{Var: v}
		for _, f := range fields {
			x = &FieldRef{X: x, Field: f}
		}
		return x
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
		{"key and contents", field, &FieldRef{X: field, Field: &Field{Name: "v"}}, false},
	} {
		if SameSharedKey(tc.a, tc.b) != tc.want || SameSharedKey(tc.b, tc.a) != tc.want {
			t.Errorf("%s: expected SameSharedKey to be %t in both directions", tc.name, tc.want)
		}
	}
}
