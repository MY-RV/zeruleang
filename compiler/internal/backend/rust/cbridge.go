package rust

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/adapter"
	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// El crate generado no conoce zrrt ni los módulos de zerulean. Las estructuras
// por valor tienen una representación C equivalente en ambos lados.
type cBridge struct {
	code    strings.Builder
	calls   map[*ir.Func]string
	records map[*ir.Struct]string
}

func planCBridge(p *ir.Program) *cBridge {
	b := &cBridge{}
	for _, fn := range p.Funcs {
		spec, ok := fn.Bridge.(*adapter.CFunction)
		if !ok {
			continue
		}
		if b.calls == nil {
			b.calls = map[*ir.Func]string{}
			b.records = map[*ir.Struct]string{}
		}
		id := len(b.calls)
		b.calls[fn] = fmt.Sprintf("::cbridge::call%d", id)
		var params, foreign, args []string
		for i, p := range fn.Params {
			arg := fmt.Sprintf("a%d", i)
			typ := b.abiType(p.Type)
			params = append(params, arg+": "+typ)
			if spec.CharParams[i] {
				typ = cChar
				args = append(args, arg+" as "+cChar)
			} else {
				args = append(args, arg)
			}
			foreign = append(foreign, arg+": "+typ)
		}
		sig, foreignSig := "("+strings.Join(params, ", ")+")", "("+strings.Join(foreign, ", ")+")"
		result := ""
		if fn.Ret != ir.Void {
			typ := b.abiType(fn.Ret)
			sig += " -> " + typ
			if spec.CharRet {
				typ, result = cChar, " as "+typ
			}
			foreignSig += " -> " + typ
		}
		if spec.Link != "" {
			fmt.Fprintf(&b.code, "#[link(name = %s)]\n", quote(spec.Link))
		}
		fmt.Fprintf(&b.code, "unsafe extern \"C\" {\n    #[link_name = %s]\n    fn foreign%d%s;\n}\n", quote(spec.Symbol), id, foreignSig)
		fmt.Fprintf(&b.code, "pub fn call%d%s {\n    unsafe { foreign%d(%s) }%s\n}\n", id, sig, id, strings.Join(args, ", "), result)
	}
	return b
}

const cChar = "::std::ffi::c_char"
const cPointer = "*mut ::std::ffi::c_void"

func (b *cBridge) abiType(t ir.Type) string {
	switch t := t.(type) {
	case *ir.Optional, *ir.Pointer:
		return cPointer
	case *ir.Struct:
		if name := b.records[t]; name != "" {
			return name
		}
		name := fmt.Sprintf("Record%d", len(b.records))
		b.records[t] = name
		var fields []string
		for i, f := range t.Fields {
			fields = append(fields, fmt.Sprintf("pub f%d: %s", i, b.abiType(f.Type)))
		}
		fmt.Fprintf(&b.code, "#[repr(C)]\npub struct %s { %s }\n", name, strings.Join(fields, ", "))
		return name
	default:
		return t.String()
	}
}

// Ninguna conversión sigue el puntero. Una dirección nula nunca entra en Ptr.
func (e *emitter) toC(t ir.Type, value string) string {
	switch t := t.(type) {
	case *ir.Pointer:
		return "(" + value + ").__zr_raw().cast()"
	case *ir.Optional:
		return "(" + value + ").as_ref().map_or(::std::ptr::null_mut(), |p| p.__zr_raw().cast())"
	case *ir.Struct:
		return "::cbridge::" + e.cbridge.records[t] + "::from(" + value + ")"
	}
	return value
}

func (e *emitter) fromC(t ir.Type, value string) string {
	switch t := t.(type) {
	case *ir.Optional:
		elem := e.rustType(t.Elem.(*ir.Pointer).Elem, false)
		return "::std::ptr::NonNull::new((" + value + ").cast::<" + elem + ">()).map(|p| ::zrrt::pointer::Ptr::__zr_addr(p.as_ptr()))"
	case *ir.Pointer:
		return "::zrrt::pointer::Ptr::__zr_addr((" + value + ").cast::<" + e.rustType(t.Elem, false) + ">())"
	case *ir.Struct:
		return "<" + e.structType(t) + " as ::std::convert::From<_>>::from(" + value + ")"
	}
	return value
}

// Las conversiones se definen en el módulo del struct para respetar sus campos privados.
func (e *emitter) cConversions(st *ir.Struct, name string) {
	own, foreign := e.structType(st), "::cbridge::"+name
	var to, from []string
	for i, f := range st.Fields {
		field, slot := ident(f.Name), fmt.Sprintf("f%d", i)
		value := "v." + field
		if f.Type.Kind() == ir.KStruct {
			value = "&" + value
		}
		to = append(to, slot+": "+e.toC(f.Type, value))
		from = append(from, field+": "+e.fromC(f.Type, "v."+slot))
	}
	e.line("impl ::std::convert::From<&%s> for %s {", own, foreign)
	e.line("    fn from(v: &%s) -> Self { Self { %s } }", own, strings.Join(to, ", "))
	e.line("}")
	e.line("impl ::std::convert::From<%s> for %s {", foreign, own)
	e.line("    fn from(v: %s) -> Self { Self { %s } }", foreign, strings.Join(from, ", "))
	e.line("}")
}

func (e *emitter) cCall(x *ir.Call, c ctx) string {
	var args []string
	for i, arg := range x.Args {
		p := x.Func.Params[i]
		switch v := arg.(type) {
		case *ir.Some:
			// Una dirección que zerulean acaba de promover nunca es nula.
			args = append(args, e.toC(v.X.Type(), e.expr(v.X, natural)))
			continue
		case *ir.Nil:
			args = append(args, "::std::ptr::null_mut()")
			continue
		}
		value := e.argument(arg, p)
		args = append(args, e.toC(p.Type, value))
	}
	call := e.cbridge.calls[x.Func] + "(" + strings.Join(args, ", ") + ")"
	return e.valueAdapt(e.fromC(x.Type(), call), x.Type(), c)
}
