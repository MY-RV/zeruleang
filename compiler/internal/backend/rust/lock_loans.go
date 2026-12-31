package rust

import "github.com/my-rv/zeruleang/compiler/internal/ir"

type lockLoan struct {
	target *ir.LockTarget
	get    string
}

// En una sentencia que pasa el token, la guarda temporal de cada copia
// debe caer antes de la reentrada, incluso dentro de la lista de argumentos.
func (e *emitter) inlineLockPlace(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.FieldRef:
		return e.inlineLockPlace(x.X)
	case *ir.Index:
		return !ir.IsText(x.X.Type()) && x.X.Type() != ir.TextRunes && e.inlineLockPlace(x.X)
	case *ir.VarRef:
		for _, l := range e.lockLoans {
			if l.target.Value == x.Var && e.captureNames[x.Var] == "(*"+l.get+")" {
				return true
			}
		}
	}
	return false
}

// Un Held por tramo sin reentrada. Los campos hermanos se prestan desde
// el mismo &mut. Al pasar el token debe caer también la guarda dinámica,
// incluso si Rust ya dio por terminado el préstamo de la última vista.
func (e *emitter) lockStatements(stmts []ir.Stmt) {
	type activeLoan struct {
		lockLoan
		guard, prior string
	}
	var loans []activeLoan
	for _, l := range e.lockLoans {
		if name := e.captureNames[l.target.Value]; name == "(*"+l.get+")" {
			loans = append(loans, activeLoan{lockLoan: l, prior: name})
		}
	}
	for _, s := range stmts {
		for i := range loans {
			l := &loans[i]
			v := l.target.Value
			reentry, access := false, false
			ir.Walk(s, func(node any) bool {
				if x, ok := node.(ir.Expr); ok && l.target.Reentries[x] {
					reentry = true
					return false
				}
				switch x := node.(type) {
				case *ir.VarRef:
					access = access || x.Var == v
				case *ir.Assign:
					access = access || x.Var == v
				}
				return !reentry
			})
			if reentry {
				if l.guard != "" {
					e.line("::std::mem::drop(%s);", l.guard)
					e.captureNames[v], l.guard = l.prior, ""
				}
			} else if access && l.guard == "" {
				mut := ""
				if l.target.Write {
					mut = "mut "
				}
				l.guard = e.fresh("loan")
				name := e.fresh("locked")
				e.line("let %s%s = %s;", mut, l.guard, l.get)
				e.line("let %s = &%s*%s;", name, mut, l.guard)
				e.captureNames[v] = "(*" + name + ")"
			}
		}
		e.stmt(s)
	}
	for _, l := range loans {
		e.captureNames[l.target.Value] = l.prior
	}
}
