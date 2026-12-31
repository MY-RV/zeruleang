// Emisión de tipos Rust, identificadores y literales de formato.
package rust

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

// ---- tipos y nombres ----

func (e *emitter) rustType(t ir.Type, param bool) string {
	if x, ok := t.(*ir.Exclusive); ok {
		return e.exclusiveType(x)
	}
	if f, ok := t.(*ir.Function); ok {
		return e.functionObjectType(f, false)
	}
	if t == ir.ActiveLock {
		if param {
			return "&::zrrt::refs::ActiveLock<'_>"
		}
		return "::zrrt::refs::ActiveLock<'_>"
	}
	if t == ir.LockOptionsType {
		return "::zrrt::refs::Options<'_>"
	}
	if ir.IsKeyType(t) {
		if param {
			return "&::zrrt::refs::LockKey<'_>"
		}
		return "::zrrt::refs::LockKey<'_>"
	}
	if t == ir.LockToken {
		return "&::zrrt::refs::LockToken"
	}
	if t == ir.Void || t == ir.Never {
		return "()"
	}
	if a, ok := t.(*ir.Array); ok {
		if a.Len != nil {
			code := "[" + e.rustType(a.Elem, false) + "; " + e.rustType(a.Len, false) + "]"
			if param {
				return "&" + code
			}
			return code
		}
		if param {
			return "&[" + e.rustType(a.Elem, false) + "]"
		}
		return e.vectorType + "<" + e.rustType(a.Elem, false) + ">"
	}
	if p, ok := t.(*ir.TypeParam); ok && p.Numeric {
		return ident(p.Name)
	}
	if unit, ok := t.(*ir.TextUnitType); ok {
		return "<" + e.rustType(unit.Text, false) + " as crate::" + e.textModule + "::Source>::Unit"
	}
	if t == ir.TextRunes {
		return "crate::" + e.textModule + "::Runes<'_>"
	}
	if t == ir.Utf16 || t == ir.Utf32 {
		name := "Utf16"
		if t == ir.Utf32 {
			name = "Utf32"
		}
		if param {
			return "&" + wideTextUnits(t)
		}
		return "crate::" + e.textModule + "::" + name
	}
	if t == ir.Rune {
		return "char"
	}
	if t == ir.String {
		if param {
			return "&str" // parámetro sin marca = préstamo = vista
		}
		return e.stringType
	}
	if u, ok := t.(*ir.Union); ok {
		if param && !ir.IsCopy(u) {
			return "&" + e.declarationName(u)
		}
		return e.declarationName(u)
	}
	if t == ir.UTF {
		if param {
			return "crate::" + e.textModule + "::UtfView<'_>"
		}
		return "crate::" + e.textModule + "::UtfValue"
	}
	if ir.IsError(t) && !param {
		return e.errorName()
	}
	if i, ok := t.(*ir.Interface); ok {
		if param {
			return "&dyn " + e.interfaceType(i)
		}
		return "::std::boxed::Box<dyn " + e.interfaceType(i) + ">"
	}
	if en, ok := t.(*ir.Enum); ok {
		if param && !ir.IsCopy(en) {
			return "&" + e.declarationName(en)
		}
		return e.declarationName(en)
	}
	if st, ok := t.(*ir.Struct); ok {
		if param {
			return "&" + e.structType(st)
		}
		return e.structType(st)
	}
	if param && !ir.IsCopy(t) {
		return "&" + e.rustType(t, false)
	}
	switch t := t.(type) {
	case *ir.Uninit:
		return "::zrrt::raw::Uninit<" + e.rustType(t.Elem, false) + ">"
	case *ir.Owner:
		if !ir.IsSystemMem(t.Allocator) {
			return e.memoryType(t, "'_")
		}
		return "::zrrt::owner::Owned<" + e.rustType(t.Elem, false) + ">"
	case *ir.Pointer:
		return "::zrrt::pointer::Ptr<" + e.rustType(t.Elem, false) + ">"
	case *ir.TimeType:
		return "crate::zr_rt::" + t.String()
	case *ir.Yield:
		return e.cursorType(t.Elem, "'static")
	case *ir.Async:
		return "crate::zr_rt::Task<" + e.rustType(t.Elem, false) + ">"
	case *ir.Iterator:
		n := "Iterator"
		if t.Iterable {
			n = "Iterable"
		} else if t.Traversal {
			n = "Traversal"
		}
		return "crate::" + e.iteratorRuntime + n + "<" + e.rustType(t.Elem, false) + ">"
	case *ir.Result:
		return "::std::result::Result<" + e.rustType(t.Elem, false) + ", " + e.errorName() + ">"
	case *ir.Optional:
		return e.optionType + "<" + e.rustType(t.Elem, false) + ">"
	case *ir.Group:
		var elems []string
		for _, t := range t.Types {
			elems = append(elems, e.rustType(t, false))
		}
		return tupleCode(elems)
	case *ir.Tuple:
		var elems []string
		for _, elem := range t.Elems {
			elems = append(elems, e.rustType(elem, false))
		}
		return "(" + strings.Join(elems, ", ") + ")"
	}
	return t.String()
}

