package ir

import "testing"

func TestPointerSubstitution(t *testing.T) {
	param := &TypeParam{Name: "T"}
	generic := PointerOf(FixedArrayOf(PointerOf(param), ArrayLength(2)))
	got := Substitute(generic, map[*TypeParam]Type{param: String})
	want := PointerOf(FixedArrayOf(PointerOf(String), ArrayLength(2)))
	if got != want || IsCopy(got) || !IsCloneable(got) {
		t.Fatalf("pointer: %v, expected interned type %v without an automatic copy", got, want)
	}
}
