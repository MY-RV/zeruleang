package ir

// Time is a native, copyable time value supplied by zr:time.
type Time struct{ Name string }

func (*Time) Kind() Kind       { return KTime }
func (t *Time) String() string { return t.Name }

var Duration = &Time{Name: "Duration"}
var Instant = &Time{Name: "Instant"}

type TimeCall struct {
	X    Expr
	Name string
	Args []Expr
	T    Type
}

func (e *TimeCall) Type() Type { return e.T }
