package check

import (
	"maps"
	"slices"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// Préstamos persistentes de un camino. TestFlowState exige un caso para
// cada mapa y comprueba la copia, la fusión y el fin de su vigencia.
type flowLoans struct {
	tokenLoans  map[*ir.Var][]loan
	viewLoans   map[*ir.Var][]loan
	ownerLoans  map[*ir.Var][]loan
	arrowLoans  map[*ir.Arrow][]loan
	staticViews map[*ir.Var]bool
}

func (l flowLoans) copy() flowLoans {
	return flowLoans{
		tokenLoans:  cloneLoans(l.tokenLoans),
		viewLoans:   cloneLoans(l.viewLoans),
		ownerLoans:  cloneLoans(l.ownerLoans),
		arrowLoans:  cloneLoans(l.arrowLoans),
		staticViews: writableClone(l.staticViews),
	}
}

func cloneLoans[K comparable](src map[K][]loan) map[K][]loan {
	dst := make(map[K][]loan, len(src))
	for k, loans := range src {
		dst[k] = slices.Clone(loans)
	}
	return dst
}

// Una variable puede retener cualquiera de los orígenes. El último
// registro de cada arrow prevalece. Una vista debe ser estática en cada rama.
func (l *flowLoans) merge(other flowLoans, first bool) {
	mergeOrigins(l.tokenLoans, other.tokenLoans)
	mergeOrigins(l.viewLoans, other.viewLoans)
	mergeOrigins(l.ownerLoans, other.ownerLoans)
	for a, loans := range other.arrowLoans {
		l.arrowLoans[a] = slices.Clone(loans)
	}
	if first {
		maps.Copy(l.staticViews, other.staticViews)
	} else {
		for v := range l.staticViews {
			if !other.staticViews[v] {
				delete(l.staticViews, v)
			}
		}
	}
}

func mergeOrigins(dst, src map[*ir.Var][]loan) {
	for v, loans := range src {
		for _, origin := range loans {
			if !slices.Contains(dst[v], origin) {
				dst[v] = append(dst[v], origin)
			}
		}
	}
}

func (l *flowLoans) setStaticView(v *ir.Var, static bool) {
	if static {
		l.staticViews[v] = true
	} else {
		delete(l.staticViews, v)
	}
}

func (l *flowLoans) releaseLocal(v *ir.Var) {
	delete(l.tokenLoans, v)
	l.setStaticView(v, false)
	l.releaseView(v)
	l.releaseOwner(v)
}

func (l *flowLoans) releaseView(v *ir.Var)    { delete(l.viewLoans, v) }
func (l *flowLoans) releaseOwner(v *ir.Var)   { delete(l.ownerLoans, v) }
func (l *flowLoans) releaseArrow(a *ir.Arrow) { delete(l.arrowLoans, a) }

func (l *flowLoans) releaseBlock(label string) {
	for a := range l.arrowLoans {
		if a.Scope == label {
			l.releaseArrow(a)
		}
	}
}
