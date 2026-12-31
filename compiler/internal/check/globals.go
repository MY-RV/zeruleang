package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
	"slices"
)

// La protección es léxica. La necesidad de proteger el lugar se conoce
// después de resolver los cuerpos, incluidas las llamadas entre módulos.
type globalSite struct {
	info *varInfo
	pos  syntax.Pos
}

func (c *checker) globalAccess(info *varInfo, pos syntax.Pos) {
	v := info.v
	if v.Global == nil || slices.Contains(c.locks, v.Global) {
		return
	}
	for _, a := range c.st.manual {
		if a.status == held {
			for _, t := range a.targets {
				if t.Global == v.Global {
					return
				}
			}
		}
	}
	c.globalUses[globalSite{info, pos}] = c.unsafeFrame
}

func (c *checker) checkGlobals(shared map[*ir.Var]bool) {
	if len(c.globalUses) == 0 {
		return
	}
	names := map[*varInfo]string{}
	for name, info := range c.globals {
		names[info] = name
	}
	for use, frame := range c.globalUses {
		if !shared[use.info.v] {
			continue
		}
		name := names[use.info]
		if name == "" {
			name = use.info.v.Name
		}
		before := c.unsafeFrame
		c.unsafeFrame = frame
		c.requireUnsafe(ir.UnsafeStructured, use.pos, "module variable "+name+" is shared; use lock @"+name+" or access it")
		c.unsafeFrame = before
	}
}

// Reutiliza los orígenes de valores de las tareas. Una flecha guardada
// ejecuta su cuerpo al invocarse, no en el lugar donde se construye.
func (s *threadBoundSources) sharedGlobals(p *ir.Program) map[*ir.Var]bool {
	shared := map[*ir.Var]bool{}
	mark := func(v *ir.Var) {
		if v != nil && v.Global != nil {
			shared[v] = true
		}
	}
	unknown, unknownPointer := false, false
	active := map[*ir.Func]bool{}
	merged := map[*ir.Func]bool{}
	var scan func(any, *threadBoundCall)
	visit := func(fn *ir.Func, frame *threadBoundCall) {
		if fn == nil {
			return
		}
		fn = methodOrigin(fn)
		if fn.IsNumberMethod() {
			return
		}
		if fn.Body == nil || fn.Bridge != nil {
			unknown = true
			return
		}
		// En un ciclo pueden cambiar los argumentos. Une las entradas
		// conocidas una vez en vez de omitir la arista de vuelta.
		if merged[fn] {
			return
		}
		if active[fn] || frame == nil {
			merged[fn] = true
			scan(fn.Body, nil)
			return
		}
		active[fn] = true
		scan(fn.Body, frame)
		delete(active, fn)
	}
	follow := func(expr ir.Expr, call *threadBoundCall) {
		// Termina la consulta antes de explorar los destinos para que las
		// marcas temporales de trace no oculten capturas de otra llamada.
		type target struct {
			fn    *ir.Func
			frame *threadBoundCall
		}
		var targets []target
		add := func(fn *ir.Func, frame *threadBoundCall) *threadBound {
			targets = append(targets, target{fn, frame})
			return nil
		}
		switch x := expr.(type) {
		case *ir.Call:
			s.dispatchTargets(x, call, add)
		case *ir.Invoke:
			s.invokeTargets(x, call, add)
		}
		if len(targets) == 0 {
			unknown = true
		}
		for _, target := range targets {
			visit(target.fn, target.frame)
		}
	}
	scan = func(body any, call *threadBoundCall) {
		ir.Walk(body, func(node any) bool {
			if unknown {
				return false
			}
			switch x := node.(type) {
			case *ir.Arrow, *ir.Task:
				return false
			case *ir.VarRef:
				mark(x.Var)
			case *ir.Assign:
				mark(x.Var)
				visit(x.Protocol, nil)
			case *ir.Destructure:
				for _, v := range x.Vars {
					mark(v)
				}
			case *ir.Deref:
				traced := false
				s.trace(x.X, nil, nil, call, func(origin ir.Expr, _ *threadBoundCall) *threadBound {
					if addr, ok := origin.(*ir.Address); ok {
						traced = true
						mark(root(addr.X))
					}
					return nil
				})
				unknownPointer = unknownPointer || !traced
			case *ir.Call:
				follow(x, call)
			case *ir.Invoke:
				follow(x, call)
			case *ir.Block:
				s.cleanupTargets(x, call, func(fn *ir.Func) *threadBound {
					visit(fn, nil)
					return nil
				})
			case *ir.Stringify:
				if ir.FuncWaits(x.Method) {
					follow(&ir.Call{Func: x.Method, Receiver: x.X}, call)
				} else if tp, ok := x.Method.Owner.(*ir.TypeParam); !ok || tp.StringMethod != x.Method {
					visit(x.Method, nil)
				}
			case *ir.Binary:
				visit(x.Protocol, nil)
			case *ir.FieldAssign:
				visit(x.Protocol, nil)
			case *ir.IndexAssign:
				visit(x.Protocol, nil)
			case *ir.PointerAssign:
				visit(x.Protocol, nil)
			case *ir.Loop:
				visit(x.Next, nil)
			case *ir.ArrayCall:
				visit(x.Order, nil)
			case *ir.IterableCall:
				visit(x.Order, nil)
				visit(x.Equality, nil)
				if x.Arg != nil && x.Arg.Type().Kind() == ir.KFunction {
					follow(&ir.Invoke{Fun: x.Arg}, call)
				}
			case *ir.MemAlloc:
				if x.Map != nil {
					follow(&ir.Invoke{Fun: x.Map}, call)
				}
			}
			return true
		})
	}
	for _, fn := range p.Funcs {
		ir.Walk(fn.Body, func(node any) bool {
			switch task := node.(type) {
			case *ir.Task:
				scan(task.Body, nil)
			case *ir.TaskUntil:
				follow(&ir.Invoke{Fun: task.Condition}, nil)
			}
			return !unknown
		})
	}
	// Si se perdió la procedencia de un puntero, cualquier global de la
	// que se haya tomado la dirección puede ser el destino.
	if unknownPointer && !unknown {
		for _, fn := range p.Funcs {
			ir.Walk(fn.Body, func(node any) bool {
				if addr, ok := node.(*ir.Address); ok {
					mark(root(addr.X))
				}
				return true
			})
		}
	}
	if unknown {
		for _, m := range p.Modules {
			for _, g := range m.Globals {
				mark(g.Var)
			}
		}
	}
	return shared
}