func (e *emitter) cursorType(elem ir.Type, lifetime string) string {
	return "crate::zr_rt::Yield<" + lifetime + ", " + e.rustType(elem, false) + ">"
}

func (e *emitter) localType(t ir.Type) string {
	if ir.ContainsRustType(t) {
		return "_"
	}
	if elem := ir.LazyCursorElem(t); elem != nil {
		return e.cursorType(elem, "'_")
	}
	return e.rustType(t, false)
}

func (e *emitter) paramType(v *ir.Var) string {
	if a, ok := v.Type.(*ir.Array); ok && a.Len == nil && v.Mode == "&" && e.usesBuffers && !v.Variadic {
		return "&mut dyn ::zrrt::buffer::Array<" + e.rustType(a.Elem, false) + ">"
	}
	if v.AddressParam {
		return "&" + e.rustType(v.Type, false)
	}
	if v.Variadic {
		a, ok := v.Type.(*ir.Array)
		if ok {
			elem := e.variadicElementType(a.Elem, v.VariadicMode)
			if v.VariadicGeneric && v.VariadicMode != "*" {
				elem = "&" + e.rustType(a.Elem, false)
			}
			prefix := "&"
			if v.VariadicMode == "&" {
				prefix = "&mut "
			}
			return prefix + "[" + elem + "]"
		}
	}
	if elem := ir.LazyCursorElem(v.Type); elem != nil && v.Mode != "*" {
		if v.Mode == "&" {
			return "&mut " + e.cursorType(elem, "'_")
		}
		return "&" + e.cursorType(elem, "'_")
	}
	if f, ok := v.Type.(*ir.Function); ok {
		if v.Generic {
			boxed := e.rustType(f, false)
			if v.Awaitable {
				boxed = e.awaitableBox(f, f.Mode, v.AwaitableSend, false)
			}
			switch v.Mode {
			case "*":
				return boxed
			case "&":
				return "&mut " + boxed
			default:
				return "&" + boxed
			}
		}
		return e.functionParamType(v, false)
	}
	if i, ok := v.Type.(*ir.Interface); ok && i != ir.UTF && v.Mode == "&" {
		return "&mut dyn " + e.interfaceType(i)
	}
	if utfMutableParam(v) {
		return "&mut dyn crate::" + e.textModule + "::ErasedMut"
	}
	switch v.Mode {
	case "*":
		return e.rustType(v.Type, false)
	case "&":
		return "&mut " + e.rustType(v.Type, false)
	}
	return e.rustType(v.Type, true)
}

func (e *emitter) varName(v *ir.Var) string {
	if v.Global != nil {
		return e.globalPlace(v.Global, false)
	}
	if name, ok := e.captureNames[v]; ok {
		return name
	}
	if n := e.storageNames[v]; n != "" {
		if e.immutableSlots[v] {
			return "(*" + n + ".get().unwrap())"
		}
		return "(*" + n + ")"
	}
	if v == e.receiver {
		return "self"
	}
	return ident(v.Name)
}

var rustKeywords = map[string]bool{}

