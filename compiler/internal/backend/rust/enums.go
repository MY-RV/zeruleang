package rust

import (
	"fmt"
	"github.com/my-rv/zeruleang/internal/ir"
	"strings"
)

type enumHelpers struct{ data, values, fromKey, fromValue, tableName, staticValue, ordinal string }

func (h *enumHelpers) table() string { return h.tableName }

func (e *emitter) helpers(en *ir.Enum) *enumHelpers {
	if h := e.enumHelpers[en]; h != nil {
		return h
	}
	h := &enumHelpers{data: e.fresh("data"), values: e.fresh("values"), fromKey: e.fresh("from_key"), fromValue: e.fresh("from_value")}
	h.tableName = e.generatedName(h.data + "_table")
	h.staticValue = e.generatedName(h.fromValue + "_static")
	if !ir.IsCopy(en) && en.ValueType != ir.Void {
		h.ordinal = e.generatedName(h.data + "_ordinal")
	}
	e.enumHelpers[en] = h
	return h
}
func (e *emitter) enum(en *ir.Enum, funcs []*ir.Func) {
	h := e.helpers(en)
	name := e.symbolName(en)
	e.line("")
	customEq, customString := false, false
	for _, f := range funcs {
		if f.Owner == en && f.Protocol {
			customEq = customEq || f.Name == "[==]"
			customString = customString || f.Name == "[text]"
		}
	}
	derive := ""
	if en.CloneMethod == nil {
		derive = "Clone, "
	}
	if ir.IsCopy(en) {
		derive += "Copy, "
	}
	if e.comparisons[en] {
		derive += "Hash, "
	}
	if !customEq {
		derive += "PartialEq, Eq, "
	}
	e.line("#[derive(%sDebug)]", derive)
	repr := "u8"
	if len(en.Cases) > 65536 {
		repr = "usize"
	} else if len(en.Cases) > 256 {
		repr = "u16"
	}
	e.line("#[repr(%s)]", repr)
	e.line("%senum %s {", visibility(en.Vis), name)
	e.ind++
	for _, ec := range en.Cases {
		e.line("%s,", ident(ec.Name))
	}
	e.ind--
	e.line("}")
	e.line("impl %s {", name)
	e.ind++
	if en.ValueType != ir.Void {
		e.line("%sfn %s() -> &'static [%s; %d] {", visibility(en.Vis), h.table(), e.enumTableType(en.ValueType), len(en.Cases))
		e.ind++
		e.line("static DATA: [%s; %d] = [", e.enumTableType(en.ValueType), len(en.Cases))
		e.ind++
		for _, ec := range en.Cases {
			e.line("%s,", e.enumTableLiteral(ec.Value))
		}
		e.ind--
		e.line("];")
		e.line("&DATA")
		e.ind--
		e.line("}")
		receiver, ordinal := "self", "self as usize"
		if h.ordinal != "" {
			e.line("%sfn %s(&self) -> usize {", visibility(en.Vis), h.ordinal)
			e.ind++
			e.line("match self {")
			e.ind++
			for i, ec := range en.Cases {
				e.line("Self::%s => %d,", ident(ec.Name), i)
			}
			e.ind--
			e.line("}")
			e.ind--
			e.line("}")
			receiver, ordinal = "&self", "self."+h.ordinal+"()"
		}
		e.line("%sfn %s(%s) -> %s {", visibility(en.Vis), h.data, receiver, e.rustType(en.ValueType, false))
		e.ind++
		e.line("%s", e.enumTableOwned("Self::"+h.table()+"()["+ordinal+"]", en.ValueType))
		e.ind--
		e.line("}")
	}

	var cases []string
	for _, ec := range en.Cases {
		cases = append(cases, "Self::"+ident(ec.Name))
	}
	e.line("%sfn %s() -> &'static [Self; %d] {", visibility(en.Vis), h.values, len(cases))
	e.ind++
	if !ir.IsCopy(en) {
		e.line("static VALUES: [%s; %d] = [%s];", name, len(cases), strings.ReplaceAll(strings.Join(cases, ", "), "Self::", name+"::"))
		e.line("&VALUES")
	} else {
		e.line("&[%s]", strings.Join(cases, ", "))
	}
	e.ind--
	e.line("}")
	e.line("%sfn %s(value: &str) -> (%s<Self>, %s<%s>) {", visibility(en.Vis), h.fromKey, e.optionType, e.optionType, e.errorName())
	e.ind++
	e.line("match value {")
	e.ind++
	for _, ec := range en.Cases {
		e.line("%s => (%s(Self::%s), %s),", quote(ec.Name), e.some, ident(ec.Name), e.none)
	}
	e.line("_ => (%s, %s(%s)),", e.none, e.some, e.basicError(e.stringType+"::from("+quote("key inválida para "+en.Name)+")"))
	e.ind--
	e.line("}")
	e.ind--
	e.line("}")
	if en.ValueType != ir.Void {
		e.line("%sfn %s(value: %s) -> (%s<Self>, %s<%s>) {", visibility(en.Vis), h.fromValue, e.rustType(en.ValueType, true), e.optionType, e.optionType, e.errorName())
		e.ind++
		for i, ec := range en.Cases {
			condition := e.enumTableEqual("value", fmt.Sprintf("Self::%s()[%d]", h.table(), i), en.ValueType)
			if en.ValueType == ir.Utf16 || en.ValueType == ir.Utf32 {
				condition = fmt.Sprintf("value == Self::%s()[%d]", h.table(), i)
			}
			e.line("if %s { return (%s(Self::%s), %s); }", condition, e.some, ident(ec.Name), e.none)
		}

		e.line("(%s, %s(%s))", e.none, e.some, e.basicError(e.stringType+"::from("+quote("valor inválido para "+en.Name)+")"))
		e.ind--
		e.line("}")
		e.line("%sfn %s(value: &%s) -> (%s<Self>, %s<%s>) {", visibility(en.Vis), h.staticValue, e.enumTableType(en.ValueType), e.optionType, e.optionType, e.errorName())
		e.ind++
		for i, ec := range en.Cases {
			condition := e.enumStaticEqual("(*value)", fmt.Sprintf("Self::%s()[%d]", h.table(), i), en.ValueType)
			e.line("if %s { return (%s(Self::%s), %s); }", condition, e.some, ident(ec.Name), e.none)
		}
		e.line("(%s, %s(%s))", e.none, e.some, e.basicError(e.stringType+"::from("+quote("valor inválido para "+en.Name)+")"))
		e.ind--
		e.line("}")
	}
	for _, f := range funcs {
		if f.Owner == en {
			e.line("")
			e.fn(f)
		}
	}
	e.ind--
	e.line("}")
	if customString {
		return
	}
	e.line("impl ::std::fmt::Display for %s {", name)
	e.ind++
	e.line("fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {")
	e.ind++
	e.line("f.write_str(match self {")
	e.ind++
	for _, ec := range en.Cases {
		e.line("Self::%s => %s,", ident(ec.Name), quote(ec.Name))
	}
	e.ind--
	e.line("})")
	e.ind--
	e.line("}")
	e.ind--
	e.line("}")
}