// Una restricción de interfaz sobre T no crea una caja de interfaz. Sigue
// las sustituciones de la llamada que eligió el tipo concreto del receptor.
func (s *threadBoundSources) genericTaskMethod(x *ir.Call, call *threadBoundCall) *ir.Func {
	owner := x.Func.Owner
	if _, ok := owner.(*ir.TypeParam); !ok || methodOrigin(x.Func).Body != nil {
		return nil
	}
	for frame := call; frame != nil; frame = frame.parent {
		sub := map[*ir.TypeParam]ir.Type{}
		if site, ok := frame.site.(*ir.Call); ok && site.Func.Origin != nil {
			sub = specializationArguments(site.Func)
		}
		for param, arg := range frame.args {
			if param != nil && arg != nil {
				inferType(param.Type, arg.Type(), sub)
			}
		}
		owner = ir.Substitute(owner, sub)
		if st, ok := owner.(*ir.Struct); ok && st.Base != nil {
			owner = st.Base
		}
		if target := s.methods[owner][x.Func.Name]; target != nil && target.Body != nil {
			return target
		}
	}
	return nil
}

// Solo la raíz de @global.campo es una identidad. Un índice calculado
// puede leer otras globales (incluso la misma) y sigue necesitando permiso.
func (c *checker) globalLockAddress(x syntax.Expr) {
	for {
		switch e := unparen(x).(type) {
		case *syntax.Ident:
			delete(c.globalUses, globalSite{c.lookup(e.Name), e.Pos})
			return
		case *syntax.Selector:
			x = e.X
		case *syntax.Index:
			x = e.X
		default:
			return
		}
	}
}
