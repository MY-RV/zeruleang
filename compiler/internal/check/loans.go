package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// Préstamos de vistas, cursores y arrows.

type loan struct {
	frozen       bool // proyección de IRef.v, también a través de un alias
	systemMemory bool // almacenamiento directo del sistema, aun si se presta la variable
	staticMemory bool // un parámetro Memory recibió una constante
	copyAt       viewCopySite
	capture      bool // el entorno debe seguir en su lugar hasta el último uso
	v            *ir.Var
	path, mode   string
}

func hasLockLoan(loans []loan) bool {
	for _, l := range loans {
		if l.v != nil && l.v.LockValue {
			return true
		}
	}
	return false
}

func hasFrozenLoan(loans []loan) bool {
	for _, l := range loans {
		if l.frozen {
			return true
		}
	}
	return false
}

func hasCaptureLoan(loans []loan) bool {
	for _, l := range loans {
		if l.capture {
			return true
		}
	}
	return false
}

func hasExclusiveOrigin(loans []loan) bool {
	for _, l := range loans {
		if l.v != nil && ir.ContainsExclusive(l.v.Type) {
			return true
		}
	}
	return false
}

func (c *checker) borrowed(v *ir.Var) bool { return c.borrowedPath(v, "") }
func (c *checker) borrowedPath(v *ir.Var, path string) bool {
	for _, loop := range c.loops {
		if loop.borrowed == v && overlap(loop.borrowedPath, path) {
			return true
		}
	}
	return false
}
func (c *checker) hold(x ir.Expr) func() {
	n := len(c.loans)
	c.borrowExpr(x)
	return func() { c.loans = c.loans[:n] }
}
func (c *checker) hasReadLoan(v *ir.Var, path string) bool {
	read := func(ls []loan) bool {
		for _, l := range ls {
			if l.v == v && overlap(l.path, path) && l.mode == "" {
				return true
			}
		}
		return false
	}
	if read(c.loans) {
		return true
	}
	for view, ls := range c.st.viewLoans {
		if c.viewLive(view) && read(ls) {
			return true
		}
	}
	for _, ls := range c.st.ownerLoans {
		if read(ls) {
			return true
		}
	}
	for _, ls := range c.st.arrowLoans {
		if read(ls) {
			return true
		}
	}
	return false
}
func (c *checker) checkLoans(v *ir.Var, path, mode string, p syntax.Pos) {
	if v == nil {
		return
	}
	checkCursor := func(loans []loan) bool {
		for _, l := range loans {
			if l.v == v && overlap(l.path, path) && (mode != "" || l.mode != "") {
				c.errf(p, "%s tiene un préstamo activo de un iterador; termina el recorrido antes de modificar o mover", v.Name)
				return true
			}
		}
		return false
	}
	for owner, loans := range c.st.ownerLoans {
		if !cursorType(owner.Type) {
			for _, l := range loans {
				if l.v == v && overlap(l.path, path) && mode != "" {
					c.errf(p, "%s está prestada a %s; suelta el dueño antes de mover o soltar la memoria", v.Name, owner.Name)
					return
				}
			}
			continue
		}
		if checkCursor(loans) {
			return
		}
	}
	for _, loop := range c.loops {
		if checkCursor(loop.cursorLoans) {
			return
		}
	}
	for view, loans := range c.st.viewLoans {
		if !c.viewLive(view) {
			continue
		}
		for _, l := range loans {
			if l.v == v && overlap(l.path, path) && (mode != "" || l.mode != "") {
				if view.MutableView {
					c.errf(p, "%s tiene un préstamo exclusivo activo; termina de usar %s primero", v.Name, view.Name)
					return
				}
				c.errf(p, "%s tiene una vista prestada activa; usa clone o termina su scope antes de modificar o mover", v.Name)
				return
			}
		}
	}
	for _, loans := range c.st.arrowLoans {
		for _, l := range loans {
			if l.v == v && overlap(l.path, path) && (mode != "" || l.mode != "") {
				c.errf(p, "%s tiene un préstamo activo de una arrow; usa clone o termina su scope antes de modificar o mover", v.Name)
				return
			}
		}
	}
	for _, l := range c.loans {
		if l.v == v && overlap(l.path, path) && (mode != "" || l.mode != "") {
			c.errf(p, "%s se usa con préstamos incompatibles en la misma expresión (préstamo activo); usa otra variable o clone", v.Name)
			return
		}
	}
}
func (c *checker) borrowExpr(x ir.Expr) {
	c.loans = append(c.loans, c.loanOrigins(x)...)
}
