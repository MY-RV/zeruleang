package check

import (
	"math"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) usesMemory() bool {
	if c.module == nil {
		return false
	}
	if c.module.Package == ir.MemoryModule {
		return true
	}
	for _, imp := range c.module.Imports {
		if m := imp.Decl.DeclModule(); m != nil && m.Package == ir.MemoryModule {
			return true
		}
	}
	return false
}

// Los métodos nativos tienen exactamente la firma del contrato zerulean. Los
// proporciona el runtime, igual que el constructor de la arena.
func (c *checker) nativeMemoryMethods(st *ir.Struct) {
	methods := map[string]*ir.Func{}
	c.methods[st] = methods
	for _, method := range c.interfaces["Memory"].Methods {
		f := *method
		f.Owner = st
		f.Receiver = &ir.Var{Name: "this", Type: st, Param: true}
		c.slots[&f] = c.slots[method]
		methods[f.Name] = &f
	}
	if ir.IsArenaMem(st) {
		methods["new"] = &ir.Func{Name: "new", Owner: st, Module: st.Module, Vis: "pub", Associated: true, Ret: st}
	}
}

// El dueño inferido y las opciones de inicialización todavía no se pueden
// expresar como una firma zerulean. Una sola extensión sirve a todo Memory.
func memoryMethod(t ir.Type, name string) bool {
	switch name {
	case "at", "uninit", "reinterpret", "bytes":
		return ir.IsSystemMem(t)
	}
	_, ok := builtinMemMethods[name]
	return ok && ir.IsMemory(t)
}

func memoryName(sel *syntax.Selector) string {
	if id, ok := unparen(sel.X).(*syntax.Ident); ok {
		return id.Name
	}
	return "memoria"
}

func containsOwner(t ir.Type) bool {
	return ir.ContainsOwned(t, func(t ir.Type) bool { return t.Kind() == ir.KOwner })
}

func (c *checker) memHint(call *syntax.Call, sel *syntax.Selector, receiver ir.Type, types []*syntax.TypeExpr) ir.Type {
	switch sel.Name {
	case "at", "uninit", "reinterpret":
		if len(types) == 1 {
			return rawResult(sel.Name, c.resolveType(types[0]))
		}
		return ir.Invalid
	case "bytes":
		return ir.ArrayOf(ir.U8)
	}
	m, ok := builtinMemMethods[sel.Name]
	if !ok {
		return ir.Invalid
	}
	if m.array && len(types) == 1 {
		return m.result(receiver, c.resolveType(types[0]))
	}
	if !m.array && len(call.Args) == 1 {
		return m.result(receiver, c.typeHint(call.Args[0]))
	}
	return ir.Invalid
}

func (c *checker) memCall(call *syntax.Call, sel *syntax.Selector, receiver ir.Expr, types []*syntax.TypeExpr) ir.Expr {
	switch sel.Name {
	case "at", "uninit", "reinterpret", "bytes":
		return c.rawMemCall(call, sel, receiver, types)
	}
	m, ok := builtinMemMethods[sel.Name]
	if !ok {
		c.errf(sel.Pos, "%s no tiene el método %s", receiver.Type(), sel.Name)
		return bad
	}
	defer c.hold(receiver)()
	if m.array {
		return c.memAlloc(call, sel, receiver, types, m)
	}
	if len(types) != 0 || len(call.Args) != 1 {
		c.errf(call.Pos, "%s pide un valor e infiere su tipo; usa %s.%s(valor)", sel.Name, memoryName(sel), sel.Name)
		return bad
	}
	arg := call.Args[0]
	value := c.ownedExpr(arg, ir.Invalid)
	t := value.Type()
	if t == ir.Invalid {
		return bad
	}
	if t == ir.Void || t == ir.Never || containsStoredGroup(t) {
		c.errf(arg.ExprPos(), "%s necesita un valor que se pueda guardar", sel.Name)
		return bad
	}
	value = c.consume(value, callArgument(sel.Name), arg.ExprPos())
	// También se destruye dentro del runtime si falla la reserva.
	out := &ir.MemCreate{Receiver: receiver, Value: value, T: m.result(receiver.Type(), t), Try: m.try}
	c.recordCleanup(out.T, call.Pos)
	return out
}

