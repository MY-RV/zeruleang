package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func (c *checker) enumHeaders(f *syntax.File, p *ir.Program) {
	for _, d := range f.Enums {
		_, primitive := ir.Lookup(d.Name)
		if primitive || prelude[d.Name] || d.Name == "this" || c.interfaces[d.Name] != nil || c.enums[d.Name] != nil || c.structs[d.Name] != nil || c.funcs[d.Name] != nil || c.aliases[d.Name] != nil {
			c.errf(d.Pos, "%s already exists or is reserved; use another name", d.Name)
			continue
		}
		vis := visibility(d.Vis, "loc")
		if vis == "prv" {
			c.errf(d.Pos, "prv is only for fields or methods; use loc")
		}
		en := &ir.Enum{Name: d.Name, ValueType: ir.Void, Module: c.module, Vis: vis}
		for _, ec := range d.Cases {
			if en.Case(ec.Name) != nil {
				c.errf(ec.Pos, "duplicate case %s in %s", ec.Name, en.Name)
				continue
			}
			en.Cases = append(en.Cases, &ir.EnumCase{Enum: en, Name: ec.Name})
		}
		c.enums[d.Name] = en
		p.Enums = append(p.Enums, en)
		c.module.Enums = append(c.module.Enums, en)
	}
}

func (c *checker) enumDecls(f *syntax.File, p *ir.Program) {
	seen := map[*ir.Enum]bool{}
	reserved := map[string]bool{}
	for name := range c.imports {
		reserved[name] = true
	}
	for _, d := range f.Structs {
		reserved[d.Name] = true
	}
	for _, d := range f.Enums {
		reserved[d.Name] = true
	}
	for _, d := range f.Funcs {
		reserved[d.Name] = true
	}
	for _, d := range f.Enums {
		en := c.enums[d.Name]
		if en == nil || en.Module != c.module || seen[en] {
			continue
		}
		seen[en] = true
		if len(d.Cases) == 0 {
			c.errf(d.Pos, "enum needs at least one case")
		}
		var data *ir.Struct
		if len(d.Fields) > 0 {
			name := "__zr_" + d.Name + "_data"
			for reserved[name] {
				name = "_" + name
			}
			reserved[name] = true
			data = &ir.Struct{Name: name, Small: true, EnumData: true, Module: c.module, Vis: en.Vis}
			for _, f := range d.Fields {
				if data.FieldByName(f.Name) != nil {
					c.errf(f.Pos, "duplicate field %s in %s", f.Name, en.Name)
					continue
				}
				t := c.resolveType(f.Type)
				if containsStoredGroup(t) {
					c.errf(f.Pos, "an argument group cannot be stored in a field; use a struct")
					t = ir.Invalid
				}
				data.Fields = append(data.Fields, &ir.Field{Name: f.Name, Type: t, Vis: en.Vis})
				if !smallField(t) {
					data.Small = false
				}
			}
			en.ValueType = data
			p.Structs = append(p.Structs, data)
			c.module.Structs = append(c.module.Structs, data)
		}
		hasValue := len(d.Cases) > 0 && d.Cases[0].Value != nil
		if data == nil {
			en.ValueType = c.enumNumericContext(d.Cases)
		}
		usedCases := map[string]bool{}
		usedValues := map[string]string{}
		for _, dcase := range d.Cases {
			if usedCases[dcase.Name] {
				continue
			}
			usedCases[dcase.Name] = true
			ec := en.Case(dcase.Name)
			if data != nil {
				group, ok := dcase.Value.(*syntax.StructLit)
				if !ok {
					c.errf(dcase.Pos, "%s.%s needs an argument group with all fields: { field: value }", en.Name, ec.Name)
					continue
				}
				lit := &ir.StructLit{Struct: data}
				used := map[string]bool{}
				for _, f := range group.Fields {
					field := data.FieldByName(f.Name)
					if field == nil {
						c.errf(f.Pos, "%s has no field %s", en.Name, f.Name)
						continue
					}
					if used[f.Name] {
						c.errf(f.Pos, "duplicate field %s; write it once", f.Name)
						continue
					}
					used[f.Name] = true
					x := c.enumConstant(f.Value, field.Type)
					c.assignEnumConstant(x, field.Type, f.Pos)
					lit.Fields = append(lit.Fields, ir.FieldValue{Field: field, Value: x})
				}
				for _, field := range data.Fields {
					if !used[field.Name] {
						c.errf(dcase.Pos, "missing field %s in %s.%s", field.Name, en.Name, ec.Name)
					}
				}
				ec.Value = lit
			} else if (dcase.Value != nil) != hasValue {
				c.errf(dcase.Pos, "either all cases of %s must have values or none may", en.Name)
			} else if dcase.Value != nil {
				want := en.ValueType
				if want == ir.Void {
					want = ir.Invalid
				}
				x := c.enumConstant(dcase.Value, want)
				if en.ValueType == ir.Void {
					en.ValueType = x.Type()
				} else {
					c.assignEnumConstant(x, en.ValueType, dcase.Pos)
				}
				ec.Value = x
			}
			if ec.Value != nil && ec.Value.Type() == en.ValueType {
				if key, ok := enumValueKey(ec.Value); ok {
					if previous, repeated := usedValues[key]; repeated {
						c.errf(dcase.Pos, "%s.%s repeats the value of %s.%s; use a distinct value", en.Name, ec.Name, en.Name, previous)
					} else {
						usedValues[key] = ec.Name
					}
				}
			}
		}
	}
}

