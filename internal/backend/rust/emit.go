// Package rust traduce la IR de zerulean a código Rust.
package rust

import (
	"fmt"
	"path/filepath"
	"strings"
	"unicode"

	"github.com/my-rv/zeruleang/internal/ir"
)

// Emit genera main.rs a partir de la IR.
func Emit(p *ir.Program, source string) string {
	e := &emitter{sb: &strings.Builder{}, stringType: "String", vectorType: "Vec", optionType: "Option", errorType: "ZrError", some: "Some", none: "None", names: map[string]bool{}}
	e.hoisted = map[*ir.Var]bool{}
	e.loopVars = map[*ir.Var]bool{}
	e.targetLabels = map[string]bool{}
	e.deferTargets = map[string]bool{}
	e.deferStacks = map[string]string{}
	e.deferAlias = map[string]string{}
	e.captureNames = map[*ir.Var]string{}
	e.captureOwned = map[*ir.Var]bool{}
	e.scan(p)
	e.runtime = "zr_rt"
	if e.usesRuntime {
		e.names[e.runtime] = true
		e.names["zr_main"] = true
		e.renameRuntimeSymbols(p)
	}
	if e.names["Vec"] {
		e.vectorType = "::std::vec::Vec"
	}
	if e.names["Option"] {
		e.optionType = "::std::option::Option"
	}
	if e.names["String"] {
		e.stringType = "::std::string::String"
	}
	if e.names["Some"] || e.names["None"] || e.optionType != "Option" {
		e.some, e.none = "::std::option::Option::Some", "::std::option::Option::None"
	}
	for e.names[e.errorType] {
		e.errorType = "_" + e.errorType
	}
	e.names[e.errorType] = true
	e.moduleNames(p.Modules)
	e.line("// Generado por zer desde %s. No editar.", source)
	e.line("#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,")
	allow := "    dead_code, unreachable_code, non_snake_case"
	if e.usesRescue || e.usesChecked {
		allow += ", non_camel_case_types"
	}
	if e.usesDefer {
		allow += ", unused_unsafe"
	}
	if e.usesRuntime {
		allow += ", arithmetic_overflow, unconditional_panic"
	}
	e.line("%s)]", allow)
	if e.usesError {
		vis := ""
		if len(p.Modules) > 1 {
			vis = "pub(crate) "
		}
		std := "std"
		if e.names["std"] {
			std = "::std"
		}
		e.line("")
		e.line("#[derive(Clone, Debug)]")
		e.line("%sstruct %s { %smsg: %s }", vis, e.errorType, vis, e.stringType)
		e.line("impl %s::fmt::Display for %s {", std, e.errorType)
		e.line("    fn fmt(&self, f: &mut %s::fmt::Formatter<'_>) -> %s::fmt::Result {", std, std)
		e.line("        write!(f, \"{}\", self.msg)")
		e.line("    }")
		e.line("}")
	}
	if e.usesRuntime {
		e.runtimeSupport()
	}
	if len(p.Modules) == 0 {
		e.declarations(p.Structs, p.Enums, p.Funcs)
	} else {
		e.module(p.Modules[0])
		for _, m := range p.Modules[1:] {
			e.line("")
			e.line("mod %s {", e.modules[m])
			e.ind++
			e.module(m)
			e.ind--
			e.line("}")
		}
	}
	return e.sb.String()
}

func visibility(vis string) string {
	switch vis {
	case "itn":
		return "pub(crate) "
	case "pub":
		return "pub "
	}
	return ""
}

// Cada archivo conserva su espacio de nombres, incluso si comparte basename.
func (e *emitter) moduleNames(ms []*ir.Module) {
	e.modules = map[*ir.Module]string{}
	if len(ms) == 0 {
		return
	}
	e.root = ms[0]
	e.modules[e.root] = ""
	reserved := map[string]bool{}
	for _, name := range []string{"String", "Vec", "Option", "Some", "None", "std"} {
		reserved[name] = true
	}
	for name := range e.names {
		reserved[ident(name)] = true
	}
	for _, m := range ms[1:] {
		path, err := filepath.Rel(filepath.Dir(e.root.Path), m.Path)
		if err != nil {
			path = filepath.Base(m.Path)
		}
		path = strings.TrimSuffix(filepath.ToSlash(path), filepath.Ext(path))
		var b strings.Builder
		for _, r := range path {
			if unicode.IsLetter(r) || unicode.IsDigit(r) || r == '_' {
				b.WriteRune(r)
			} else {
				b.WriteByte('_')
			}
		}
		base := b.String()
		if base == "" || base == "_" || unicode.IsDigit([]rune(base)[0]) {
			base = "zr_" + base
		}
		name := base
		for i := 2; reserved[ident(name)]; i++ {
			name = fmt.Sprintf("%s_%d", base, i)
		}
		name = ident(name)
		reserved[name] = true
		e.names[name] = true
		e.modules[m] = name
	}
}

func (e *emitter) module(m *ir.Module) {
	e.current = m
	e.aliases = map[ir.Declaration]string{}
	for _, imp := range m.Imports {
		if _, ok := imp.Decl.(*ir.GroupDecl); ok {
			continue
		}
		name := ident(imp.Name)
		if e.usesRuntime && m == e.root && (imp.Name == "zr_rt" || imp.Name == "zr_main") {
			name = e.fresh("user")
		}
		if name == e.symbolName(imp.Decl) {
			e.line("use %s;", e.qualified(imp.Decl))
		} else {
			e.line("use %s as %s;", e.qualified(imp.Decl), name)
		}
		if _, ok := e.aliases[imp.Decl]; !ok && imp.Name != "_" {
			e.aliases[imp.Decl] = name
		}
	}
	funcs := append([]*ir.Func(nil), m.Funcs...)
	funcs = append(funcs, m.Defaults...)
	e.declarations(m.Structs, m.Enums, funcs)
}

func (e *emitter) qualified(d ir.Declaration) string {
	path := "crate::"
	if name := e.modules[d.DeclModule()]; name != "" {
		path += name + "::"
	}
	return path + e.symbolName(d)
}

