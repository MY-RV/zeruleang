package ir

type AsmArch struct{ Enum *Enum }

func (e *AsmArch) Type() Type { return e.Enum }

// IsTargetArch reports an Asm:arch() value known at compile time.
func IsTargetArch(e Expr) bool {
	switch e := e.(type) {
	case *AsmArch:
		return true
	case *VarRef:
		return e.Var.TargetArch
	default:
		return false
	}
}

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
