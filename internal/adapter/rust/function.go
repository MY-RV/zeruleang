package rust

import (
	"encoding/json"
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/internal/adapter"
	"github.com/my-rv/zeruleang/internal/syntax"
)

type bridge struct {
	async bool
	body  string
}

func (b bridge) Waits() bool { return b.async }
func (b bridge) RustBody(errorType string) string {
	return strings.ReplaceAll(b.body, "$ERROR", errorType)
}

func simple(name string) *syntax.TypeExpr { return &syntax.TypeExpr{Name: name} }

type signature struct {
	lib        *Library
	path       string
	owner      *owner
	parameters generics
	impl       *generics
}

func (l *Library) bind(name, path string, f *function, o *owner, impl *generics) (*syntax.FuncDecl, error) {
	if f.Header.Unsafe || f.Sig.Variadic {
		return nil, fmt.Errorf("la función debe ser segura y sin argumentos variádicos")
	}
	sig := signature{l, path, o, f.Generics, impl}
	fn := &syntax.FuncDecl{Name: name, Vis: "pub"}
	inputs := f.Sig.Inputs
	if o != nil {
		fn.Receiver = o.name
		fn.Associated = true
		if len(inputs) > 0 && len(inputs[0]) == 2 && string(inputs[0][0]) == `"self"` {
			var t rustType
			if err := json.Unmarshal(inputs[0][1], &t); err != nil {
				return nil, err
			}
			fn.Associated = false
			switch {
			case t.Generic == "Self":
				fn.ReceiverMark = "*"
			case t.Borrow != nil && asType(t.Borrow.Type).Generic == "Self":
				if t.Borrow.Mutable {
					fn.ReceiverMark = "&"
				}
			default:
				return nil, fmt.Errorf("tipo de receptor no soportado")
			}
			inputs = inputs[1:]
		}
	}

	call := &adapter.Call{Path: path, Async: f.Header.Async}
	inline := o != nil || len(f.Generics.Params) != 0 || len(f.Generics.Where) != 0
	var args []string
	generics := map[string]string{}
	for i, input := range inputs {
		if len(input) != 2 {
			return nil, fmt.Errorf("parámetro inválido en rustdoc")
		}
		s, err := sig.shape(input[1], true, 0)
		if err != nil {
			return nil, fmt.Errorf("parámetro %d: %w", i+1, err)
		}
		n := fmt.Sprintf("arg%d", i)
		param := adapter.Input{Generic: s.generic != ""}
		if s.generic != "" {
			inline = true
			generics[s.generic] = n
			param.Callback, param.Future = sig.callback(append(sig.bounds(s.generic), s.bounds...))
		}
		if s.toRust(n) != n {
			param.Convert = s.toRust
			inline = true
		}
		fn.Params = append(fn.Params, &syntax.Param{Name: n, Type: s.typ})
		call.Inputs = append(call.Inputs, param)
		args = append(args, n)
		inline = inline || s.needsInference()
	}

	output := f.Sig.Output
	if !f.Header.Async {
		awaited, ok, err := sig.futureOutput(output, 0)
		if err != nil {
			return nil, err
		}
		if ok {
			output = awaited
			call.Async = true
			inline = true
		}
	}
	ret, err := sig.shape(output, false, 0)
	if err != nil {
		return nil, fmt.Errorf("retorno: %w", err)
	}
	fn.Ret = ret.typ
	call.ReturnInput = generics[ret.generic]
	call.Result = ret.kind == resultType
	if ret.toZr("value", "Err") != "value" {
		call.Convert = ret.toZr
	}
	if inline || ret.needsInference() {
		fn.Bridge = call
		return fn, nil
	}
	code := "::" + rustPath(path) + "(" + strings.Join(args, ", ") + ")"
	if call.Async {
		code += ".await"
	}
	fn.Bridge = bridge{async: call.Async, body: ret.toZr(code, "$ERROR")}
	return fn, nil
}

// Escape Rust keywords when building a qualified path from rustdoc identifiers.
func rustPath(path string) string {
	parts := strings.Split(path, "::")
	for i, s := range parts {
		if strings.Contains(rustKeywords, " "+s+" ") {
			parts[i] = "r#" + s
		}
	}
	return strings.Join(parts, "::")
}

const rustKeywords = " as break const continue crate else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while async await dyn abstract become box do final macro override priv typeof unsized virtual yield try "
