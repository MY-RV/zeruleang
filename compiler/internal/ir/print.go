package ir

// TextFormat describe los tipos alcanzables y las llamadas implícitas de
// una impresión. Es plano incluso si un campo vuelve al tipo que lo contiene.
type TextFormat struct {
	Composite bool
	Types     []Type
	Calls     []*Stringify
}

func (f *TextFormat) Waits() bool {
	for _, call := range f.Calls {
		if FuncWaits(call.Method) {
			return true
		}
	}
	return false
}

// CompositeText toma un único préstamo de X. Walk también visita las
// llamadas de Format para el análisis de esperas, errores y afinidad.
type CompositeText struct {
	X      Expr
	Format *TextFormat
	Views  ContainerViews
}

func (*CompositeText) Type() Type { return String }