func init() {
	for _, k := range strings.Fields(`as break const continue crate else enum extern false fn for
		if impl in let loop match mod move mut pub ref return self Self static struct super trait
		true type unsafe use where while async await dyn abstract become box do final macro
		override priv typeof unsized virtual yield try gen`) {
		rustKeywords[k] = true
	}
}

func ident(name string) string {
	switch name {
	case "self", "Self", "super", "crate":
		return name + "_"
	}
	if rustKeywords[name] {
		return "r#" + name
	}
	return name
}

func quote(s string) string {
	var b strings.Builder
	b.WriteByte('"')
	for _, r := range s {
		switch r {
		case '\\':
			b.WriteString(`\\`)
		case '"':
			b.WriteString(`\"`)
		case '\n':
			b.WriteString(`\n`)
		case '\t':
			b.WriteString(`\t`)
		case '\r':
			b.WriteString(`\r`)
		case 0:
			b.WriteString(`\0`)
		default:
			if r < 0x20 {
				fmt.Fprintf(&b, `\u{%x}`, r)
			} else {
				b.WriteRune(r)
			}
		}
	}
	b.WriteByte('"')
	return b.String()
}

// fmtLit escapa texto para un string de formato (llaves dobles).
func fmtLit(s string) string {
	q := quote(s)
	q = q[1 : len(q)-1]
	q = strings.ReplaceAll(q, "{", "{{")
	return strings.ReplaceAll(q, "}", "}}")
}
func tupleItems(xs []string) string {
	s := strings.Join(xs, ", ")
	if len(xs) == 1 {
		s += ","
	}
	return s
}
func tupleCode(xs []string) string { return "(" + tupleItems(xs) + ")" }

func (e *emitter) declIdent(d ir.Declaration) string {
	if d == e.errorInterface {
		return e.errorTrait
	}
	if st, ok := d.(*ir.Struct); ok {
		if st.Base != nil {
			st = st.Base
		}
		if name := e.structNames[st]; name != "" {
			return ident(name)
		}
	}
	return e.symbolName(d)
}

func structBase(st *ir.Struct) *ir.Struct {
	if st.Base != nil {
		return st.Base
	}
	return st
}

func rustCtor(name string) string { return strings.Replace(name, "<", "::<", 1) }

func (e *emitter) structLiteral(st *ir.Struct, fields string) string {
	return rustCtor(e.structType(st)) + " { " + fields + " }"
}

func (e *emitter) structLit(x *ir.StructLit) string {
	if ir.IsSystemMem(x.Struct) {
		return "::zrrt::System"
	}
	var fields []string
	for _, f := range x.Fields {
		fields = append(fields, ident(f.Field.Name)+": "+e.fieldValue(x.Struct, f.Field, e.storedFunction(f.Value, f.Field)))
	}
	return e.structLiteral(x.Struct, strings.Join(fields, ", "))
}

func (e *scanState) scanStruct(t *ir.Struct) {
	if ir.IsCollection(t) {
		e.needsZrrt, e.usesCollections = true, true
	}
	if t.Base != nil {
		e.usesGenericUTF = e.usesGenericUTF || instantiatedErasedUTF(t.Base.TypeParams, t.Args)
	}
	if ir.IsHandleType(t) {
		e.needsZrrt, e.usesHandles = true, true
		for _, arg := range t.Args {
			e.scanType(arg)
		}
		return
	}
	if ir.IsAtomic(t) {
		e.usesAtomic, e.needsZrrt = true, true
	}
	for _, p := range t.TypeParams {
		e.scanType(p)
	}
	for i, arg := range t.Args {
		if t.Base != nil && i < len(t.Base.TypeParams) && t.Base.TypeParams[i].Has("Hashable") && t.Base.TypeParams[i].ListMembers() == nil {
			e.compareParts(arg, true)
		}
		if t.Base != nil && ir.ContainsExclusive(arg) {
			if e.exclusiveParams == nil {
				e.exclusiveParams = map[*ir.TypeParam]bool{}
			}
			e.exclusiveParams[t.Base.TypeParams[i]] = true
		}
		e.scanType(arg)
	}
	for _, field := range t.Fields {
		e.scanType(field.Type)
	}
}