func (e *emitter) declarationName(d ir.Declaration) string {
	if d.DeclModule() == e.current {
		return e.symbolName(d)
	}
	if alias, ok := e.aliases[d]; ok {
		return alias
	}
	return e.qualified(d)
}

func (e *emitter) errorName() string {
	if e.current != e.root {
		return "crate::" + e.errorType
	}
	return e.errorType
}

func (e *emitter) declarations(structs []*ir.Struct, enums []*ir.Enum, funcs []*ir.Func) {
	for _, st := range structs {
		e.line("")
		derive := "Clone"
		if st.Small {
			derive += ", Copy"
		}
		e.line("#[derive(%s)]", derive)
		e.line("%sstruct %s {", visibility(st.Vis), e.symbolName(st))
		e.ind++
		for _, f := range st.Fields {
			e.line("%s%s: %s,", visibility(f.Vis), ident(f.Name), e.rustType(f.Type, false))
		}
		e.ind--
		e.line("}")
	}
	for _, en := range enums {
		e.enum(en, funcs)
	}
	for _, st := range structs {
		var methods []*ir.Func
		for _, f := range funcs {
			if f.Owner == st {
				methods = append(methods, f)
			}
		}
		if len(methods) == 0 {
			continue
		}
		e.line("")
		e.line("impl %s {", e.symbolName(st))
		e.ind++
		for i, f := range methods {
			if i > 0 {
				e.line("")
			}
			e.fn(f)
		}
		e.ind--
		e.line("}")
	}
	for _, f := range funcs {
		if f.Owner == nil {
			e.line("")
			e.fn(f)
		}
	}
}

type emitter struct {
	sb            *strings.Builder
	ind           int
	receiver      *ir.Var
	stringType    string
	vectorType    string
	names         map[string]bool
	freshSerial   int
	usesError     bool
	optionType    string
	errorType     string
	some, none    string
	root, current *ir.Module
	modules       map[*ir.Module]string
	aliases       map[ir.Declaration]string
	enumHelpers   map[*ir.Enum]*enumHelpers
	switchLabels  map[*ir.Switch]string
	loopLabels    []string
	usesSwitch    bool
	usesRuntime   bool
	targetLabels  map[string]bool
	usesRaise     bool
	usesRescue    bool
	usesDefer     bool
	usesChecked   bool
	declNames     map[ir.Declaration]string
	blockNames    map[string]string
	runtime       string
	checked       string
	catches       []*catchBoundary
	hoisted       map[*ir.Var]bool
	loopVars      map[*ir.Var]bool
	deferTargets  map[string]bool
	deferStacks   map[string]string
	deferAlias    map[string]string
	captureNames  map[*ir.Var]string
	storageNames  map[*ir.Var]string
	captureOwned  map[*ir.Var]bool
}

func (e *emitter) line(f string, a ...any) {
	if f != "" {
		e.sb.WriteString(strings.Repeat("    ", e.ind))
		fmt.Fprintf(e.sb, f, a...)
	}
	e.sb.WriteByte('\n')
}

