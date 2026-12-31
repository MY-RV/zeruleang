package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

func markFieldOwnerMutable(x ir.Expr) {
	switch x := x.(type) {
	case *ir.VarRef:
		x.Var.Reassigned = true
	case *ir.FieldRef:
		markFieldOwnerMutable(x.X)
	case *ir.Index:
		markFieldOwnerMutable(x.X)
	case *ir.Unwrap:
		markFieldOwnerMutable(x.X)
	}
}

// Rust forbids moving fields out of values that implement Drop. Only fields
// involved in such moves need a slot, so ordinary structs keep their layout.
func (e *plan) movableField(owner ir.Type, field *ir.Field) bool {
	st, ok := owner.(*ir.Struct)
	return ok && e.movableFields[structBase(st)][field.Name]
}

func (e *emitter) fieldType(owner ir.Type, field *ir.Field) string {
	typ := e.rustType(field.Type, false)
	if f, ok := field.Type.(*ir.Function); ok && field.Awaitable {
		typ = e.awaitableBox(f, f.Mode, field.AwaitableSend, false)
	}
	if e.movableField(owner, field) {
		return "::std::option::Option<" + typ + ">"
	}
	return typ
}

func (e *emitter) fieldValue(owner ir.Type, field *ir.Field, value string) string {
	if e.movableField(owner, field) {
		return "::std::option::Option::Some(" + value + ")"
	}
	return value
}

func (e *emitter) fieldPlace(base string, owner ir.Type, field *ir.Field, mutable bool) string {
	if ir.IsHandleType(owner) {
		return handleField(base, field.Name)
	}
	place := base + "." + ident(field.Name)
	if e.movableField(owner, field) {
		method := ".as_ref()"
		if mutable {
			method = ".as_mut()"
		}
		place = "(*" + place + method + ".unwrap())"
	}
	return projectedPlace(place, field.Type)
}

func (e *plan) planFieldChecks(structs []*ir.Struct) {
	e.fieldsPresent = map[*ir.Struct]string{}
	memo := map[*ir.Struct]bool{}
	var hasSlot func(*ir.Struct) bool
	hasSlot = func(st *ir.Struct) bool {
		st = structBase(st)
		if result, found := memo[st]; found {
			return result
		}
		result := len(e.movableFields[st]) > 0
		for _, f := range st.Fields {
			if child, nested := f.Type.(*ir.Struct); nested {
				result = result || hasSlot(child)
			}
		}
		memo[st] = result
		return result
	}
	for _, st := range structs {
		for _, f := range st.Fields {
			if child, nested := f.Type.(*ir.Struct); nested && child.Module != st.Module && hasSlot(child) {
				base := structBase(child)
				if e.fieldsPresent[base] == "" {
					e.fieldsPresent[base] = e.reserved.generatedName("__zr_fields_present")
				}
			}
		}
	}
}

// A complete owner can run its cleanup. During unwinding an incomplete owner
// can only drop the fields that are still present.
func (e *emitter) completeFields(st *ir.Struct, base string) string {
	var checks []string
	for _, f := range st.Fields {
		slot := base + "." + ident(f.Name)
		movable := e.movableField(st, f)
		child, nested := f.Type.(*ir.Struct)
		check := ""
		if movable {
			if nested {
				if fields := e.completeChild(child, "field"); fields != "" {
					check = slot + ".as_ref().is_some_and(|field| " + fields + ")"
				}
			}
			if check == "" {
				check = slot + ".is_some()"
			}
		} else if nested {
			check = e.completeChild(child, slot)
		}
		if check != "" {
			checks = append(checks, check)
		}
	}
	return strings.Join(checks, " && ")
}

func (e *emitter) completeChild(st *ir.Struct, base string) string {
	if name := e.fieldsPresent[structBase(st)]; name != "" {
		return base + "." + name + "()"
	}
	return e.completeFields(st, base)
}