func (e *emitter) switchLabel(x *ir.Switch) string {
	if x.Label != "" {
		return x.Label
	}
	if l := e.switchLabels[x]; l != "" {
		return l
	}
	l := e.fresh("blk")
	e.switchLabels[x] = l
	return l
}
func (e *emitter) emitSwitch(x *ir.Switch) {
	if x.Rescue != nil {
		e.protected(x.T, func() { e.rawSwitch(x) }, func(payload string) {
			e.line("let %s = crate::%s::caught_error(%s);", rescueBinding(x.Rescue.Error.Name), e.runtime, payload)
			body := x.Rescue.Body
			if x.Fallback != nil {
				copy := *body
				copy.Stmts = append(append([]ir.Stmt{}, body.Stmts...), &ir.Return{Label: e.switchLabel(x), Value: x.Fallback})
				body = &copy
			}
			e.rescueValue(body, x.T, e.switchLabel(x))
		})
		return
	}
	e.rawSwitch(x)
}
func (e *emitter) rawSwitch(x *ir.Switch) {
	if e.deferTargets[x.Label] && !e.activeDefers[x.Label] {
		e.line("{")
		e.ind++
		e.deferredScope(x, []string{x.Label}, x.T, false, func() { e.rawSwitch(x) })
		e.ind--
		e.line("}")
		return
	}

	value := x.T != ir.Void || e.targetLabels[x.Label] || e.deferTargets[x.Label]
	done := e.localLabel(e.switchLabel(x))
	defer done()
	if value {
		e.line("%s: {", e.label(e.switchLabel(x)))
		e.ind++
	}

	if branches := asmBranches(x); branches != nil {
		e.asmSwitch(x, branches)
	} else {
		e.switchArms(x)
	}
	if x.Fallback != nil {
		e.line("%s", e.expr(x.Fallback, owned))
	}
	if value || switchBreak(x) {
		e.ind--
		e.line("}")
	}
}