// scan detecta el soporte necesario y reserva nombres antes de crear temporales.
func (e *emitter) scan(p *ir.Program) {
	for _, m := range p.Modules {
		for _, imp := range m.Imports {
			e.names[imp.Name] = true
		}
	}
	seen := map[ir.Type]bool{}
	e.enumHelpers = map[*ir.Enum]*enumHelpers{}
	e.switchLabels = map[*ir.Switch]string{}
	if len(p.Enums) > 0 {
		e.usesError = true
	}
	var typ func(ir.Type)
	typ = func(t ir.Type) {
		if t == nil || seen[t] {
			return
		}
		seen[t] = true
		if t == ir.Error {
			e.usesError = true
		}
		switch t := t.(type) {
		case *ir.Optional:
			typ(t.Elem)
		case *ir.Group:
			for _, t := range t.Types {
				typ(t)
			}
		case *ir.Tuple:
			for _, elem := range t.Elems {
				typ(elem)
			}
		case *ir.Array:
			typ(t.Elem)
		case *ir.Struct:
			for _, field := range t.Fields {
				typ(field.Type)
			}
		}
	}
	variable := func(v *ir.Var) {
		if v != nil {
			e.names[v.Name] = true
			typ(v.Type)
		}
	}
	var stmt func(ir.Stmt)
	var expr func(ir.Expr)
	expr = func(x ir.Expr) {
		if x == nil {
			return
		}
		typ(x.Type())
		switch x := x.(type) {
		case *ir.Raise:
			e.usesRuntime = true
			e.usesRaise = true
			expr(x.X)
		case *ir.Checked:
			e.usesRuntime = true
			e.usesChecked = true
			e.usesError = true
			stmt(x.Body)
		case *ir.OptionalField:
			expr(x.X)
		case *ir.MutableTemp:
			expr(x.X)
		case *ir.BlockExpr:
			stmt(x.Body)
		case *ir.GroupValue:
			for _, v := range x.Elems {
				expr(v)
			}
		case *ir.EnumLookup:
			expr(x.X)
		case *ir.EnumData:
			expr(x.X)
		case *ir.Switch:
			e.usesSwitch = true
			if x.Rescue != nil {
				e.usesRuntime = true
				e.usesRescue = true
				e.usesError = true
				variable(x.Rescue.Error)
				stmt(x.Rescue.Body)
			}
			expr(x.Subject)
			for _, b := range x.Branches {
				for _, k := range b.Keys {
					expr(k)
				}
				stmt(b.Body)
			}
		case *ir.ArrayLit:
			for _, elem := range x.Elems {
				expr(elem)
			}
		case *ir.Index:
			e.usesRuntime = true
			expr(x.X)
			expr(x.At)
		case *ir.Len:
			expr(x.X)
		case *ir.Push:
			expr(x.X)
			expr(x.Value)
		case *ir.FieldRef:
			expr(x.X)
		case *ir.StructLit:
			for _, field := range x.Fields {
				expr(field.Value)
			}
		case *ir.VarRef:
			variable(x.Var)
		case *ir.Interp:
			for _, part := range x.Parts {
				expr(part.Expr)
			}
		case *ir.Binary:
			if ir.IsInt(x.T) && !isCmp(x.Op) {
				e.usesRuntime = true
			}
			expr(x.X)
			expr(x.Y)
		case *ir.Unary:
			if x.Op == "-" && ir.IsInt(x.Type()) {
				e.usesRuntime = true
			}
			expr(x.X)
		case *ir.Call:
			expr(x.Receiver)
			for _, arg := range x.Args {
				expr(arg)
			}
		case *ir.Cond:
			expr(x.C)
			expr(x.A)
			expr(x.B)
		case *ir.Clone:
			expr(x.X)
		case *ir.Some:
			expr(x.X)
		case *ir.Unwrap:
			e.usesRuntime = true
			expr(x.X)
		case *ir.OptionalTruth:
			expr(x.X)
		case *ir.HasValue:
			expr(x.X)
		case *ir.ErrorValue:
			expr(x.Msg)
		case *ir.TupleValue:
			for _, elem := range x.Elems {
				expr(elem)
			}
		}
	}
	stmt = func(s ir.Stmt) {
		switch s := s.(type) {
		case *ir.Defer:
			e.usesRuntime = true
			e.usesDefer = true
			e.deferTargets[s.Target] = true
			moved := map[*ir.Var]bool{}
			for _, v := range s.Moves {
				moved[v] = true
			}
			for _, v := range s.Captures {
				variable(v)
				if !moved[v] {
					e.hoisted[v] = true
				}
			}
			stmt(s.Body)
		case *ir.Sequence:
			for _, child := range s.Stmts {
				stmt(child)
			}
		case *ir.Switch:
			expr(s)
		case *ir.Block:
			if s.Rescue != nil {
				e.usesRuntime = true
				e.usesRescue = true
				e.usesError = true
				variable(s.Rescue.Error)
				stmt(s.Rescue.Body)
			}
			for _, child := range s.Stmts {
				stmt(child)
			}
		case *ir.Let:
			variable(s.Var)
			expr(s.Value)
		case *ir.Assign:
			if s.Op != "=" && ir.IsInt(s.Var.Type) {
				e.usesRuntime = true
			}
			variable(s.Var)
			expr(s.Value)
		case *ir.IndexAssign:
			expr(s.Target)
			expr(s.Value)
		case *ir.FieldAssign:
			if s.Op != "=" && ir.IsInt(s.Target.Type()) {
				e.usesRuntime = true
			}
			expr(s.Target)
			expr(s.Value)
		case *ir.Destructure:
			for _, v := range s.Vars {
				variable(v)
			}
			expr(s.Value)
		case *ir.ExprStmt:
			expr(s.X)
		case *ir.Return:
			if s.Label != "" {
				e.targetLabels[s.Label] = true
			}
			expr(s.Value)
		case *ir.If:
			expr(s.Cond)
			stmt(s.Then)
			if s.Else != nil {
				stmt(s.Else)
			}
		case *ir.Loop:
			e.loopVars[s.Var] = true
			if s.Key != nil {
				e.loopVars[s.Key] = true
			}
			e.names[s.Label] = true
			variable(s.Var)
			variable(s.Key)
			expr(s.Iter)
			expr(s.Cond)
			expr(s.Lo)
			expr(s.Hi)
			stmt(s.Body)
		case *ir.Break:
			if s.Label != "" {
				e.targetLabels[s.Label] = true
			}
		case *ir.Continue:
			if s.Label != "" {
				e.targetLabels[s.Label] = true
			}
		case *ir.Print:
			expr(s.Arg)
		}
	}
	for _, en := range p.Enums {
		e.names[en.Name] = true
		typ(en.ValueType)
		for _, ec := range en.Cases {
			e.names[ec.Name] = true
			expr(ec.Value)
		}
	}
	for _, st := range p.Structs {
		e.names[st.Name] = true
		typ(st)
	}
	for _, f := range p.Funcs {
		e.names[f.Name] = true
		variable(f.Receiver)
		typ(f.Ret)
		for _, param := range f.Params {
			variable(param)
		}
		stmt(f.Body)
	}
}

func (e *emitter) fresh(prefix ...string) string {
	kind := "tmp"
	if len(prefix) > 0 {
		kind = prefix[0]
	}
	for {
		name := fmt.Sprintf("__zr_%s_%d", kind, e.freshSerial)
		e.freshSerial++
		if !e.names[name] {
			e.names[name] = true
			return name
		}
	}
}

// ---- tipos y nombres ----

