package check

import (
	"slices"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// Una escritura a través de una portilla cambia la caja que ven todas sus
// manijas, incluidas las que ya se clonaron. Resuelve el origen con el mismo
// recorrido que sigue las copias, campos, llamadas y callbacks.
func (s *threadBoundSources) bindBoxWrites(locks []*ir.LockTarget) {
	s.boxWrites = make(map[*ir.HandleNew][]*ir.Var)
	for {
		changed := false
		for _, lock := range locks {
			if len(s.bindings[lock.Value]) <= 1 {
				continue
			}
			// Una escritura puede instalar otra manija que se toma en otro
			// lock. Conserva las asociaciones descubiertas en cada vuelta.
			s.trace(lock.Port, nil, nil, nil, func(origin ir.Expr, _ *threadBoundCall) *threadBound {
				if box, ok := origin.(*ir.HandleNew); ok && !slices.Contains(s.boxWrites[box], lock.Value) {
					s.boxWrites[box] = append(s.boxWrites[box], lock.Value)
					changed = true
				}
				return nil
			})
		}
		if !changed {
			return
		}
	}
}

func (s *threadBoundSources) boxWrite(box *ir.HandleNew, at, path []string, selectOrigin threadBoundOrigin) *threadBound {
	switch {
	case len(at) == 0:
		path = append(path, "field v")
	case at[0] == "field v":
		at = at[1:]
	default:
		return nil
	}
	for _, v := range s.boxWrites[box] {
		// La primera ligadura es la entrada al permiso. Las demás son
		// escrituras que otra manija puede observar si el lock entra.
		for _, write := range s.bindings[v][1:] {
			var found *threadBound
			switch {
			case taskPathPrefix(at, write.dest):
				found = s.bindingValue(write, at[len(write.dest):], path, nil, selectOrigin)
			case taskPathPrefix(write.dest, at):
				found = s.bindingValue(write, nil, slices.Concat(path, write.dest[len(at):]), nil, selectOrigin)
			}
			if found != nil {
				return found
			}
		}
	}
	return nil
}