func (e *emitter) switchArms(x *ir.Switch) {
	subject := e.expr(x.Subject, natural)
	t := x.Subject.Type()
	views := ir.ProjectedViews(x.Subject)
	optional, _ := t.(*ir.Optional)
	pattern := func(key string) string {
		if optional != nil {
			return e.some + "(" + key + ")"
		}
		return key
	}
	if optional != nil {
		subject = "(" + subject + ").as_ref()"
		t = optional.Elem
	} else if t.Kind() == ir.KUnion {
		subject = e.expr(x.Subject, view)
		if ir.IsCopy(x.Subject.Type()) {
			subject = "&(" + e.expr(x.Subject, natural) + ")"
		}
	}
	if x.Subject.Type() == ir.String {
		subject = e.expr(x.Subject, asStr)
	}
	e.line("match %s {", subject)
	e.ind++
	hasElse := false
	emit := func(b *ir.SwitchBranch) {
		var keys []string
		if b.Else && b.Binding == nil {
			keys = []string{"_"}
			hasElse = true

		} else if ir.IsFloat(x.Subject.Type()) {
			name := e.fresh()
			tests := make([]string, 0, len(b.Keys))
			for _, key := range b.Keys {
				tests = append(tests, name+" == "+e.expr(key, natural))
			}
			keys = []string{name + " if " + strings.Join(tests, " || ")}
		} else {
			if b.Present {
				keys = append(keys, pattern("_"))
			}
			for _, member := range b.Members {
				name := "_"
				if b.Binding != nil {
					name = e.varName(b.Binding)
				}
				key := e.unionName(t.(*ir.Union), views != nil) + "::" + unionCase(member) + "(" + name + ")"
				if b.Binding != nil && b.Binding.ViewElement {
					key = "&" + key
				}
				keys = append(keys, pattern(key))
			}
			var guarded []*ir.UnionValue
			for _, k := range b.Keys {
				if v, ok := k.(*ir.UnionValue); ok {
					if v.X != nil {
						guarded = append(guarded, v)
					} else {
						keys = append(keys, pattern(e.unionName(v.Union, views != nil)+"::"+unionCase(v.Index)))
					}
				} else {
					keys = append(keys, e.expr(k, natural))
				}
			}
			if len(guarded) > 0 {
				if len(keys) > 0 {
					e.line("%s => {", strings.Join(keys, " | "))
					e.stmts(b.Body)
					e.line("},")
				}
				for _, v := range guarded {
					e.line("%s => {", e.unionPattern(v.Union, v.Index, v.X, optional != nil, views))
					e.stmts(b.Body)
					e.line("},")
				}
				return
			}
		}
		e.line("%s => {", strings.Join(keys, " | "))
		e.stmts(b.Body)
		e.line("},")
	}
	for _, b := range x.Branches {
		if !b.Else {
			emit(b)
		}
	}
	for _, b := range x.Branches {
		if b.Else {
			emit(b)
		}
	}
	if !x.Exhaustive && !hasElse {
		e.line("_ => {},")
	}
	e.ind--
	e.line("}")
}

