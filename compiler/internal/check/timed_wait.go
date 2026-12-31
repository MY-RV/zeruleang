package check

import (
	"slices"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Una espera con plazo o cancelación entrega el resultado solo en la ruta de éxito.
// Se conserva la identidad de la tarea, aunque después se mueva la manija.
type timedDelivery struct {
	variable *ir.Var
	present  bool
	receipt  taskReceipt
}

// Guardar el origen antes de que el movimiento invalide la variable.
func (s *flowState) timedReceipts(value ir.Expr) []taskReceipt {
	if value.Type().Kind() != ir.KResult {
		return nil
	}
	var receipts []taskReceipt
	switch x := value.(type) {
	case *ir.TaskJoin:
		if !x.Interruptible() || x.Repeat || x.SharedResult != nil {
			return nil
		}
		receipts = s.receipts(x.X)
	case *ir.VarRef:
		for proof := range s.timed {
			if proof.variable == x.Var {
				receipts = append(receipts, proof.receipt)
			}
		}
	}
	return receipts
}

func (s *flowState) bindTimedWait(receipts []taskReceipt, vars []*ir.Var) {
	for _, receipt := range receipts {
		// El plazo anterior no dice nada sobre el nuevo intento.
		for proof := range s.timed {
			if proof.receipt == receipt {
				delete(s.timed, proof)
			}
		}
		for i, v := range vars {
			if v.Name == "_" || v.Type.Kind() != ir.KOptional && v.Type.Kind() != ir.KResult {
				continue
			}
			if s.timed == nil {
				s.timed = map[timedDelivery]bool{}
			}
			s.timed[timedDelivery{v, i < len(vars)-1, receipt}] = true
		}
	}
}

// Un booleano conserva la prueba aunque luego se reasigne el error.
func (s *flowState) bindTimedTest(v *ir.Var, x ir.Expr) {
	if v.Type != ir.Bool || v.Name == "_" || len(s.timed) == 0 {
		return
	}
	positive := true
	for {
		switch n := x.(type) {
		case *ir.Unary:
			if n.Op != "!" {
				return
			}
			positive, x = !positive, n.X
		case *ir.Binary:
			if n.Op != "==" && n.Op != "!=" {
				return
			}
			literal, other := n.Y, n.X
			if _, ok := literal.(*ir.Const); !ok {
				literal, other = other, literal
			}
			b, ok := literal.(*ir.Const)
			if !ok || b.T != ir.Bool {
				return
			}
			if (n.Op == "==") != (b.Text == "true") {
				positive = !positive
			}
			x = other
		case *ir.HasValue:
			x = n.X
		case *ir.VarRef:
			for proof := range s.timed {
				if proof.variable == n.Var {
					s.timed[timedDelivery{v, proof.present == positive, proof.receipt}] = true
				}
			}
			return
		default:
			return
		}
	}
}

func (s *flowState) timedTestFacts(v *ir.Var, truth bool) {
	for test := range s.timed {
		if test.variable != v {
			continue
		}
		delivered := truth == test.present
		for proof := range s.timed {
			if proof.receipt == test.receipt {
				s.known[localPresence{v: proof.variable}] = delivered == proof.present
			}
		}
	}
}

// Al reunir las ramas no se da por entregado: si la espera se interrumpió, se puede
// volver a esperar aunque la otra rama haya usado el resultado.
func (s *flowState) delivered(receipt taskReceipt) bool {
	if s.waitedReceipts[receipt] {
		return true
	}
	for proof := range s.timed {
		if proof.receipt == receipt {
			if present, known := s.known[localPresence{v: proof.variable}]; known && present == proof.present {
				return true
			}
		}
	}
	return false
}

// Cada continue vuelve por separado. Una unión previa conserva solo las pruebas comunes.
func (c *checker) checkTimedIterations(loop *loopCtx, entry *flowState, paths []*flowState, pos syntax.Pos) {
	for _, task := range loop.timedWaits {
		for _, receipt := range entry.receipts(task) {
			for _, path := range paths {
				if path.dead || !path.delivered(receipt) || entry.delivered(receipt) {
					continue
				}
				if slices.Contains(path.receipts(task), receipt) {
					c.errf(pos, "task result has already been moved out before the next iteration; break after a successful wait")
					return
				}
			}
		}
	}
}
