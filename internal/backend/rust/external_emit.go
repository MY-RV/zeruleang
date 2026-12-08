package rust

import (
	"encoding/json"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

func (e *emitter) externalCall(x *ir.Call, m *ExternalCall, c ctx) string {
	if m.Operator != "" {
		if m.Operator == "[string]" {
			return adapt("("+e.expr(x.Receiver, natural)+").to_string()", c, true)
		}
		op := "=="
		if m.Operator == "[<]" {
			op = "<"
		}
		return "(" + e.expr(x.Receiver, natural) + " " + op + " " + e.expr(x.Args[0], natural) + ")"
	}
	args := make([]string, len(x.Args))
	for i, a := range x.Args {
		args[i] = e.externalArg(a, x.Func.Params[i], m.Params[i])
	}
	callee := m.Path
	if x.Receiver != nil {
		callee = e.postfixBase(x.Receiver) + "." + ident(x.Func.Name)
		if x.Func.Receiver.Mode == "&" {
			callee = e.place(x.Receiver) + "." + ident(x.Func.Name)
		}
		if x.Func.Receiver.Mode == "*" {
			callee = "(" + e.expr(x.Receiver, owned) + ")." + ident(x.Func.Name)
		}
	}
	if m.TraitPath != "" && x.Receiver != nil {
		callee = "<" + m.TraitSelf + " as " + m.TraitPath + ">::" + ident(x.Func.Name)
		recv := e.argument(x.Receiver, &ir.Var{Type: x.Receiver.Type(), Mode: x.Func.Receiver.Mode})
		args = append([]string{recv}, args...)
	}
	code := callee + "(" + strings.Join(args, ", ") + ")"
	if x.Func.Waits {
		code = e.awaitPoint(code)
	}
	code = e.externalResult(code, m.Shape)
	if m.Borrowed {
		if c == owned {
			return "(" + code + ").to_owned()"
		}
		if c == natural && ir.IsCopy(x.Type()) {
			return "(*(" + code + "))"
		}
		return code
	}
	if x.Func.Ret == ir.String {
		return adapt(code, c, true)
	}
	if x.Func.Ret.Kind() == ir.KArray {
		return arrayAdapt(code, c)
	}
	return code
}
func (e *emitter) externalArg(x ir.Expr, p *ir.Var, raw json.RawMessage) string {
	t := object(raw)
	if ref := object(t["borrowed_ref"]); ref != nil {
		inner := object(ref["type"])
		mutable := string(ref["is_mutable"]) == "true"
		if str(inner["primitive"]) == "str" && !mutable {
			return e.expr(x, view)
		}
		prefix := "&"
		if mutable {
			prefix = "&mut "
		}
		if str(inner["primitive"]) != "str" && p.Type == ir.String && !mutable {
			if v, ok := x.(*ir.VarRef); !ok || v.Var.ExternalView || v.Var.Param && v.Var.Mode != "*" {
				return "&(" + e.expr(x, owned) + ")"
			}
		}
		if v, ok := x.(*ir.VarRef); ok && v.Var.ExternalView {
			return e.varName(v.Var)
		}
		if v, ok := x.(*ir.VarRef); ok && v.Var.Param && v.Var.Mode != "*" && (ir.IsOwned(v.Type()) || v.Type().Kind() == ir.KStruct) {
			return e.varName(v.Var)
		}
		return prefix + "(" + e.placeMode(x, mutable) + ")"
	}
	if t["impl_trait"] != nil || t["generic"] != nil {
		return e.expr(x, natural)
	}
	return e.expr(x, owned)
}
func stripSourceMarkers(code string) (string, map[int]ir.SourcePos) {
	out := []string{}
	positions := map[int]ir.SourcePos{}
	var current ir.SourcePos
	for _, line := range strings.Split(code, "\n") {
		if raw, ok := strings.CutPrefix(strings.TrimSpace(line), "// __zr_source "); ok {
			_ = json.Unmarshal([]byte(raw), &current)
			continue
		}
		out = append(out, line)
		if current.Line > 0 {
			positions[len(out)] = current
		}
	}
	return strings.Join(out, "\n"), positions
}

func (e *emitter) externalResult(code string, s *boundaryShape) string {
	if s == nil {
		return code
	}
	switch s.Kind {
	case "Owned":
		return "(" + code + ").to_owned()"
	case "Result":
		value := e.externalResult("value", s.Elem)
		if !s.Optional {
			value = "Some(" + value + ")"
		}
		return "match " + code + " { Ok(value) => (" + value + ", None), Err(error) => (None, Some(" + e.errorName() + " { msg: error.to_string() })) }"
	case "Option":
		if s.Elem == nil {
			return code
		}
		method := "map"
		if s.Optional {
			method = "and_then"
		}
		return "(" + code + ")." + method + "(|value| " + e.externalResult("value", s.Elem) + ")"
	case "Vec":
		if s.Elem == nil {
			return code
		}
		return "(" + code + ").into_iter().map(|value| " + e.externalResult("value", s.Elem) + ").collect::<Vec<_>>()"
	}
	return code
}