func switchBreak(x *ir.Switch) bool {
	var has func(ir.Stmt) bool
	has = func(s ir.Stmt) bool {
		switch s := s.(type) {
		case *ir.Break:
			return s.Label == x.Label
		case *ir.Block:
			for _, s := range s.Stmts {
				if has(s) {
					return true
				}
			}
		case *ir.If:
			return has(s.Then) || s.Else != nil && has(s.Else)
		case *ir.Loop:
			return has(s.Body)
		}
		return false
	}
	for _, b := range x.Branches {
		if has(b.Body) {
			return true
		}
	}
	return false
}

// Table entries borrow immutable text and arrays. Owning copies are made only
// when a zerulean expression asks to own the data (for example d := Grade.A()).
func (e *emitter) enumTableType(t ir.Type) string {
	if t == ir.UTF {
		return "crate::" + e.textModule + "::UtfView<'static>"
	}
	if ir.IsText(t) {
		if t == ir.Utf16 || t == ir.Utf32 {
			return "&'static " + wideTextUnits(t)
		}
		return "&'static str"
	}
	switch t := t.(type) {
	case *ir.Array:
		elem := e.enumTableType(t.Elem)
		if t.Len != nil {
			return "&'static [" + elem + "; " + e.rustType(t.Len, false) + "]"
		}
		return "&'static [" + elem + "]"
	case *ir.Optional:
		return e.optionType + "<" + e.enumTableType(t.Elem) + ">"
	case *ir.Struct:
		parts := []string{}
		for _, f := range t.Fields {
			parts = append(parts, e.enumTableType(f.Type))
		}
		return tupleCode(parts)
	}
	return e.rustType(t, false)
}
func (e *emitter) enumTableLiteral(x ir.Expr) string {
	switch x := x.(type) {
	case *ir.NumberWiden:
		return e.enumTableLiteral(x.X) + " as " + e.rustType(x.T, false)
	case *ir.InterfaceValue:
		if x.Interface == ir.UTF {
			return e.utfView(x)
		}
	case *ir.Str:
		if x.T == ir.String {
			return quote(x.Value)
		}
		return "&" + wideTextLiteral(x.Value, x.T)
	case *ir.ArrayLit:
		parts := []string{}
		for _, v := range x.Elems {
			parts = append(parts, e.enumTableLiteral(v))
		}
		return "&[" + strings.Join(parts, ", ") + "]"
	case *ir.StructLit:
		parts := []string{}
		for _, field := range x.Struct.Fields {
			for _, f := range x.Fields {
				if f.Field == field {
					parts = append(parts, e.enumTableLiteral(f.Value))
				}
			}
		}
		return tupleCode(parts)
	case *ir.Some:
		return e.some + "(" + e.enumTableLiteral(x.X) + ")"
	}
	return e.expr(x, natural)
}
func (e *emitter) enumTableOwned(code string, t ir.Type) string {
	if ir.IsText(t) {
		return e.textOwned(code, t)
	}
	switch t := t.(type) {
	case *ir.Array:
		if t.Len != nil {
			entry, index := e.fresh("entry"), e.fresh("index")
			return "{ let " + entry + " = " + code + "; ::std::array::from_fn::<_, " + e.rustType(t.Len, false) +
				", _>(|" + index + "| " + e.enumTableOwned(entry+"["+index+"]", t.Elem) + ") }"
		}
		item := e.fresh("item")
		return "(" + code + ").iter().map(|" + item + "| " + e.enumTableOwned("(*"+item+")", t.Elem) + ").collect()"
	case *ir.Optional:
		item := e.fresh("item")
		return "(" + code + ").as_ref().map(|" + item + "| " + e.enumTableOwned("(*"+item+")", t.Elem) + ")"
	case *ir.Struct:
		fields := []string{}
		for i, f := range t.Fields {
			value := e.enumTableOwned(fmt.Sprintf("(%s).%d", code, i), f.Type)
			fields = append(fields, ident(f.Name)+": "+e.fieldValue(t, f, value))
		}
		return e.structLiteral(t, strings.Join(fields, ", "))
	case *ir.Enum:
		if !ir.IsCopy(t) {
			return e.enumCaseCopy(code, t)
		}
	}
	return code
}
func (e *emitter) enumTableEqual(value, entry string, t ir.Type) string {
	switch t := t.(type) {
	case *ir.Struct:
		parts := []string{}
		for i, f := range t.Fields {
			parts = append(parts, e.enumTableEqual(value+"."+ident(f.Name), fmt.Sprintf("(%s).%d", entry, i), f.Type))
		}
		if len(parts) == 0 {
			return "true"
		}
		return strings.Join(parts, " && ")
	case *ir.Array:
		return value + ".len() == (" + entry + ").len() && " + value + ".iter().zip((" + entry + ").iter()).all(|(a, b)| " + e.enumTableEqual("(*a)", "(*b)", t.Elem) + ")"
	case *ir.Optional:
		return "match ((" + value + ").as_ref(), " + entry + ") { (" + e.some + "(a), " + e.some + "(b)) => " + e.enumTableEqual("(*a)", "b", t.Elem) + ", (" + e.none + ", " + e.none + ") => true, _ => false }"
	}
	if t == ir.UTF {
		return "(" + value + ").as_utf().text() == (" + entry + ").text()"
	}
	if t == ir.Utf16 || t == ir.Utf32 {
		return "&(" + value + ").0[..] == " + entry
	}
	return value + " == " + entry
}

