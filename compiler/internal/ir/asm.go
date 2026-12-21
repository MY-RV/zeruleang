package ir

type AsmArch struct{ Enum *Enum }

func (e *AsmArch) Type() Type { return e.Enum }

type AsmHas struct {
	Feature string
	Aarch64 bool
	X86     bool // x86 y x86_64 usan la misma detección.
}

func (e *AsmHas) Type() Type { return Bool }

type AsmExec struct {
	Template string // Llaves literales duplicadas y operandos con nombres internos.
	Inputs   []Expr
	Clobbers []string
	T        Type
}

func (e *AsmExec) Type() Type { return e.T }