func (c *checker) memAlloc(call *syntax.Call, sel *syntax.Selector, receiver ir.Expr, types []*syntax.TypeExpr, m memMethod) ir.Expr {
	if len(types) != 1 || len(call.Args) < 1 || len(call.Args) > 2 {
		c.errf(call.Pos, "usa %s.%s<T>(n) con un tipo y una capacidad; puedes añadir { fill: valor } o { map: función }", memoryName(sel), sel.Name)
		return bad
	}
	elem := c.resolveType(types[0])
	if elem == ir.Invalid {
		return bad
	}
	if containsStoredGroup(elem) {
		c.errf(types[0].Pos, "un space no se guarda en arrays; usa un struct")
		return bad
	}
	n := c.expr(call.Args[0], ir.Usize)
	c.assignable(n, ir.Usize, call.Args[0].ExprPos())
	out := &ir.MemAlloc{Receiver: receiver, Capacity: n, Elem: elem, T: m.result(receiver.Type(), elem), Try: m.try}
	// Tanto el prefijo en construcción como el array completo se sueltan
	// sin esperar, incluso si se llama a dispose de forma explícita.
	c.recordCleanup(out.T, call.Pos)
	if len(call.Args) == 1 {
		return out
	}
	options := c.optionFields(call.Args[1])
	if len(options) != 1 {
		c.errf(call.Args[1].ExprPos(), "%s necesita una sola opción: { fill: valor } o { map: función }", sel.Name)
		return bad
	}
	f := options[0]
	if f.Value == nil {
		f.Value = &syntax.Selector{Pos: f.Pos, Name: f.Name, X: call.Args[1]}
	}
	switch f.Name {
	case "fill":
		if !ir.IsCloneable(elem) {
			c.errf(f.Pos, "fill necesita elementos que se puedan clonar, llegó %s", elem)
			return bad
		}
		if !c.checkTaskClone(elem, f.Pos) {
			return bad
		}
		out.Fill = c.expr(f.Value, elem)
		c.assignable(out.Fill, elem, f.Pos)
		out.Fill = c.consume(out.Fill, transferPurpose{kind: moveFill}, f.Pos)
	case "map":
		expected := ir.FunctionOf([]*ir.Var{{Type: ir.Usize}}, elem, "&")
		out.Map = c.expr(f.Value, expected)
		ft, ok := out.Map.Type().(*ir.Function)
		if !ok || !functionFits(ft, expected) {
			c.errf(f.Pos, "map necesita una función que reciba usize y devuelva %s", elem)
			return bad
		}
		if ft.Mode == "&" {
			c.mutable(out.Map, f.Pos)
		}
		c.borrowArrow(out.Map, f.Pos)
	default:
		c.errf(f.Pos, "%s no tiene la opción %s; usa fill o map", sel.Name, f.Name)
		return bad
	}
	return out
}

func containsUninit(t ir.Type) bool {
	return ir.ContainsOwned(t, func(t ir.Type) bool { return t.Kind() == ir.KUninit })
}

func rawResult(name string, elem ir.Type) ir.Type {
	if elem == ir.Invalid {
		return ir.Invalid
	}
	switch name {
	case "at":
		return ir.PointerOf(elem)
	case "uninit":
		return ir.UninitOf(elem)
	}
	return elem
}

func (c *checker) assumeInit(call *syntax.Call, sel *syntax.Selector, receiver ir.Expr, types []*syntax.TypeExpr) ir.Expr {
	c.requireUnsafe(ir.UnsafeUnstructured, sel.Pos, "assumeInit() solo se llama")
	if len(types) != 0 || len(call.Args) != 0 {
		c.errf(call.Pos, "assumeInit() no recibe tipos ni argumentos")
		return bad
	}
	elem := receiver.Type().(*ir.Uninit).Elem
	receiver = c.consume(receiver, callArgument(sel.Name), sel.Pos)
	return &ir.RawMem{Receiver: receiver, Name: sel.Name, T: elem}
}

