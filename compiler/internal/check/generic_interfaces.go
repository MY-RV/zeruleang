package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// Una extensión puede dirigirse a Fuente<T> o a una instancia como Fuente<i32>.
func (c *checker) interfaceReceiver(d *syntax.FuncDecl, base *ir.Interface, params []*ir.TypeParam) (ir.Type, []*ir.TypeParam, bool) {
	te := &syntax.TypeExpr{Pos: d.Pos, Name: d.Receiver}
	for n, arg := range d.ReceiverArgs {
		name := receiverParamName(arg.Type)
		if len(arg.Constraints) != 0 {
			if name == "" {
				c.errf(arg.Type.Pos, "una constraint del receptor necesita un parámetro de tipo; usa T: Constraint")
				return ir.Invalid, nil, false
			}
			params = append(params, c.makeTypeParams([]*syntax.TypeParam{{Name: name, Pos: arg.Type.Pos, Constraints: arg.Constraints}})...)
		} else if n < len(base.TypeParams) && name == base.TypeParams[n].Name && c.typeParams[name] == nil {
			c.typeParams[name] = base.TypeParams[n]
			params = append(params, base.TypeParams[n])
		}
		te.Args = append(te.Args, arg.Type)
	}
	return c.interfaceType(base, te), params, false
}

func (c *checker) interfaceType(base *ir.Interface, te *syntax.TypeExpr) ir.Type {
	base.ExternOnly = false
	if len(base.TypeParams) == 0 {
		if len(te.Args) != 0 {
			c.errf(te.Pos, "%s no recibe argumentos de tipo", te.Name)
		}
		return base
	}
	if len(te.Args) == 0 {
		c.errf(te.Pos, "%s necesita argumentos de tipo; usa %s<T>", te.Name, te.Name)
		return ir.Invalid
	}
	if len(te.Args) != len(base.TypeParams) {
		c.errf(te.Pos, "%s pide %d tipos, recibió %d", te.Name, len(base.TypeParams), len(te.Args))
		return ir.Invalid
	}
	var args []ir.Type
	for _, arg := range te.Args {
		t := c.valueTypeArg(arg)
		if t == ir.Invalid {
			return t
		}
		args = append(args, t)
	}
	c.checkConstraints(base.TypeParams, args, te.Pos)
	return base.Instantiate(args)
}

// Los límites y los campos de otro módulo pueden mencionar la instancia
// antes de que se hayan leído los métodos de la declaración.
func (c *checker) interfaceMethods(i *ir.Interface) []*ir.Func {
	if i.Base != nil && c.methods[i] == nil {
		sub := map[*ir.TypeParam]ir.Type{}
		for n, p := range i.Base.TypeParams {
			sub[p] = i.Args[n]
		}
		c.methods[i] = map[string]*ir.Func{}
		for _, method := range i.Base.Methods {
			f := c.specialize(method, sub)
			f.Owner, f.Receiver.Type = i, i
			i.Methods = append(i.Methods, f)
			c.methods[i][f.Name] = f
		}
	}
	return i.Methods
}

// Para Caja<i32>: Fuente<i32>, buscamos primero el impl de Caja<T>:
// Fuente<T>. Así tampoco se emite otro impl solapado al usar Caja<text>.
func (c *checker) genericConformance(st *ir.Struct, i *ir.Interface, pos syntax.Pos) bool {
	if i.Base == nil || i.LockArg != nil {
		return c.conforms(st.Base, i, pos, false)
	}
	for n, declared := range st.Interfaces {
		if declared == i && n < len(st.Base.Interfaces) {
			return c.conforms(st.Base, st.Base.Interfaces[n], pos, false)
		}
	}
	inferred := c.inferInterface(i.Base, st.Base)
	sub := map[*ir.TypeParam]ir.Type{}
	for n, p := range st.Base.TypeParams {
		sub[p] = st.Args[n]
	}
	var args []ir.Type
	for n, p := range i.Base.TypeParams {
		arg := inferred[p]
		if arg == nil {
			arg = i.Args[n]
		}
		if ir.Substitute(arg, sub) != i.Args[n] {
			return false
		}
		args = append(args, arg)
	}
	return c.conforms(st.Base, i.Base.Instantiate(args), pos, false)
}

// Con un argumento concreto se infiere T de la firma del método, igual
// para una entrada Fuente<T> y para un límite F: Fuente<T>. Luego conforms
// comprueba el contrato completo, incluidas las marcas y la visibilidad.
func (c *checker) inferInterface(base *ir.Interface, actual ir.Type) map[*ir.TypeParam]ir.Type {
	inferred := map[*ir.TypeParam]ir.Type{}
	if st, ok := actual.(*ir.Struct); ok {
		for _, i := range st.Interfaces {
			if i.Base == base {
				for n, p := range base.TypeParams {
					inferred[p] = i.Args[n]
				}
				return inferred
			}
		}
	}
	for _, want := range base.Methods {
		got := c.methods[actual][want.Name]
		if st, ok := actual.(*ir.Struct); ok && st.Base != nil {
			if method := c.methods[st.Base][want.Name]; method != nil {
				got = c.specializeOwner(method, actual)
			}
		}
		if got == nil || len(got.Params) != len(want.Params) {
			continue
		}
		inferType(want.Ret, got.Ret, inferred)
		for n, p := range want.Params {
			inferType(p.Type, got.Params[n].Type, inferred)
		}
	}
	return inferred
}

func (c *checker) inferInterfaceArgs(i *ir.Interface, actual ir.Type, sub map[*ir.TypeParam]ir.Type) {
	if i.Base == nil {
		return
	}
	if _, ok := actual.(*ir.Interface); ok {
		inferType(i, actual, sub)
		return
	}
	if tp, ok := actual.(*ir.TypeParam); ok {
		for _, b := range tp.Constraints {
			if b.Interface != nil {
				inferType(i, b.Interface, sub)
			}
		}
		return
	}
	inferred := c.inferInterface(i.Base, actual)
	for n, p := range i.Base.TypeParams {
		if t := inferred[p]; t != nil {
			inferType(i.Args[n], t, sub)
		}
	}
}
