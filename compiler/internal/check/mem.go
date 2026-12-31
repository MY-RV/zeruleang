package check

import (
	"math"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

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
	return "memory"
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
		c.errf(sel.Pos, "%s has no method %s", receiver.Type(), sel.Name)
		return bad
	}
	defer c.hold(receiver)()
	if m.array {
		return c.memAlloc(call, sel, receiver, types, m)
	}
	if len(types) != 0 || len(call.Args) != 1 {
		c.errf(call.Pos, "%s takes a value and infers its type; use %s.%s(value)", sel.Name, memoryName(sel), sel.Name)
		return bad
	}
	arg := call.Args[0]
	value := c.ownedExpr(arg, ir.Invalid)
	t := value.Type()
	if t == ir.Invalid {
		return bad
	}
	if t == ir.Void || t == ir.Never || containsStoredGroup(t) {
		c.errf(arg.ExprPos(), "%s needs a storable value", sel.Name)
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
		c.errf(call.Pos, "use %s.%s<T>(n) with a type and a capacity; optionally add { fill: value } or { map: function }", memoryName(sel), sel.Name)
		return bad
	}
	elem := c.resolveType(types[0])
	if elem == ir.Invalid {
		return bad
	}
	if containsStoredGroup(elem) {
		c.errf(types[0].Pos, "an argument group cannot be stored in an array; use a struct")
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
		c.errf(call.Args[1].ExprPos(), "%s takes one option: { fill: value } or { map: function }", sel.Name)
		return bad
	}
	f := options[0]
	if f.Value == nil {
		f.Value = &syntax.Selector{Pos: f.Pos, Name: f.Name, X: call.Args[1]}
	}
	switch f.Name {
	case "fill":
		if !ir.IsCloneable(elem) {
			c.errf(f.Pos, "fill needs cloneable elements, got %s", elem)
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
			c.errf(f.Pos, "map needs a function that takes usize and returns %s", elem)
			return bad
		}
		if ft.Mode == "&" {
			c.mutable(out.Map, f.Pos)
		}
		c.borrowArrow(out.Map, f.Pos)
	default:
		c.errf(f.Pos, "%s has no option %s; use fill or map", sel.Name, f.Name)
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
	c.requireUnsafe(ir.UnsafeUnstructured, sel.Pos, "assumeInit() can only be called")
	if len(types) != 0 || len(call.Args) != 0 {
		c.errf(call.Pos, "assumeInit() takes no type arguments or arguments")
		return bad
	}
	elem := receiver.Type().(*ir.Uninit).Elem
	receiver = c.consume(receiver, callArgument(sel.Name), sel.Pos)
	return &ir.RawMem{Receiver: receiver, Name: sel.Name, T: elem}
}

func (c *checker) rawMemCall(call *syntax.Call, sel *syntax.Selector, receiver ir.Expr, types []*syntax.TypeExpr) ir.Expr {
	c.requireUnsafe(ir.UnsafeUnstructured, sel.Pos, "mem."+sel.Name+"() can only be called")
	out := &ir.RawMem{Receiver: receiver, Name: sel.Name}
	if sel.Name == "bytes" {
		if len(types) != 0 || len(call.Args) != 1 {
			c.errf(call.Pos, "use mem.bytes(p) with an @T address")
			return bad
		}
		out.Arg = c.expr(call.Args[0], ir.Invalid)
		if out.Arg.Type() == ir.Invalid {
			return bad
		}
		ptr, ok := out.Arg.Type().(*ir.Pointer)
		if !ok {
			c.errf(call.Pos, "mem.bytes needs an @T address, got %s", out.Arg.Type())
			return bad
		}
		layout := rawLayout(ptr.Elem)
		if !layout.readable {
			c.errf(call.Pos, "mem.bytes needs a type with no padding and nothing to drop, got %s; use numbers or a #[layout(\"c\")] struct with no padding", ptr.Elem)
			return bad
		}
		out.T = ir.ArrayOf(ir.U8)
		return out
	}
	if len(types) != 1 {
		c.errf(call.Pos, "mem.%s needs an explicit type; use mem.%s<T>(…)", sel.Name, sel.Name)
		return bad
	}
	elem := c.resolveType(types[0])
	if elem == ir.Invalid {
		return bad
	}
	if containsStoredGroup(elem) {
		c.errf(types[0].Pos, "an argument group cannot be stored in memory; use a struct")
		return bad
	}
	out.T = rawResult(sel.Name, elem)
	if sel.Name == "uninit" {
		if len(call.Args) != 0 {
			c.errf(call.Pos, "mem.uninit<T>() takes no arguments")
			return bad
		}
		return out
	}
	if len(call.Args) != 1 {
		c.errf(call.Pos, "mem.%s<T>() takes one argument", sel.Name)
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
		c.errf(types[0].Pos, "mem.reinterpret needs a target type where every bit pattern is valid, got %s", elem)
	case !from.readable:
		c.errf(arg.ExprPos(), "mem.reinterpret needs a source type with no padding and nothing to drop, got %s", value.Type())
	case from.size != to.size:
		c.errf(call.Pos, "mem.reinterpret needs matching sizes: %s is %d bytes and %s is %d", value.Type(), from.size, elem, to.size)
	default:
		out.Arg = c.consume(value, callArgument(sel.Name), arg.ExprPos())
		return out
	}
	return bad
}

// Leer todos los bytes exige ausencia de relleno, mientras que el destino puede
// tenerlo si admite todo patrón. El relleno depende del ancho de las direcciones.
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
		case t == ir.Usize || t == ir.Isize || t.Kind() == ir.KPointer:
			size = ir.TargetPointerBits / 8
		case ir.IsInt(t):
			size = uint64(ir.Bits(t)) / 8
		case t == ir.F64:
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
			if !t.Attrs.LayoutC || t.COpaque || t.RustPath != "" || t.Protocols["[dispose]"] != nil {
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
