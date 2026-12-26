package ir

// Una manija opaca de zr:sync. Al clonarla se comparte el estado.
var CancelToken = &Struct{Name: "CancelToken", Vis: "pub"}

type CancelCall struct {
	Receiver Expr // nil en :new
	Name     string
	T        Type
}

func (e *CancelCall) Type() Type { return e.T }

// El orden importa si ambas opciones son llamadas con efectos.
type WaitOptions struct {
	Timeout, Cancel Expr
	CancelFirst     bool
}

func (o WaitOptions) Interruptible() bool { return o.Timeout != nil || o.Cancel != nil }
