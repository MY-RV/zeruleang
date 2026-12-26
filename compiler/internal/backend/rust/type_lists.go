package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

func (e *plan) nameTypeLists() {
	e.typeListNames = map[*ir.TypeList]string{}
	for _, list := range e.typeLists {
		e.typeListNames[list] = e.reserved.generatedName("ZrTypeList" + strings.ReplaceAll(list.Name, "_", ""))
		for _, method := range list.Methods {
			e.protocolNames[method.Signature] = e.reserved.generatedName("__zr_list_" + method.Signature.Name)
			if e.usesChecked && method.HasCheckedAbs() {
				if e.checkedListAbs == nil {
					e.checkedListAbs = map[*ir.Func]string{}
				}
				e.checkedListAbs[method.Signature] = e.reserved.generatedName("__zr_list_checked_abs")
			}
		}
	}
}

func (e *emitter) typeListBounds(p *ir.TypeParam) []string {
	members := p.ListMembers()
	if members == nil {
		return nil
	}
	var bounds []string
	if e.usesAtomic && ir.IntegerList().Admits(p) {
		bounds = append(bounds, "::zrrt::atomic::Integer")
	}
	for _, list := range e.typeLists {
		if list.Admits(p) {
			path := "crate::"
			if module := e.modules[list.Module]; module != "" {
				path += module + "::"
			}
			bounds = append(bounds, path+e.typeListNames[list])
		}
	}
	// Keep the ABI of a type parameter and add only the concrete capabilities
	// guaranteed by every member.
	for _, capability := range []struct{ name, trait string }{
		{"Ordered", "::std::cmp::Ord"},
		{"Equatable", "::std::cmp::PartialEq"},
		{"Stringable", "::std::fmt::Display"},
	} {
		if ir.TypeListSupports(members, capability.name) {
			bounds = append(bounds, capability.trait)
		}
	}
	return bounds
}

func (e *emitter) emitTypeLists(module *ir.Module) {
	prior := e.inTraitImpl
	e.inTraitImpl = true
	defer func() { e.inTraitImpl = prior }()
	for _, list := range e.typeLists {
		home := list.Module
		if home == nil {
			home = e.root
		}
		if home != module {
			continue
		}
		name := e.typeListNames[list]
		e.line("")
		if len(list.Methods) == 0 {
			e.line("pub(crate) trait %s {}", name)
		} else {
			e.line("pub(crate) trait %s: Sized {", name)
			e.ind++
			for _, method := range list.Methods {
				e.line("%s;", e.fnSignature(method.Signature))
				if checked := e.checkedListAbs[method.Signature]; checked != "" {
					e.line("fn %s(&self) -> Self { self.%s() }", checked, e.funcName(method.Signature))
				}
			}
			e.ind--
			e.line("}")
		}
		for i, member := range list.Members {
			typ := e.rustType(member, false)
			if len(list.Methods) == 0 {
				e.line("impl %s for %s {}", name, typ)
				continue
			}
			e.line("impl %s for %s {", name, typ)
			e.ind++
			for _, method := range list.Methods {
				e.typeListMethod(method.Signature, method.Implementations[i], member)
				if checked := e.checkedListAbs[method.Signature]; checked != "" && ir.IsSigned(member) {
					e.line("fn %s(&self) -> Self { %s }", checked, e.checkedInt(member, "abs", "*self"))
				}
			}
			e.ind--
			e.line("}")
		}
	}
}

func (e *emitter) typeListMethod(signature, implementation *ir.Func, member ir.Type) {
	receiver := "self"
	if implementation.IsNumberMethod() || member.Kind() == ir.KEnum && ir.IsCopy(member) && implementation.Receiver.Mode != "&" {
		receiver = "*self"
	}
	args := []string{receiver}
	for i, p := range signature.Params {
		value := ident(p.Name)
		actual := implementation.Params[i]
		if p.Type == signature.Owner && ir.IsCopy(actual.Type) && actual.Type.Kind() != ir.KStruct && !actual.Generic && p.Mode == "" {
			value = "*" + value
		}
		args = append(args, value)
	}
	call := ""
	if implementation.IsNumberMethod() {
		call = e.numberMethod(member, implementation.Name, args)
		if ir.FuncWaits(signature) {
			call = "::std::boxed::Box::pin(async move { " + call + " })"
		}
	} else if ir.FuncWaits(signature) {
		call = e.interfaceCall(signature, implementation, "<"+e.rustType(member, false)+">", args)
	} else {
		call = "<" + e.rustType(member, false) + ">::" + e.funcName(implementation) + "(" + strings.Join(args, ", ") + ")"
		if implementation.ReturnBorrow != nil {
			call = e.concreteReturnView(call, implementation)
			call = e.adaptBorrowedResult(call, implementation.Ret, implementation.ReturnBorrow, nil)
		}
	}
	e.line("%s { %s }", e.fnSignature(signature), call)
}

func (e *scanState) scanTypeParam(t *ir.TypeParam) {
	e.reserved.names[t.Name] = true
	for _, b := range t.Constraints {
		if list := b.List; list != nil && !e.seenLists[list] {
			e.seenLists[list] = true
			e.typeLists = append(e.typeLists, list)
			for _, member := range list.Members {
				e.scanType(member)
			}
		}
		if ir.IsError(b.Interface) {
			e.scanType(b.Interface)
		}
		if b.Name == "Iterator" || b.Name == "Iterable" {
			e.usesIterator = true
			e.scanType(b.Elem)
		}
	}
}
