package rust

import (
	"fmt"
	"strconv"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/adapter"
	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// Adapt a named zerulean function without running it during registration. A Rust
// Future bound also accepts a synchronous zerulean function wrapped in async move.
func (e *emitter) rustCallback(x ir.Expr, future bool) string {
	t := x.Type().(*ir.Function)
	var args []string
	for range t.Params {
		args = append(args, e.fresh("rust_arg"))
	}
	names := strings.Join(args, ", ")
	if ref, ok := x.(*ir.FuncRef); ok {
		call := "(" + e.functionReference(ref) + ")(" + names + ")"
		if ir.FuncWaits(ref.Func) {
			call += ".await"
			future = true
		}
		if future {
			call = "async move { " + call + " }"
		}
		return "move |" + names + "| " + call
	}
	// Rust libraries can clone a handler and keep its returned future after
	// the call. Each future owns a reference to the transferred zerulean closure.
	fn := e.fresh("rust_fn")
	code := "(" + fn + ")(" + names + ")"
	if ir.AwaitableValue(x) {
		code = fn + ".call(" + callbackTuple(args) + ").await"
		future = true
	}
	if future {
		code = "{ let " + fn + " = ::std::sync::Arc::clone(&" + fn + "); async move { " + code + " } }"
	}
	return "{ let " + fn + " = ::std::sync::Arc::new(" + e.expr(x, owned) + "); move |" + names + "| " + code + " }"
}

func (e *emitter) nativeCall(call *ir.Call, spec *adapter.Call, context ctx) string {
	site := CallSite{File: call.File, Line: call.Site.Line, Col: call.Site.Col, Path: spec.Path, Waits: spec.Async}
	id := len(e.rustCalls)
	for _, input := range spec.Inputs {
		site.Callback = site.Callback || input.Callback || input.Future
	}
	e.rustCalls = append(e.rustCalls, site)

	var args []string
	if call.Receiver != nil {
		args = append(args, e.argument(call.Receiver, call.Func.Receiver))
	}
	for i, x := range call.Args {
		var input adapter.Input
		if i < len(spec.Inputs) {
			input = spec.Inputs[i]
		}
		var value string
		if x.Type().Kind() == ir.KFunction {
			value = e.rustCallback(x, input.Future)
		} else {
			param := call.Func.Params[i]
			if input.Generic {
				param = &ir.Var{Type: x.Type(), Mode: param.Mode, Generic: param.Mode != "*"}
			}
			value = e.argument(x, param)
		}
		if input.Convert != nil {
			value = input.Convert(value)
		}
		args = append(args, value)
	}
	path := nativePath(spec.Path)
	code := path + "(" + strings.Join(args, ", ") + ")"
	if st, ok := call.Func.Owner.(*ir.Struct); ok {
		method := ident(call.Func.Name)
		if st.RustPublic != "" {
			code = nativePath(st.RustPublic) + "::" + method + "(" + strings.Join(args, ", ") + ")"
		} else if call.Receiver != nil {
			code = "(" + args[0] + ")." + method + "(" + strings.Join(args[1:], ", ") + ")"
		}
	}
	if spec.Async {
		code += ".await"
	}
	if spec.Convert != nil {
		code = spec.Convert(code, e.errorName())
	} else if spec.Result {
		code += ".map_err(|e| " + e.basicError("e.to_string()") + ")"
	}
	if spec.Async {
		code = "crate::zr_rt::poll_rust(async { " + code + " }).await"
	}
	code = fmt.Sprintf("\x00+%d\x00%s\x00-%d\x00", id, code, id)
	return e.valueAdapt(code, call.Type(), context)
}

// NUL is escaped in emitted Rust literals. Tags can therefore be removed
// after nested code generation, at which point all byte offsets are final.
func extractCallRanges(code string) (string, []CallRange) {
	if !strings.ContainsRune(code, 0) {
		return code, nil
	}
	var out strings.Builder
	var ranges []CallRange
	stack := map[int]int{}
	for {
		start := strings.IndexByte(code, 0)
		if start < 0 {
			out.WriteString(code)
			break
		}
		out.WriteString(code[:start])
		code = code[start+1:]
		end := strings.IndexByte(code, 0)
		id, err := strconv.Atoi(code[1:end])
		if err != nil {
			panic("invalid internal Rust call marker")
		}
		if code[0] == '+' {
			stack[id] = out.Len()
		} else {
			ranges = append(ranges, CallRange{Start: stack[id], End: out.Len(), Call: id})
			delete(stack, id)
		}
		code = code[end+1:]
	}
	return out.String(), ranges
}

// Keep raw identifiers in Rust syntax and their original spelling in diagnostics.
func nativePath(path string) string {
	parts := strings.Split(strings.TrimPrefix(path, "::"), "::")
	for i, part := range parts {
		parts[i] = ident(part)
	}
	return "::" + strings.Join(parts, "::")
}