// Compare static representations field by field: enum data may contain more
// fields than Rust's tuple PartialEq implementations support.
func (e *emitter) enumStaticEqual(value, entry string, t ir.Type) string {
	if t == ir.UTF {
		return "(" + value + ").text() == (" + entry + ").text()"
	}
	switch t := t.(type) {
	case *ir.Struct:
		parts := []string{}
		for i, f := range t.Fields {
			parts = append(parts, e.enumStaticEqual(fmt.Sprintf("(%s).%d", value, i), fmt.Sprintf("(%s).%d", entry, i), f.Type))
		}
		if len(parts) == 0 {
			return "true"
		}
		return strings.Join(parts, " && ")
	case *ir.Array:
		return "(" + value + ").len() == (" + entry + ").len() && (" + value + ").iter().zip((" + entry + ").iter()).all(|(a, b)| " + e.enumStaticEqual("(*a)", "(*b)", t.Elem) + ")"
	case *ir.Optional:
		return "(match (" + value + ", " + entry + ") { (" + e.some + "(a), " + e.some + "(b)) => " + e.enumStaticEqual("a", "b", t.Elem) + ", (" + e.none + ", " + e.none + ") => true, _ => false })"
	}
	return value + " == " + entry
}

func (e *emitter) enumTablePlace(x ir.Expr) (string, bool) {
	switch x := x.(type) {
	case *ir.EnumData:
		en := x.X.Type().(*ir.Enum)
		h := e.helpers(en)
		value := "(" + e.expr(x.X, natural) + ")"
		if h.ordinal != "" {
			return e.declarationName(en) + "::" + h.table() + "()[" + value + "." + h.ordinal + "()]", true
		}
		return e.declarationName(en) + "::" + h.table() + "()[" + value + " as usize]", true
	case *ir.FieldRef:
		if base, ok := e.enumTablePlace(x.X); ok {
			st := x.X.Type().(*ir.Struct)
			for i, f := range st.Fields {
				if f == x.Field {
					return fmt.Sprintf("(%s).%d", base, i), true
				}
			}
		}
	case *ir.Index:
		if base, ok := e.enumTablePlace(x.X); ok {
			index := "(" + e.expr(x.At, natural) + ") as usize"
			if ir.IsText(x.X.Type()) {
				return e.textUnitAt(base, index, x.X.Type()), true
			}
			return "(" + base + ")[" + index + "]", true
		}
	}
	return "", false
}
func (e *emitter) enumTableRead(code string, t ir.Type, c ctx) string {
	if _, ok := t.(*ir.Struct); ok {
		entry := e.fresh("entry")
		code = "{ let " + entry + " = &(" + code + "); " + e.enumTableOwned(entry, t) + " }"
		return e.valueAdapt(code, t, c)
	}
	if c == owned {
		return e.enumTableOwned(code, t)
	}
	if ir.IsFixedArray(t) && e.enumTableType(t) != "&'static "+e.rustType(t, false) {
		return e.valueAdapt(e.enumTableOwned(code, t), t, c)
	}
	return code
}

