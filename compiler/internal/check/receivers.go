package check

import (
	"sort"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func receiverParamName(t *syntax.TypeExpr) string {
	if t.Mark != "" || t.Optional || len(t.Args) > 0 || strings.Contains(t.Name, ".") {
		return ""
	}
	return t.Name
}

func (c *checker) receiverTarget(d *syntax.FuncDecl, owner ir.Type, params []*ir.TypeParam) (ir.Type, []*ir.TypeParam, bool) {
	if i, ok := owner.(*ir.Interface); ok && len(i.TypeParams) != 0 {
		return c.interfaceReceiver(d, i, params)
	}
	if len(d.ReceiverArgs) == 0 {
		return owner, params, false
	}
	st, ok := owner.(*ir.Struct)
	if !ok {
		c.errf(d.Pos, "%s no recibe argumentos de tipo", owner)
		return ir.Invalid, nil, false
	}
	if len(d.ReceiverArgs) != len(st.TypeParams) {
		c.errf(d.Pos, "%s pide %d tipos, recibió %d", st.Name, len(st.TypeParams), len(d.ReceiverArgs))
		return ir.Invalid, nil, false
	}
	plain := len(params) == 0
	for i, arg := range d.ReceiverArgs {
		plain = plain && len(arg.Constraints) == 0 && receiverParamName(arg.Type) == st.TypeParams[i].Name
	}
	if plain {
		return owner, params, false
	}
	var declarations []*syntax.TypeParam
	seen := map[string]bool{}
	for _, arg := range d.ReceiverArgs {
		if len(arg.Constraints) == 0 {
			continue
		}
		name := receiverParamName(arg.Type)
		if name == "" {
			c.errf(arg.Type.Pos, "una constraint del receptor necesita un parámetro de tipo; usa T: Constraint")
			return ir.Invalid, nil, false
		}
		declarations = append(declarations, &syntax.TypeParam{Pos: arg.Type.Pos, Name: name, Constraints: arg.Constraints})
		seen[name] = true
	}
	for i, arg := range d.ReceiverArgs {
		typ := *arg.Type
		if typ.Mark == "&" {
			typ.Mark = ""
		}
		name := receiverParamName(&typ)
		if name == st.TypeParams[i].Name && !seen[name] && c.typeParams[name] == nil {
			declarations = append(declarations, &syntax.TypeParam{Pos: arg.Type.Pos, Name: name})
		}
	}
	params = append(params, c.makeTypeParams(declarations)...)
	var args []ir.Type
	for _, arg := range d.ReceiverArgs {
		t := c.valueTypeArg(arg.Type)
		if t == ir.Invalid {
			return ir.Invalid, nil, false
		}
		args = append(args, t)
	}
	target := ir.Instantiate(st, args)
	for _, p := range params {
		if !usesParam(target, p) {
			c.errf(d.Pos, "%s no se usa en el receptor; úsalo o quita el parámetro", p.Name)
			return ir.Invalid, nil, false
		}
	}
	c.checkConstraints(st.TypeParams, args, d.Pos)
	return target, params, true
}

func inheritReceiverBounds(fn *ir.Func) {
	st := fn.Owner.(*ir.Struct)
	sub := map[*ir.TypeParam]ir.Type{}
	for i, p := range st.Base.TypeParams {
		sub[p] = st.Args[i]
	}
	for i, p := range st.Base.TypeParams {
		if rp, ok := st.Args[i].(*ir.TypeParam); ok {
			for _, bound := range p.Constraints {
				bound.Elem = ir.SubstituteMaybe(bound.Elem, sub)
				found := false
				for _, existing := range rp.Constraints {
					found = found || existing == bound
				}
				if !found {
					rp.Constraints = append(rp.Constraints, bound)
				}
			}
		}
	}
}

func (c *checker) conditionalMethod(fn *ir.Func, owner ir.Type) *ir.Func {
	owner = selfType(owner)
	if fn.Owner == owner {
		return fn
	}
	sub := receiverSubstitution(fn.Owner, owner, fn.ReceiverParams)
	if sub == nil {
		return nil
	}
	var args []ir.Type
	for _, p := range fn.ReceiverParams {
		args = append(args, sub[p])
	}
	probe := *c
	probe.headers, probe.errs = false, nil
	probe.stringableUses = ir.StringableUses{}
	probe.protocolUses = nil
	probe.checkConstraints(fn.ReceiverParams, args, syntax.Pos{})
	if len(probe.errs) != 0 {
		return nil
	}
	return c.specialize(fn, sub)
}

func receiverSubstitution(target, owner ir.Type, params []*ir.TypeParam) map[*ir.TypeParam]ir.Type {
	sub := map[*ir.TypeParam]ir.Type{}
	inferType(target, owner, sub)
	if ir.Substitute(target, sub) != owner {
		return nil
	}
	for _, p := range params {
		if sub[p] == nil {
			return nil
		}
	}
	return sub
}

func (c *checker) conditionalMethodError(owner ir.Type, name string, pos syntax.Pos) bool {
	st, ok := owner.(*ir.Struct)
	if !ok {
		return false
	}
	base := st
	if st.Base != nil {
		base = st.Base
	}
	var conditions []string
	if fn := c.methods[base][name]; fn != nil && fn.ConditionalReceiver {
		conditions = append(conditions, receiverCondition(fn))
	}
	for target, methods := range c.extensions {
		if s, ok := target.(*ir.Struct); ok && s.Base == base {
			if fn := methods[name]; fn != nil && fn.ConditionalReceiver {
				conditions = append(conditions, receiverCondition(fn))
			}
		}
	}
	if len(conditions) == 0 {
		return false
	}
	sort.Strings(conditions)
	c.errf(pos, "el método %s solo existe cuando %s", name, strings.Join(conditions, " o "))
	return true
}

func receiverCondition(fn *ir.Func) string {
	st := fn.Owner.(*ir.Struct)
	var conditions []string
	for i, arg := range st.Args {
		if tp, ok := arg.(*ir.TypeParam); ok {
			var bounds []string
			for _, b := range tp.Constraints {
				name := b.Name
				if b.Elem != nil {
					name += "<" + b.Elem.String() + ">"
				}
				bounds = append(bounds, name)
			}
			if len(bounds) > 0 {
				conditions = append(conditions, tp.Name+" cumple "+strings.Join(bounds, " + "))
			}
		} else {
			conditions = append(conditions, st.Base.TypeParams[i].Name+" es "+arg.String())
		}
	}
	if len(conditions) == 0 {
		return "el receptor es " + st.String()
	}
	return strings.Join(conditions, " y ")
}