func (e *emitter) rustType(t ir.Type, param bool) string {
	if t == ir.Void || t == ir.Never {
		return "()"
	}
	if a, ok := t.(*ir.Array); ok {
		if param {
			return "&[" + e.rustType(a.Elem, false) + "]"
		}
		return e.vectorType + "<" + e.rustType(a.Elem, false) + ">"
	}
	if t == ir.String {
		if param {
			return "&str" // parámetro sin marca = préstamo = vista
		}
		return e.stringType
	}
	if en, ok := t.(*ir.Enum); ok {
		return e.declarationName(en)
	}
	if st, ok := t.(*ir.Struct); ok {
		if param {
			return "&" + e.declarationName(st)
		}
		return e.declarationName(st)
	}
	if param && !ir.IsCopy(t) {
		return "&" + e.rustType(t, false)
	}
	switch t := t.(type) {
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
	if t == ir.Error {
		return e.errorName()
	}
	return t.String()
}

func (e *emitter) paramType(v *ir.Var) string {
	if ir.IsOwned(v.Type) || v.Type.Kind() == ir.KStruct {
		switch v.Mode {
		case "*":
			return e.rustType(v.Type, false)
		case "&":
			return "&mut " + e.rustType(v.Type, false)
		}
	}
	return e.rustType(v.Type, true)
}

func (e *emitter) varName(v *ir.Var) string {
	if name, ok := e.captureNames[v]; ok {
		return name
	}
	if n := e.storageNames[v]; n != "" {
		return n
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

// ---- funciones y statements ----

func (e *emitter) fn(f *ir.Func) {
	e.receiver = f.Receiver
	defer func() { e.receiver = nil }()
	var params []string
	if f.Receiver != nil {
		switch {
		case f.Receiver.Type.Kind() == ir.KEnum:
			if e.hoisted[f.Receiver] {
				params = append(params, "mut self")
			} else {
				params = append(params, "self")
			}
		case f.Receiver.Mode == "&":
			params = append(params, "&mut self")
		case f.Receiver.Mode == "*":
			mut := ""
			if f.Receiver.Reassigned || e.hoisted[f.Receiver] {
				mut = "mut "
			}
			params = append(params, mut+"self")
		default:
			params = append(params, "&self")
		}
	}
	for _, p := range f.Params {
		mut := ""
		if p.Mode == "*" && (p.Reassigned || e.hoisted[p]) {
			mut = "mut "
		}
		params = append(params, fmt.Sprintf("%s%s: %s", mut, ident(p.Name), e.paramType(p)))
	}
	ret := ""
	if f.Ret != ir.Void {
		ret = " -> " + e.rustType(f.Ret, false)
	}
	name := e.symbolName(f)
	if f.Owner != nil {
		name = ident(f.Name)
	}
	if f.Name == "main" && f.Owner == nil && f.Module == e.root && e.usesRuntime {
		e.line("fn main() { zr_rt::run(zr_main) }")
		e.line("")
		name = "zr_main"
	}
	e.line("%sfn %s(%s)%s {", visibility(f.Vis), name, strings.Join(params, ", "), ret)
	if e.usesChecked {
		e.ind++
		e.line("let %s = crate::zr_rt::Origin::enter(None);", e.fresh("origin"))
		e.ind--
	}
	e.stmts(f.Body)
	e.line("}")
}

func (e *emitter) stmts(b *ir.Block) {
	e.ind++
	e.rescueValue(b, ir.Void, "")
	e.ind--
}

func (e *emitter) stmt(s ir.Stmt) {
	switch s := s.(type) {
	case *ir.Sequence:
		for _, s := range s.Stmts {
			e.stmt(s)
		}
	case *ir.Switch:
		e.emitSwitch(s)
	case *ir.Defer:
		e.emitDefer(s)
	case *ir.Let:
		if e.hoisted[s.Var] {
			e.line("%s = %s;", e.varName(s.Var), e.expr(s.Value, owned))
			return
		}
		mut := ""
		if s.Var.Reassigned {
			mut = "mut "
		}
		e.line("let %s%s: %s = %s;", mut, ident(s.Var.Name), e.rustType(s.Var.Type, false), e.expr(s.Value, owned))
	case *ir.Assign:
		e.compound(e.varName(s.Var), s.Var.Type, s.Op, s.Value)
	case *ir.Destructure:
		e.destructure(s)
	case *ir.IndexAssign:
		e.indexedAssign(s.Target, s.Op, s.Value)
	case *ir.FieldAssign:
		if indexedPlace(s.Target) {
			e.indexedAssign(s.Target, s.Op, s.Value)
			return
		}
		c := owned
		if s.Op == "+=" && s.Target.Type() == ir.String {
			c = view
		}
		e.line("%s %s %s;", e.place(s.Target), s.Op, e.expr(s.Value, c))
	case *ir.ExprStmt:
		e.line("%s;", e.expr(s.X, natural))
	case *ir.Return:
		e.exit("return", s.Label, s.Value)
	case *ir.If:
		e.ifChain(s, "")
	case *ir.Loop:
		if e.deferTargets[s.Label] && s.Label != "" {
			e.line("{")
			e.ind++
			name := e.fresh()
			e.deferStacks[s.Label] = name
			e.line("let mut %s = crate::%s::Defers(::std::vec::Vec::new());", name, e.runtime)
			defer func() { e.ind--; e.line("}") }()
		}
		lbl := ""
		loopLabel := s.Label
		if loopLabel == "" && (e.usesSwitch || e.usesRescue || e.usesChecked) {
			loopLabel = e.fresh("blk")
		}
		if loopLabel != "" {
			lbl = e.label(loopLabel) + ": "
		}
		done := e.localLabel(loopLabel)
		defer done()
		e.loopLabels = append(e.loopLabels, loopLabel)
		defer func() { e.loopLabels = e.loopLabels[:len(e.loopLabels)-1] }()
		switch s.Kind {
		case ir.LoopInfinite:
			e.line("%sloop {", lbl)
		case ir.LoopWhile:
			e.line("%swhile %s {", lbl, e.expr(s.Cond, natural))
		case ir.LoopArray:
			if s.Key == nil {
				e.line("%sfor %s in (%s).iter() {", lbl, ident(s.Var.Name), e.expr(s.Iter, view))
			} else {
				e.line("%sfor (%s, %s) in (%s).iter().enumerate() {", lbl, ident(s.Key.Name), ident(s.Var.Name), e.expr(s.Iter, view))
			}
		case ir.LoopRange:
			op := ".."
			if s.Incl {
				op = "..="
			}
			e.line("%sfor %s in %s%s%s {", lbl, ident(s.Var.Name), e.operand(s.Lo, 1, false), op, e.operand(s.Hi, 1, true))
		}
		if s.Kind == ir.LoopArray && s.Key != nil && s.Key.Name != "_" {
			e.ind++
			e.line("let %s: i32 = %s as i32;", ident(s.Key.Name), ident(s.Key.Name))
			e.ind--
		}
		e.stmts(s.Body)
		e.line("}")
	case *ir.Break:
		e.branch("break", s.Label)
	case *ir.Continue:
		e.branch("continue", s.Label)
	case *ir.Print:
		e.print(s)
	case *ir.Block:
		e.line("{")
		e.stmts(s)
		e.line("}")
	default:
		panic(fmt.Sprintf("stmt %T", s))
	}
}

func (e *emitter) destructure(s *ir.Destructure) {
	if s.Declare {
		hoist := false
		for _, v := range s.Vars {
			hoist = hoist || e.hoisted[v]
		}
		if hoist {
			var temps []string
			for range s.Vars {
				temps = append(temps, e.fresh())
			}
			e.line("let (%s) = %s;", tupleItems(temps), e.expr(s.Value, owned))
			for i, v := range s.Vars {
				if v.Name == "_" {
					continue
				}
				if e.hoisted[v] {
					e.line("%s = %s;", e.varName(v), temps[i])
				} else {
					mut := ""
					if v.Reassigned {
						mut = "mut "
					}
					e.line("let %s%s = %s;", mut, ident(v.Name), temps[i])
				}
			}
			return
		}
	}

	var names []string
	for _, v := range s.Vars {
		name := e.varName(v)
		if s.Declare && v.Reassigned && v.Name != "_" {
			name = "mut " + name
		}
		names = append(names, name)
	}
	if s.Declare {
		e.line("let (%s) = %s;", tupleItems(names), e.expr(s.Value, owned))
		return
	}
	var types []ir.Type
	switch t := s.Value.Type().(type) {
	case *ir.Tuple:
		types = t.Elems
	case *ir.Group:
		types = t.Types
	}
	promote := false
	for i, v := range s.Vars {
		if v.Name != "_" && v.Type != types[i] {
			promote = true
		}
	}
	if !promote {
		e.line("(%s) = %s;", tupleItems(names), e.expr(s.Value, owned))
		return
	}
	var temps []string
	for _, v := range s.Vars {
		if v.Name == "_" {
			temps = append(temps, "_")
		} else {
			temps = append(temps, e.fresh())
		}
	}
	e.line("let (%s) = %s;", tupleItems(temps), e.expr(s.Value, owned))
	for i, v := range s.Vars {
		if v.Name == "_" {
			continue
		}
		value := temps[i]
		if v.Type != types[i] {
			value = e.some + "(" + value + ")"
		}
		e.line("%s = %s;", e.varName(v), value)
	}
}

func (e *emitter) branch(word, l string) {
	if l == "" && len(e.loopLabels) > 0 {
		l = e.loopLabels[len(e.loopLabels)-1]
	}
	if l == "" {
		e.line("%s;", word)
		return
	}
	e.exitCode(word, l, "()", ir.Void)
}

func (e *emitter) ifChain(s *ir.If, prefix string) {
	e.line("%sif %s {", prefix, e.expr(s.Cond, natural))
	e.stmts(s.Then)
	switch els := s.Else.(type) {
	case nil:
		e.line("}")
	case *ir.If:
		e.ifChain(els, "} else ")
	case *ir.Block:
		e.line("} else {")
		e.stmts(els)
		e.line("}")
	}
}

func (e *emitter) print(s *ir.Print) {
	mac := "print"
	if s.Stderr {
		mac = "eprint"
	}
	if s.Newline {
		mac += "ln"
	}
	switch a := s.Arg.(type) {
	case nil:
		e.line("%s!();", mac)
	case *ir.Str:
		e.line("%s!(\"%s\");", mac, fmtLit(a.Value))
	case *ir.Interp:
		f, args := e.format(a)
		e.line("%s!(%s);", mac, strings.Join(append([]string{f}, args...), ", "))
	default:
		e.line("%s!(\"{}\", %s);", mac, e.printable(a))
	}
}

func (e *emitter) format(in *ir.Interp) (string, []string) {
	var f strings.Builder
	var args []string
	f.WriteByte('"')
	for _, p := range in.Parts {
		if p.Expr == nil {
			f.WriteString(fmtLit(p.Lit))
			continue
		}
		f.WriteString("{}")
		args = append(args, e.printable(p.Expr))
	}
	f.WriteByte('"')
	return f.String(), args
}

func (e *emitter) printable(x ir.Expr) string {
	code := e.expr(x, natural)
	if _, ok := x.Type().(*ir.Optional); ok {
		return "(" + code + ").as_ref().map(|v| v.to_string()).unwrap_or_else(|| " + e.stringType + "::from(\"nil\"))"
	}
	return code
}

// ---- expresiones ----

// ctx: qué forma de string pide quien usa la expresión.
type ctx int

const (
	natural ctx = iota // lo que salga (println!, comparaciones ==)
	owned              // String (guardar, devolver)
	view               // &str (pasar a un parámetro)
	asStr              // &str para comparar con < >
)

// adapt convierte un String recién creado al ctx pedido.
func adapt(code string, c ctx, atomic bool) string {
	switch c {
	case view:
		return "&" + code
	case asStr:
		if !atomic {
			code = "(" + code + ")"
		}
		return code + ".as_str()"
	}
	return code
}

func prec(op string) int {
	switch op {
	case "*", "/", "%":
		return 6
	case "+", "-":
		return 5
	case "==", "!=", "<", "<=", ">", ">=":
		return 4
	case "&&":
		return 3
	case "||":
		return 2
	}
	return 0
}

func isCmp(op string) bool { return prec(op) == 4 }

// operand emite un hijo de un operador binario de precedencia p, con paréntesis si hace falta.
func (e *emitter) operand(x ir.Expr, p int, right bool) string {
	code := e.expr(x, natural)
	switch x := x.(type) {
	case *ir.Binary:
		if x.T == ir.String && x.Op == "+" {
			return code // format!(…) es atómico
		}
		cp := prec(x.Op)
		if cp < p || (right && cp == p) || (isCmp(x.Op) && p == 4) {
			return "(" + code + ")"
		}
	case *ir.Cond:
		return "(" + code + ")"
	}
	return code
}

func (e *emitter) expr(x ir.Expr, c ctx) string {
	x = e.captureExpr(x)
	switch x := x.(type) {
	case *ir.Raise:
		origin := "None"
		if e.checked != "" {
			origin = "Some(" + e.checked + ")"
		}
		code := "crate::" + e.runtime + "::fail(&(" + e.expr(x.X, natural) + ").to_string(), " + origin + ")"
		return code
	case *ir.Checked:
		return e.checkedValue(x, c)
	case *ir.OptionalField:
		return e.optionalField(x, c)
	case *ir.BlockExpr:
		code := e.buffered(func() { e.line("{"); e.ind++; e.rescueValue(x.Body, x.T, x.Label); e.ind--; e.line("}") })
		return e.valueAdapt(strings.TrimSpace(code), x.T, c)
	case *ir.GroupValue:
		var elems []string
		for _, v := range x.Elems {
			elems = append(elems, e.expr(v, owned))
		}
		return tupleCode(elems)

	case *ir.EnumCase:
		return e.declarationName(x.Enum) + "::" + ident(x.Name)
	case *ir.EnumValues:
		code := e.declarationName(x.Enum) + "::" + e.helpers(x.Enum).values + "()"
		if c == owned {
			return code + ".to_vec()"
		}
		return code
	case *ir.EnumData:
		en := x.X.Type().(*ir.Enum)
		code := e.postfixBase(x.X) + "." + e.helpers(en).data + "()"
		if x.T == ir.String {
			return adapt(code, c, true)
		}
		return code
	case *ir.EnumLookup:
		helper := e.helpers(x.Enum).fromValue
		want := x.Enum.ValueType
		if x.Key {
			helper = e.helpers(x.Enum).fromKey
			want = ir.String
		}
		return e.declarationName(x.Enum) + "::" + helper + "(" + e.argument(x.X, &ir.Var{Type: want}) + ")"
	case *ir.Switch:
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
	case *ir.ArrayLit:
		var elems []string
		for _, el := range x.Elems {
			elems = append(elems, e.expr(el, owned))
		}
		return arrayAdapt("vec!["+strings.Join(elems, ", ")+"]", c)
	case *ir.Index:
		code := e.readPlace(x)
		if x.Type() == ir.String {
			if c == owned {
				return "(" + code + ").clone()"
			}
			return "(" + code + ").as_str()"
		}
		if x.Type().Kind() == ir.KStruct {
			if c == owned && !ir.IsCopy(x.Type()) {
				return "(" + code + ").clone()"
			}
			return code
		}
		if x.Type().Kind() == ir.KArray {
			if c == owned {
				return "(" + code + ").clone()"
			}
			return "&(" + code + ")"
		}
		if ir.IsOwned(x.Type()) {
			if c == owned {
				return "(" + code + ").clone()"
			}
			if c == view {
				return "&(" + code + ")"
			}
		}
		return code
	case *ir.Len:
		return "((" + e.expr(x.X, natural) + ").len() as i32)"
	case *ir.Push:
		// Evaluar el valor antes de tomar el préstamo exclusivo del destino.
		v := e.temp()
		indices, receiver := e.placeCode(x.X)
		return "{ " + indices + "let " + v + " = " + e.expr(x.Value, owned) + "; (" + receiver + ").push(" + v + "); }"
	case *ir.Const:
		return constText(x)
	case *ir.Str:
		if c == owned {
			return e.stringType + "::from(" + quote(x.Value) + ")"
		}
		return quote(x.Value)
	case *ir.Interp:
		f, args := e.format(x)
		return adapt("format!("+strings.Join(append([]string{f}, args...), ", ")+")", c, true)
	case *ir.VarRef:
		name := e.varName(x.Var)
		borrowed := x.Var.Borrowed || x.Var.Param && x.Var.Mode != "*"
		if x.Var.Type.Kind() == ir.KArray {
			if borrowed {
				if c == owned {
					return name + ".to_vec()"
				}
				return name
			}
			return arrayAdapt(name, c)
		}
		if x.Var.Type.Kind() == ir.KStruct {
			if c == owned && borrowed {
				return "(*" + name + ").clone()"
			}
			return name
		}
		if x.Var.Type != ir.String {
			if ir.IsOwned(x.Var.Type) {
				if c == owned && borrowed {
					return "(*" + name + ").clone()"
				}
				if c == view && !borrowed {
					return "&" + name
				}
				return name
			}
			if x.Var.Borrowed {
				return "(*" + name + ")"
			}
			return name
		}
		if x.Var.Borrowed || x.Var.Param && x.Var.Mode == "" {
			if c == owned {
				return name + ".to_string()"
			}
			if x.Var.Borrowed {
				return name + ".as_str()"
			}
			return name
		}
		if x.Var.Param && x.Var.Mode == "&" {
			if c == owned {
				return "(*" + name + ").clone()"
			}
			return name + ".as_str()"
		}
		switch c {
		case view:
			return "&" + name
		case asStr:
			return name + ".as_str()"
		}
		return name
	case *ir.FieldRef:
		code := e.postfixBase(x.X) + "." + ident(x.Field.Name)
		if x.Type() == ir.String {
			return adapt(code, c, true)
		}
		if x.Type().Kind() == ir.KArray {
			return arrayAdapt(code, c)
		}
		if ir.IsOwned(x.Type()) && x.Type().Kind() != ir.KStruct && c == view {
			return "&(" + code + ")"
		}
		return code
	case *ir.StructLit:
		var fields []string
		for _, f := range x.Fields {
			fields = append(fields, ident(f.Field.Name)+": "+e.expr(f.Value, owned))
		}
		return e.declarationName(x.Struct) + " { " + strings.Join(fields, ", ") + " }"
	case *ir.Call:
		var args []string
		for i, a := range x.Args {
			args = append(args, e.argument(a, x.Func.Params[i]))
		}
		callee := ident(x.Func.Name)
		if x.Func.Owner == nil {
			callee = e.declarationName(x.Func)
		}
		if x.Func.Owner != nil {
			if x.Func.Associated {
				callee = e.declarationName(x.Func.Owner.(ir.Declaration)) + "::" + callee
			} else {
				receiver := e.postfixBase(x.Receiver)
				if x.Func.Receiver.Mode == "&" {
					receiver = e.place(x.Receiver)
				}
				if x.Func.Receiver.Mode == "*" {
					receiver = e.expr(x.Receiver, owned)
					if _, ok := x.Receiver.(*ir.VarRef); !ok {
						receiver = "(" + receiver + ")"
					}
				}
				callee = receiver + "." + callee
			}
		}
		code := callee + "(" + strings.Join(args, ", ") + ")"
		if x.Func.Ret == ir.String {
			return adapt(code, c, true)
		}
		if x.Func.Ret.Kind() == ir.KArray {
			return arrayAdapt(code, c)
		}
		if ir.IsOwned(x.Func.Ret) && x.Func.Ret.Kind() != ir.KStruct && c == view {
			return "&" + code
		}
		return code
	case *ir.Binary:
		if x.T == ir.String { // a + b con strings
			return adapt(fmt.Sprintf("format!(\"{}{}\", %s, %s)", e.expr(x.X, natural), e.expr(x.Y, natural)), c, true)
		}
		p := prec(x.Op)
		if isCmp(x.Op) && x.X.Type() == ir.String && x.Op != "==" && x.Op != "!=" {
			return fmt.Sprintf("%s %s %s", e.expr(x.X, asStr), x.Op, e.expr(x.Y, asStr))
		}
		return fmt.Sprintf("%s %s %s", e.operand(x.X, p, false), x.Op, e.operand(x.Y, p, true))
	case *ir.Unary:
		inner := e.expr(x.X, natural)
		switch y := x.X.(type) {
		case *ir.Binary, *ir.Cond, *ir.OptionalTruth:
			inner = "(" + inner + ")"
		case *ir.Const:
			if strings.HasPrefix(y.Text, "-") {
				inner = "(" + inner + ")"
			}
		}
		return x.Op + inner
	case *ir.Cond:
		bc := natural
		if ir.IsOwned(x.Type()) || x.Type().Kind() == ir.KStruct {
			bc = owned
		}
		code := fmt.Sprintf("if %s { %s } else { %s }", e.expr(x.C, natural), e.expr(x.A, bc), e.expr(x.B, bc))
		if x.Type() == ir.String {
			if c == view {
				return "&(" + code + ")"
			}
			return adapt(code, c, false)
		}
		if x.Type().Kind() == ir.KArray {
			return arrayAdapt("("+code+")", c)
		}
		if ir.IsOwned(x.Type()) && c == view {
			return "&(" + code + ")"
		}
		return code
	case *ir.Clone:
		if _, ok := x.X.(*ir.Unwrap); ok && !ir.IsCopy(x.Type()) {
			code := e.copyExpr(x.X)
			if x.Type() == ir.String {
				return adapt(code, c, true)
			}
			if c == view {
				return "&(" + code + ")"
			}
			return code
		}
		if x.Type().Kind() == ir.KArray {
			return arrayAdapt("("+e.expr(x.X, view)+").to_vec()", c)
		}
		if x.Type().Kind() == ir.KStruct {
			code := e.postfixBase(x.X)
			if ref, ok := x.X.(*ir.VarRef); ok && (ref.Var.Borrowed || ref.Var.Param && ref.Var.Mode != "*") {
				code = "(*" + e.varName(ref.Var) + ")"
			}
			return code + ".clone()"
		}
		if x.Type() != ir.String {
			if ir.IsCopy(x.Type()) {
				return e.expr(x.X, c)
			}
			code := e.copyExpr(x.X)
			if c == view {
				return "&(" + code + ")"
			}
			return code
		}
		var code string
		switch y := x.X.(type) {
		case *ir.VarRef:
			if y.Var.Borrowed || y.Var.Param && y.Var.Mode == "" {
				code = e.varName(y.Var) + ".to_string()"
			} else {
				code = e.varName(y.Var) + ".clone()"
			}
		case *ir.FieldRef:
			code = e.expr(y, natural) + ".clone()"
		case *ir.Str:
			code = e.stringType + "::from(" + quote(y.Value) + ")"
		default:
			code = e.expr(x.X, owned) // ya es una copia nueva
		}
		return adapt(code, c, true)
	case *ir.Nil:
		if c == view && !ir.IsCopy(x.Type()) {
			return "&" + e.none
		}
		return e.none
	case *ir.Some:
		payload := e.expr(x.X, owned)
		if c == view && !ir.IsCopy(x.Type()) {
			payload = e.copyExpr(x.X)
		}
		code := e.some + "(" + payload + ")"
		if c == view && !ir.IsCopy(x.Type()) {
			return "&" + code
		}
		return code
	case *ir.OptionalTruth:
		return "(" + e.expr(x.X, natural) + ") == " + e.some + "(true)"
	case *ir.HasValue:
		return "(" + e.expr(x.X, natural) + ").is_some()"
	case *ir.Unwrap:
		code := e.expr(x.X, natural)
		unwrap := ".unwrap()"
		if ir.IsCopy(x.Type()) {
			return "(" + code + ")" + unwrap
		}
		if c == owned {
			return "(" + e.expr(x.X, owned) + ")" + unwrap
		}
		if x.Type() == ir.String {
			return "(" + code + ").as_deref()" + unwrap
		}
		return "(" + code + ").as_ref()" + unwrap
	case *ir.ErrorValue:
		code := e.errorName() + " { msg: (" + e.expr(x.Msg, view) + ").to_string() }"
		if c == view {
			return "&(" + code + ")"
		}
		return code
	case *ir.TupleValue:
		var elems []string
		for _, elem := range x.Elems {
			if c == view {
				elems = append(elems, e.copyExpr(elem))
			} else {
				elems = append(elems, e.expr(elem, owned))
			}
		}
		code := "(" + strings.Join(elems, ", ") + ")"
		if c == view && !ir.IsCopy(x.Type()) {
			return "&" + code
		}
		return code
	}
	panic(fmt.Sprintf("expr %T", x))
}

// postfixBase mantiene juntas las expresiones que reciben un campo o método.
func (e *emitter) postfixBase(x ir.Expr) string {
	code := e.expr(x, natural)
	switch x.(type) {
	case *ir.Cond, *ir.Binary, *ir.Unary, *ir.StructLit:
		return "(" + code + ")"
	}
	return code
}

func (e *emitter) argument(x ir.Expr, p *ir.Var) string {
	x = e.captureExpr(x)
	if temp, ok := x.(*ir.MutableTemp); ok {
		return "&mut (" + e.expr(temp.X, owned) + ")"
	}
	if ir.IsCopy(p.Type) && p.Type.Kind() != ir.KStruct {
		return e.expr(x, natural)
	}
	if p.Mode == "*" {
		return e.expr(x, owned)
	}
	if p.Mode == "" && (p.Type.Kind() == ir.KOptional || p.Type == ir.Error || p.Type.Kind() == ir.KTuple) {
		return e.expr(x, view)
	}
	if (p.Type == ir.String || p.Type.Kind() == ir.KArray) && p.Mode == "" {
		return e.expr(x, view)
	}
	prefix := "&"
	if p.Mode == "&" {
		prefix = "&mut "
	}
	if ref, ok := x.(*ir.VarRef); ok && (ref.Var.Borrowed || ref.Var.Param && ref.Var.Mode != "*") {
		if p.Mode == "" && ref.Var.Mode == "" {
			return e.varName(ref.Var)
		}
		return prefix + "*" + e.varName(ref.Var)
	}
	if _, ok := x.(*ir.Unwrap); ok {
		if p.Mode == "&" {
			return e.place(x)
		}
		if !ir.IsCopy(x.Type()) {
			return e.expr(x, natural)
		}
	}
	if p.Mode == "&" {
		return prefix + e.place(x)
	}
	return prefix + e.postfixBase(x)
}

// copyExpr conserva el origen al construir un valor para una llamada prestada.
func (e *emitter) copyExpr(x ir.Expr) string {
	if ir.IsCopy(x.Type()) {
		return e.expr(x, owned)
	}
	if x.Type() == ir.String {
		return "(" + e.expr(x, view) + ").to_string()"
	}
	if x.Type().Kind() == ir.KArray {
		return "(" + e.expr(x, view) + ").to_vec()"
	}
	switch x := x.(type) {
	case *ir.Some:
		return e.some + "(" + e.copyExpr(x.X) + ")"
	case *ir.GroupValue:
		var elems []string
		for _, elem := range x.Elems {
			elems = append(elems, e.copyExpr(elem))
		}
		return tupleCode(elems)
	case *ir.TupleValue:
		var elems []string
		for _, elem := range x.Elems {
			elems = append(elems, e.copyExpr(elem))
		}
		return "(" + strings.Join(elems, ", ") + ")"
	case *ir.VarRef:
		if x.Var.Borrowed || x.Var.Param && x.Var.Mode != "*" {
			return "(*" + e.varName(x.Var) + ").clone()"
		}
		return "(*(&" + e.varName(x.Var) + ")).clone()"
	case *ir.FieldRef, *ir.Index:
		return "(" + e.readPlace(x) + ").clone()"
	case *ir.Unwrap:
		return "(*(" + e.expr(x, view) + ")).clone()"
	}
	return e.expr(x, owned)
}

func constText(x *ir.Const) string {
	switch {
	case x.T == ir.Bool, x.T == ir.I32, x.T == ir.F64 && !x.FromInt:
		return x.Text
	}
	return x.Text + x.T.String() // 42i64, 1f64, 3.5f32
}

func arrayAdapt(code string, c ctx) string {
	if c == view {
		return "&(" + code + ")"
	}
	return code
}

func (e *emitter) readPlace(x ir.Expr) string { return e.placeMode(x, false) }
func (e *emitter) place(x ir.Expr) string     { return e.placeMode(x, true) }

func (e *emitter) placeMode(x ir.Expr, mutable bool) string {
	switch x := x.(type) {
	case *ir.VarRef:
		return e.varName(x.Var)
	case *ir.Unwrap:
		method := "as_ref"
		if mutable {
			method = "as_mut"
		}
		return "(" + e.expr(x.X, natural) + ")." + method + "().unwrap()"
	case *ir.FieldRef:
		return e.placeMode(x.X, mutable) + "." + ident(x.Field.Name)
	case *ir.Index:
		base := e.placeMode(x.X, mutable)
		index := "(" + e.expr(x.At, natural) + ") as usize"
		return "(" + base + ")[" + index + "]"
	default:
		return e.expr(x, natural)
	}
}

func (e *emitter) temp() string { return e.fresh("tmp") }

func (e *emitter) collectNames(b *ir.Block) {
	for _, s := range b.Stmts {
		switch s := s.(type) {
		case *ir.Let:
			e.names[s.Var.Name] = true
		case *ir.Block:
			e.collectNames(s)
		case *ir.If:
			e.collectNames(s.Then)
			if s.Else != nil {
				e.collectNames(&ir.Block{Stmts: []ir.Stmt{s.Else}})
			}
		case *ir.Loop:
			if s.Var != nil {
				e.names[s.Var.Name] = true
			}
			if s.Key != nil {
				e.names[s.Key.Name] = true
			}
			e.collectNames(s.Body)
		}
	}
}

// stagePlace evalúa los índices de afuera hacia adentro antes del préstamo exclusivo.
func (e *emitter) stagePlace(x ir.Expr) string {
	if f, ok := x.(*ir.FieldRef); ok {
		return e.stagePlace(f.X) + "." + ident(f.Field.Name)
	}
	if index, ok := x.(*ir.Index); ok {
		base := e.stagePlace(index.X)
		idx := e.temp()
		e.line("let %s = (%s) as usize;", idx, e.expr(index.At, natural))
		place := "(" + base + ")[" + idx + "]"
		e.line("let _ = &(%s);", place)
		return place
	}
	return e.place(x)
}

func (e *emitter) placeCode(x ir.Expr) (string, string) {
	if f, ok := x.(*ir.FieldRef); ok {
		code, base := e.placeCode(f.X)
		return code, base + "." + ident(f.Field.Name)
	}
	if index, ok := x.(*ir.Index); ok {
		code, base := e.placeCode(index.X)
		idx := e.temp()
		code += "let " + idx + " = (" + e.expr(index.At, natural) + ") as usize; "
		place := "(" + base + ")[" + idx + "]"
		code += "let _ = &(" + place + "); "
		return code, place
	}
	return "", e.place(x)
}

func indexedPlace(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.Index:
		return true
	case *ir.FieldRef:
		return indexedPlace(x.X)
	}
	return false
}

func (e *emitter) indexedAssign(place ir.Expr, op string, value ir.Expr) {
	e.line("{")
	e.ind++
	v := e.temp()
	var target string
	if op != "=" {
		target = e.stagePlace(place)
	}
	if op == "+=" && place.Type() == ir.String {
		value = &ir.Clone{X: value}
	}
	e.line("let %s = %s;", v, e.expr(value, owned))
	if op == "=" {
		target = e.stagePlace(place)
	}
	if op == "+=" && place.Type() == ir.String {
		v = "&" + v
	}
	e.line("%s %s %s;", target, op, v)
	e.ind--
	e.line("}")
}

func tupleItems(xs []string) string {
	s := strings.Join(xs, ", ")
	if len(xs) == 1 {
		s += ","
	}
	return s
}
func tupleCode(xs []string) string { return "(" + tupleItems(xs) + ")" }
