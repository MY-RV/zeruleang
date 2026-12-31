package check

import "github.com/my-rv/zeruleang/compiler/internal/ir"

// Una espera con plazo o cancelación entrega el resultado solo en la ruta de éxito.
// Se conserva la identidad de la tarea, aunque después se mueva la manija.
type timedDelivery struct {
	variable *ir.Var
	present  bool
	receipt  taskReceipt
}

func (s *flowState) bindTimedWait(join *ir.TaskJoin, vars []*ir.Var) {
	if !join.Interruptible() || join.Repeat || join.SharedResult != nil {
		return
	}
	for _, receipt := range s.receipts(join.X) {
		for i, v := range vars {
			if v.Name == "_" || v.Type.Kind() != ir.KOptional {
				continue
			}
			if s.timed == nil {
				s.timed = map[timedDelivery]bool{}
			}
			s.timed[timedDelivery{v, i < len(vars)-1, receipt}] = true
		}
	}
}

// No se marca como entrega incondicional al entrar en una rama. Al
// reunirla con la de interrupción, otra prueba del error aún permite reintentar.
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
