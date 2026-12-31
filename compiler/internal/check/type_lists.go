package check

import "github.com/my-rv/zeruleang/compiler/internal/ir"

func (c *checker) typeListMethod(tp *ir.TypeParam, name string) *ir.Func {
	// Protocols are checked through their own contracts (such as Ordered).
	if c.headers || name == "" || name[0] == '[' {
		return nil
	}
	for _, constraint := range tp.Constraints {
		list := constraint.List
		if list == nil {
			continue
		}
		if signature := c.commonListSignature(list, name, false); signature != nil {
			return c.specialize(signature, map[*ir.TypeParam]ir.Type{signature.Owner.(*ir.TypeParam): tp})
		}
	}
	return nil
}

func (c *checker) commonListSignature(list *ir.TypeList, name string, math bool) *ir.Func {
	self := &ir.TypeParam{Name: "Self"}
	method := &ir.TypeListMethod{Numeric: math}
	for _, member := range list.Members {
		base := member
		if st, ok := member.(*ir.Struct); ok && st.Base != nil {
			base = st.Base
		}
		fn := c.methods[base][name]
		family, builtin := lookupBuiltinMethod(member, name)
		bits := !math && family == builtinNumber
		if math {
			fn = mathImplementation(member, name)
		} else if bits {
			fn = builtin.numberSignature(member, name)
		} else if fn != nil && member != base {
			if fn.ConditionalReceiver {
				fn = c.conditionalMethod(fn, member)
			} else {
				fn = c.specializeOwner(fn, member)
			}
		}
		if fn == nil || fn.Receiver == nil || fn.Bridge != nil ||
			fn.Vis == "prv" || fn.Vis == "loc" && (fn.Module != list.Module || fn.Module != c.module) ||
			fn.Vis == "itn" && fn.Module.Package != c.module.Package ||
			len(fn.TypeParams) != 0 {
			return nil
		}
		// El u32 de countOnes, de las rotaciones y del exponente de pow sigue
		// siendo u32, aunque coincida con el receptor de esta implementación.
		signature, receiver := fn, member
		if bits {
			signature, receiver = builtin.numberSignature(self, name), self
		}
		ret := listMethodType(signature.Ret, receiver, self)
		paramType := func(t ir.Type) ir.Type {
			if math && name == "pow" && ir.IsInt(member) {
				return t
			}
			return listMethodType(t, receiver, self)
		}
		if method.Signature == nil {
			method.Signature = &ir.Func{ListMethod: true, Name: name, Owner: self, Ret: ret, Vis: "pub",
				Receiver: &ir.Var{Name: "this", Type: self, Mode: fn.Receiver.Mode, Param: true, Generic: true}}
			for _, p := range signature.Params {
				t := paramType(p.Type)
				method.Signature.Params = append(method.Signature.Params, &ir.Var{Name: p.Name, Type: t, Mode: p.Mode, Param: true, Generic: t == self})
			}
		}
		sig := method.Signature
		if sig.Ret != ret || sig.Receiver.Mode != fn.Receiver.Mode || len(sig.Params) != len(fn.Params) {
			return nil
		}
		for i, p := range signature.Params {
			if p.Variadic || !listMethodParameter(p.Type) || sig.Params[i].Mode != p.Mode || sig.Params[i].Type != paramType(p.Type) {
				return nil
			}
		}
		if b := methodOrigin(fn).CursorBorrow; b != nil && len(b.Sources) == 1 && b.Sources[0] == -1 {
			sig.CursorBorrow = &ir.BorrowResult{Sources: []int{-1}, Mutable: sig.Receiver.Mode == "&"}
		}
		sig.UnsafeLevel = max(sig.UnsafeLevel, fn.UnsafeLevel)
		method.Implementations = append(method.Implementations, fn)
	}
	for _, previous := range list.Methods {
		if previous.Signature.Name == name && previous.Numeric == math {
			previous.Signature.CursorBorrow = method.Signature.CursorBorrow
			return previous.Signature
		}
	}
	for _, p := range method.Signature.Params {
		c.slots[method.Signature] = append(c.slots[method.Signature], paramSlot{name: p.Name, vars: []*ir.Var{p}})
	}
	list.Methods = append(list.Methods, method)
	return method.Signature
}

func listMethodType(t, member ir.Type, self *ir.TypeParam) ir.Type {
	if t == member {
		return self
	}
	return t
}

func listMethodParameter(t ir.Type) bool {
	switch t.Kind() {
	case ir.KGroup, ir.KFunction, ir.KInterface, ir.KIterator:
		return false
	}
	return true
}

func finishTypeListMethods(lists []*ir.TypeList, refs *variadicReferences) {
	reported := map[*ir.Func]bool{}
	for _, list := range lists {
		for _, method := range list.Methods {
			for _, impl := range method.Implementations {
				origin := methodOrigin(impl)
				impl.ReturnBorrow = origin.ReturnBorrow
				if reported[origin] {
					continue
				}
				var message string
				switch {
				case origin.CursorBorrow != nil && origin.CursorBorrow.ForSignature(method.Signature.CursorBorrow) == nil:
					message = "iterator in the type list can only borrow this; call the method on the concrete type to borrow an argument"
				case impl.ReturnBorrow != nil && !ir.IsCloneable(impl.Ret):
					message = "common signature needs to copy the borrowed result but its type cannot be copied; call the method on the concrete type"
				}
				if decl := refs.decls[origin]; message != "" && decl != nil {
					reported[origin] = true
					refs.owners[origin.Module].errf(decl.Pos, "%s", message)
				}
			}
		}
	}
}
