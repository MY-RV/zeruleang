package ir

// Las instancias de una interfaz comparten la declaración y su firma Rust.
// Una llamada por un límite genérico puede pasar por más de una especialización.
func FuncOrigin(f *Func) *Func {
	for f != nil && f.Origin != nil {
		f = f.Origin
	}
	return f
}

// StringableUses conserva el formato de cada argumento, incluidas las
// llamadas a protocolos de sus campos y las envolturas opcionales.
type StringableUses map[*Func]map[Type]*TextFormat

// Dispatch reúne solo las implementaciones seleccionadas por el revisor.
// Stringable agrega también los reenvíos entre parámetros de tipo.
type Dispatch map[*Func]map[*Func]bool

func (d Dispatch) Add(method, impl *Func) {
	method = FuncOrigin(method)
	if d[method] == nil {
		d[method] = map[*Func]bool{}
	}
	d[method][FuncOrigin(impl)] = true
}

func (p *Program) collectDispatch() {
	if p.Dispatch == nil {
		p.Dispatch = Dispatch{}
	}
	for method, types := range p.Stringable {
		for _, format := range types {
			for _, call := range format.Calls {
				p.Dispatch.Add(method, call.Method)
			}
		}
	}
	for _, iface := range p.Interfaces {
		for _, methods := range iface.MethodSets {
			for i, impl := range methods {
				if impl != nil {
					p.Dispatch.Add(iface.Methods[i], impl)
				}
			}
		}
	}
}

// ProtocolCalls enumera las llamadas implícitas que no tienen un nodo Call.
func ProtocolCalls(node any, visit func(*Func)) {
	call := func(f *Func) {
		if f != nil {
			visit(f)
		}
	}
	switch x := node.(type) {
	case *Stringify:
		call(x.Method)
	case *Binary:
		call(x.Protocol)
	case *Assign:
		call(x.Protocol)
	case *FieldAssign:
		call(x.Protocol)
	case *IndexAssign:
		call(x.Protocol)
	case *PointerAssign:
		call(x.Protocol)
	case *Loop:
		call(x.Next)
	case *ArrayCall:
		call(x.Order)
	case *IterableCall:
		call(x.Next)
		call(x.Equality)
		call(x.Order)
	}
}

// Las llamadas ordinarias y las indirectas pueden depender unas de otras.
// Se usa el mismo grafo para suspensiones y para operaciones bloqueantes.
func (d Dispatch) propagate(waits func(*Func) bool, mark func(*Func)) bool {
	changed := false
	for method, implementations := range d {
		if waits(method) {
			continue
		}
		for impl := range implementations {
			if waits(impl) {
				mark(method)
				changed = true
				break
			}
		}
	}
	return changed
}
