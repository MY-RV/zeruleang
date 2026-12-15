package ir

import "testing"

func TestCanWidenLosslessBoundaries(t *testing.T) {
	for _, tc := range []struct {
		from, to Type
		want     bool
	}{
		{I32, I32, true},
		{Bool, Bool, false},
		{U32, I32, false},
		{U32, I64, true},
		{I32, U64, false},
		{I16, F32, true},
		{I32, F32, false},
		{U32, F64, true},
		{U64, F64, false},
		{F32, F64, true},
		{F64, F32, false},
		{F32, I64, false},
	} {
		if got := CanWiden(tc.from, tc.to); got != tc.want {
			t.Errorf("CanWiden(%s, %s) = %t, want %t", tc.from, tc.to, got, tc.want)
		}
	}
}