// Inspect all scalar numeric literals before checking any one against its context.
func (c *checker) enumNumericContext(cases []*syntax.EnumCaseDecl) ir.Type {
	context := ir.Void
	decimal, fitsF32 := false, true
	for _, ec := range cases {
		v := unparen(ec.Value)
		if neg, ok := v.(*syntax.Unary); ok && neg.Op == syntax.SUB {
			v = unparen(neg.X)
		}
		var t ir.Type
		switch lit := v.(type) {
		case *syntax.IntLit:
			if lit.Suffix != "" {
				t = c.typeHint(lit)
			}
		case *syntax.FloatLit:
			if lit.Suffix != "" {
				t = c.typeHint(lit)
			} else {
				decimal = true
			}
		case *syntax.Selector:
			t = limitType(lit)
		}
		if t == nil {
			continue
		}
		fitsF32 = fitsF32 && ir.CanWiden(t, ir.F32)
		if context == ir.Void || ir.CanWiden(context, t) {
			context = t
		}
	}
	if decimal && (context != ir.F32 || !fitsF32) {
		return ir.F64
	}
	return context
}

func (c *checker) assignEnumConstant(x ir.Expr, want ir.Type, pos syntax.Pos) {
	if n, ok := x.(*ir.Const); ok && n.T != want && ir.IsNumeric(n.T) && ir.IsNumeric(want) {
		probe := checker{module: c.module}
		if ir.IsInt(n.T) {
			probe.intLit(pos, n.Text, want.String(), false, want)
		} else {
			probe.floatLit(pos, n.Text, want.String(), false, want)
		}
		if len(probe.errs) == 0 {
			c.errf(pos, "expected %s, got %s; write %s%s", want, n.T, n.Text, want)
		} else {
			c.errf(pos, "expected %s, got %s; use a literal that fits in %s", want, n.T, want)
		}
		return
	}
	c.assignable(x, want, pos)
}

func (c *checker) enumConstant(e syntax.Expr, want ir.Type) ir.Expr {
	if !c.constantSyntax(e) {
		return bad
	}
	return c.expr(e, want)
}

func (c *checker) constantSyntax(e syntax.Expr) bool {
	switch e := unparen(e).(type) {
	case *syntax.IntLit, *syntax.FloatLit, *syntax.BoolLit, *syntax.RuneLit, *syntax.NilLit:
		return true
	case *syntax.StringLit:
		for _, p := range e.Parts {
			if p.Expr != nil {
				c.errf(e.Pos, "enum case needs a constant value without interpolation")
				return false
			}
		}
		return true
	case *syntax.Unary:
		if e.Op == syntax.SUB {
			switch unparen(e.X).(type) {
			case *syntax.IntLit, *syntax.FloatLit:
				return true
			}
		}
	case *syntax.Selector:
		if limitType(e) != nil {
			return true
		}
		if id, ok := unparen(e.X).(*syntax.Ident); ok && c.enums[id.Name] != nil {
			return true
		}
	case *syntax.ArrayLit:
		valid := true
		for _, x := range e.Elems {
			if !c.constantSyntax(x) {
				valid = false
			}
		}
		return valid
	case *syntax.StructLit:
		valid := true
		for _, f := range e.Fields {
			if !c.constantSyntax(f.Value) {
				valid = false
			}
		}
		return valid
	}
	c.errf(e.ExprPos(), "enum case needs a constant value; use a literal")
	return false
}

