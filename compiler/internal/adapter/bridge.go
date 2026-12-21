// Package adapter defines the contract between a library adapter and the compiler.
package adapter

// Bridge implements a function whose zerulean signature the adapter supplied.
type Bridge interface {
	Waits() bool
}

// Wrapper emits a standalone function using the same parameter names as the signature.
type Wrapper interface {
	Bridge
	RustBody(errorType string) string
}

// Call describes a bridge instantiated at the zerulean call site. Rust infers
// generic arguments and validates trait bounds against the concrete inputs.
type Call struct {
	Path        string
	Async       bool
	Result      bool
	ReturnInput string // A plain generic result identical to this input.
	Inputs      []Input
	Convert     func(value, errorType string) string
}

type Input struct {
	Convert  func(value string) string
	Generic  bool
	Future   bool // the caller must present a callback returning a future
	Callback bool // rustdoc's bounds describe a callable argument
}

func (c *Call) Waits() bool { return c.Async }

// CFunction keeps the original linker symbol even when zerulean renames the import.
type CFunction struct {
	Link, Symbol string
	// Un char por valor llega a zerulean como u8, pero su signo en la llamada
	// depende del destino.
	CharParams map[int]bool
	CharRet    bool
}

func (*CFunction) Waits() bool { return false }