// Un caso se repite por su nombre incluso si el enum define [clone] o Drop.
func (e *emitter) enumCaseCopy(code string, t *ir.Enum) string {
	var arms []string
	for _, ec := range t.Cases {
		name := e.declarationName(t) + "::" + ident(ec.Name)
		arms = append(arms, name+" => "+name)
	}
	return "(match &(" + code + ") { " + strings.Join(arms, ", ") + " })"
}

func (e *emitter) enumValues(x *ir.EnumValues, c ctx) string {
	code := e.declarationName(x.Enum) + "::" + e.helpers(x.Enum).values + "()"
	if c == owned {
		if !ir.IsCopy(x.Enum) {
			return code + ".iter().map(|v| " + e.enumCaseCopy("v", x.Enum) + ").collect::<::std::vec::Vec<_>>()"
		}
		return code + ".to_vec()"
	}
	return code
}

func (e *emitter) enumLookup(x *ir.EnumLookup) string {
	if data, ok := x.X.(*ir.EnumData); ok && !x.Key && data.X.Type() == x.Enum {
		entry, _ := e.enumTablePlace(data)
		return e.declarationName(x.Enum) + "::" + e.helpers(x.Enum).staticValue + "(&(" + entry + "))"
	}
	helper := e.helpers(x.Enum).fromValue
	want := x.Enum.ValueType
	if x.Key {
		helper = e.helpers(x.Enum).fromKey
		want = ir.String
	}
	return e.declarationName(x.Enum) + "::" + helper + "(" + e.argument(x.X, &ir.Var{Type: want}) + ")"
}

func (e *emitter) switchExpr(x *ir.Switch, c ctx) string {
	old, ind := e.sb, e.ind
	e.sb = &strings.Builder{}
	e.ind = 0
	e.emitSwitch(x)
	code := strings.TrimSpace(e.sb.String())
	if x.Rescue != nil {
		code = "{\n" + code + "\n}"
	}
	e.sb = old
	e.ind = ind
	if x.T == ir.String {
		return adapt("("+code+")", c, true)
	}
	if x.T.Kind() == ir.KArray {
		return arrayAdapt("("+code+")", c)
	}
	if ir.IsOwned(x.T) && c == view {
		return "&(" + code + ")"
	}
	return "(" + code + ")"
}

func (e *scanState) scanSwitch(x *ir.Switch) {
	e.usesSwitch = true
	if x.Rescue != nil {
		e.usesRuntime = true
		e.usesRescue = true
		e.usesError = true
		e.scanVariable(x.Rescue.Error)
		e.scanStmt(x.Rescue.Body)
	}
	e.scanExpr(x.Subject)
	branches := asmBranches(x)
	outer := e.asmScope
	for _, b := range x.Branches {
		if branches != nil {
			e.asmScope = branches[b] & outer
		}
		for _, k := range b.Keys {
			e.scanExpr(k)
		}
		e.scanStmt(b.Body)
	}
	e.asmScope = outer
}