func (c *checker) rawMemCall(call *syntax.Call, sel *syntax.Selector, receiver ir.Expr, types []*syntax.TypeExpr) ir.Expr {
	c.requireUnsafe(ir.UnsafeUnstructured, sel.Pos, "mem."+sel.Name+"() solo se llama")
	out := &ir.RawMem{Receiver: receiver, Name: sel.Name}
	if sel.Name == "bytes" {
		if len(types) != 0 || len(call.Args) != 1 {
			c.errf(call.Pos, "usa mem.bytes(p) con una dirección @T")
			return bad
		}
		out.Arg = c.expr(call.Args[0], ir.Invalid)
		if out.Arg.Type() == ir.Invalid {
			return bad
		}
		ptr, ok := out.Arg.Type().(*ir.Pointer)
		if !ok {
			c.errf(call.Pos, "mem.bytes necesita una dirección @T, llegó %s", out.Arg.Type())
			return bad
		}
		layout := rawLayout(ptr.Elem)
		if !layout.readable {
			c.errf(call.Pos, "mem.bytes necesita un tipo sin relleno ni nada que soltar, llegó %s; usa números o un struct #[layout(\"c\")] sin relleno", ptr.Elem)
			return bad
		}
		out.T = ir.ArrayOf(ir.U8)
		return out
	}
	if len(types) != 1 {
		c.errf(call.Pos, "mem.%s pide un tipo explícito; usa mem.%s<T>(…)", sel.Name, sel.Name)
		return bad
	}
	elem := c.resolveType(types[0])
	if elem == ir.Invalid {
		return bad
	}
	if containsStoredGroup(elem) {
		c.errf(types[0].Pos, "un space no se guarda en memoria; usa un struct")
		return bad
	}
	out.T = rawResult(sel.Name, elem)
	if sel.Name == "uninit" {
		if len(call.Args) != 0 {
			c.errf(call.Pos, "mem.uninit<T>() no recibe argumentos")
			return bad
		}
		return out
	}
	if len(call.Args) != 1 {
		c.errf(call.Pos, "mem.%s<T>() pide un argumento", sel.Name)
		return bad
	}
	arg := call.Args[0]
	if sel.Name == "at" {
		out.Arg = c.expr(arg, ir.Usize)
		c.assignable(out.Arg, ir.Usize, arg.ExprPos())
		return out
	}
	value := c.expr(arg, ir.Invalid)
	if value.Type() == ir.Invalid {
		return bad
	}
	from, to := rawLayout(value.Type()), rawLayout(elem)
	switch {
	case !to.anyBits:
		c.errf(types[0].Pos, "mem.reinterpret necesita un destino donde valga cualquier combinación de bits, llegó %s", elem)
	case !from.readable:
		c.errf(arg.ExprPos(), "mem.reinterpret necesita un origen sin relleno ni nada que soltar, llegó %s", value.Type())
	case from.size != to.size:
		c.errf(call.Pos, "mem.reinterpret necesita el mismo tamaño: %s ocupa %d bytes y %s ocupa %d", value.Type(), from.size, elem, to.size)
	default:
		out.Arg = c.consume(value, callArgument(sel.Name), arg.ExprPos())
		return out
	}
	return bad
}

// El ABI de zerulean usa usize de 64 bits. Leer todos los bytes exige ausencia
// de relleno, mientras que el destino puede tenerlo si admite todo patrón.
type memoryLayout struct {
	size, align       uint64
	readable, anyBits bool
}

func rawLayout(t ir.Type) memoryLayout {
	seen := map[ir.Type]memoryLayout{}
	var layout func(ir.Type) memoryLayout
	layout = func(t ir.Type) (result memoryLayout) {
		if l, ok := seen[t]; ok {
			return l
		}
		seen[t] = memoryLayout{}
		defer func() { seen[t] = result }()
		var size uint64
		switch {
		case ir.IsInt(t):
			size = uint64(ir.Bits(t)) / 8
		case t == ir.F64 || t.Kind() == ir.KPointer:
			size = 8
		case t == ir.F32 || t == ir.Rune:
			size = 4
		case t == ir.Bool:
			size = 1
		}
		if size != 0 {
			return memoryLayout{size, size, true, ir.IsNumeric(t)}
		}
		switch t := t.(type) {
		case *ir.Array:
			n, ok := t.Len.(ir.ArrayLength)
			if !ok {
				return memoryLayout{}
			}
			l := layout(t.Elem)
			if n != 0 && l.size > math.MaxInt64/uint64(n) {
				return memoryLayout{}
			}
			l.size *= uint64(n)
			return l
		case *ir.Struct:
			if !t.Attrs.LayoutC || t.RustPath != "" || t.Protocols["[dispose]"] != nil {
				return memoryLayout{}
			}
			l := memoryLayout{0, 1, true, true}
			pad := func(align uint64) {
				if rem := l.size % align; rem != 0 {
					l.size += align - rem
					l.readable = false
				}
			}
			for _, f := range t.Fields {
				field := layout(f.Type)
				if field.align == 0 {
					return memoryLayout{}
				}
				pad(field.align)
				if l.size > math.MaxInt64-field.size {
					return memoryLayout{}
				}
				l.size += field.size
				l.align = max(l.align, field.align)
				l.readable = l.readable && field.readable
				l.anyBits = l.anyBits && field.anyBits
			}
			pad(l.align)
			if l.size <= math.MaxInt64 {
				return l
			}
		}
		return memoryLayout{}
	}
	return layout(t)
}