func (c *checker) enumSelector(e *syntax.Selector) (ir.Expr, bool) {
	id, ok := unparen(e.X).(*syntax.Ident)
	if !ok || e.Associated {
		return nil, false
	}
	en := c.enums[id.Name]
	if en == nil {
		return nil, false
	}
	if ec := en.Case(e.Name); ec != nil {
		c.useAsmEnum(en)
		return ec, true
	}
	c.errf(e.Pos, "%s has no case %s; only cases can be accessed with . on the type", en.Name, e.Name)
	return bad, true
}

func (c *checker) enumCall(e *syntax.Call) (ir.Expr, bool) {
	if f, ok := e.Fun.(*syntax.Selector); ok && f.Associated {
		if id, ok := unparen(f.X).(*syntax.Ident); ok && c.enums[id.Name] != nil {
			en := c.enums[id.Name]
			switch f.Name {
			case "values":
				if len(e.Args) != 0 {
					c.errf(e.Pos, "%s:values() takes no arguments", en.Name)
				}
				c.useAsmEnum(en)
				return &ir.EnumValues{Enum: en}, true
			case "fromKey", "fromValue":
				want := en.ValueType
				if f.Name == "fromKey" {
					want = ir.String
				}
				if want == ir.Void {
					c.errf(e.Pos, "%s has no values; use %s:fromKey(…)", en.Name, en.Name)
					return bad, true
				}
				if len(e.Args) != 1 {
					c.errf(e.Pos, "%s:%s() takes one argument", en.Name, f.Name)
					return bad, true
				}
				x := c.expr(e.Args[0], want)
				c.assignable(x, want, e.Args[0].ExprPos())
				if en.Module != c.module && want != ir.String {
					c.typeVisible(want, e.Pos)
				}
				c.useAsmEnum(en)
				return &ir.EnumLookup{Enum: en, Key: f.Name == "fromKey", X: x}, true
			}
		}
	}
	if t, ok := c.typeHint(e.Fun).(*ir.Optional); ok && t.Elem.Kind() == ir.KEnum {
		x := c.expr(e.Fun, ir.Invalid)
		c.emptyError(x, e.Pos)
		return bad, true
	}
	if t := c.typeHint(e.Fun); t.Kind() == ir.KEnum {
		x := c.expr(e.Fun, ir.Invalid)
		en := t.(*ir.Enum)
		if len(e.Args) != 0 {
			c.errf(e.Pos, "a case is called with no arguments: caseName()")
			return bad, true
		}
		if en.ValueType == ir.Void {
			c.errf(e.Pos, "%s has no data; use the case without ()", en.Name)
			return bad, true
		}
		if en.Module != c.module {
			c.typeVisible(en.ValueType, e.Pos)
		}
		return &ir.EnumData{X: x, T: en.ValueType}, true
	}
	return nil, false
}

func (c *checker) enumHint(e syntax.Expr) ir.Type {
	switch e := unparen(e).(type) {
	case *syntax.Selector:
		if id, ok := unparen(e.X).(*syntax.Ident); ok && !e.Associated {
			if en := c.enums[id.Name]; en != nil {
				if en.Case(e.Name) != nil {
					return en
				}
				return ir.Invalid
			}
		}
	case *syntax.Call:
		if f, ok := e.Fun.(*syntax.Selector); ok && f.Associated {
			if id, ok := f.X.(*syntax.Ident); ok && c.enums[id.Name] != nil {
				en := c.enums[id.Name]
				if f.Name == "values" {
					return ir.ArrayOf(en)
				}
				if f.Name == "fromKey" || f.Name == "fromValue" {
					return ir.ResultOf(en)
				}
			}
		}
		if t := c.typeHint(e.Fun); t.Kind() == ir.KEnum {
			return t.(*ir.Enum).ValueType
		}
	case *syntax.SwitchExpr:
		return c.switchValueHint(e)
	}
	return nil
}
