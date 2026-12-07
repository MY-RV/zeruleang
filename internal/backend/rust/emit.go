// Package rust traduce la IR de zerulean a código Rust.
package rust

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

// Emit genera main.rs a partir de la IR.
func Emit(p *ir.Program, source string) string {
	e := &emitter{names: map[string]bool{}}
	e.scan(p)
	e.line("// Generado por zer desde %s. No editar.", source)
	e.line("#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,")
	e.line("    dead_code, unreachable_code, non_snake_case)]")
	if e.usesError {
		e.line("")
		e.line("#[derive(Clone, Debug)]")
		e.line("struct ZrError { msg: String }")
		e.line("impl std::fmt::Display for ZrError {")
		e.line("    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {")
		e.line("        write!(f, \"{}\", self.msg)")
		e.line("    }")
		e.line("}")
	}
	for _, f := range p.Funcs {
		e.line("")
		e.fn(f)
	}
	return e.sb.String()
}

type emitter struct {
	sb        strings.Builder
	ind       int
	names     map[string]bool
	temp      int
	usesError bool
}

func (e *emitter) line(f string, a ...any) {
	if f != "" {
		e.sb.WriteString(strings.Repeat("    ", e.ind))
		fmt.Fprintf(&e.sb, f, a...)
	}
	e.sb.WriteByte('\n')
}

// scan detecta el soporte necesario y reserva nombres antes de crear temporales.
func (e *emitter) scan(p *ir.Program) {
	seen := map[ir.Type]bool{}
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
	var expr func(ir.Expr)
	expr = func(x ir.Expr) {
		if x == nil {
			return
		}
		typ(x.Type())
		switch x := x.(type) {
		case *ir.VarRef:
			variable(x.Var)
		case *ir.Interp:
			for _, part := range x.Parts {
				expr(part.Expr)
			}
		case *ir.Binary:
			expr(x.X)
			expr(x.Y)
		case *ir.Unary:
			expr(x.X)
		case *ir.Call:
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
	var stmt func(ir.Stmt)
	stmt = func(s ir.Stmt) {
		switch s := s.(type) {
		case *ir.Block:
			for _, child := range s.Stmts {
				stmt(child)
			}
		case *ir.Let:
			variable(s.Var)
			expr(s.Value)
		case *ir.Assign:
			variable(s.Var)
			expr(s.Value)
		case *ir.Destructure:
			for _, v := range s.Vars {
				variable(v)
			}
			expr(s.Value)
		case *ir.ExprStmt:
			expr(s.X)
		case *ir.Return:
			expr(s.Value)
		case *ir.If:
			expr(s.Cond)
			stmt(s.Then)
			if s.Else != nil {
				stmt(s.Else)
			}
		case *ir.Loop:
			variable(s.Var)
			expr(s.Cond)
			expr(s.Lo)
			expr(s.Hi)
			stmt(s.Body)
		case *ir.Print:
			expr(s.Arg)
		}
	}
	for _, f := range p.Funcs {
		e.names[f.Name] = true
		typ(f.Ret)
		for _, param := range f.Params {
			variable(param)
		}
		stmt(f.Body)
	}
}

func (e *emitter) fresh() string {
	for {
		name := fmt.Sprintf("__zr_tuple_%d", e.temp)
		e.temp++
		if !e.names[name] {
			e.names[name] = true
			return name
		}
	}
}

// ---- tipos y nombres ----

func rustType(t ir.Type, param bool) string {
	if t == ir.String {
		if param {
			return "&str" // parámetro sin marca = préstamo = vista
		}
		return "String"
	}
	if param && !ir.IsCopy(t) {
		return "&" + rustType(t, false)
	}
	switch t := t.(type) {
	case *ir.Optional:
		return "Option<" + rustType(t.Elem, false) + ">"
	case *ir.Tuple:
		var elems []string
		for _, elem := range t.Elems {
			elems = append(elems, rustType(elem, false))
		}
		return "(" + strings.Join(elems, ", ") + ")"
	}
	if t == ir.Error {
		return "ZrError"
	}
	return t.String()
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

func label(l string) string { return "'" + l }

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
	var params []string
	for _, p := range f.Params {
		params = append(params, fmt.Sprintf("%s: %s", ident(p.Name), rustType(p.Type, true)))
	}
	ret := ""
	if f.Ret != ir.Void {
		ret = " -> " + rustType(f.Ret, false)
	}
	e.line("fn %s(%s)%s {", ident(f.Name), strings.Join(params, ", "), ret)
	e.stmts(f.Body)
	e.line("}")
}

func (e *emitter) stmts(b *ir.Block) {
	e.ind++
	for _, s := range b.Stmts {
		e.stmt(s)
	}
	e.ind--
}

func (e *emitter) stmt(s ir.Stmt) {
	switch s := s.(type) {
	case *ir.Let:
		mut := ""
		if s.Var.Reassigned {
			mut = "mut "
		}
		e.line("let %s%s: %s = %s;", mut, ident(s.Var.Name), rustType(s.Var.Type, false), e.expr(s.Value, owned))
	case *ir.Assign:
		c := owned
		if s.Op == "+=" && s.Var.Type == ir.String {
			c = view
		}
		e.line("%s %s %s;", ident(s.Var.Name), s.Op, e.expr(s.Value, c))
	case *ir.Destructure:
		e.destructure(s)
	case *ir.ExprStmt:
		e.line("%s;", e.expr(s.X, natural))
	case *ir.Return:
		if s.Value == nil {
			e.line("return;")
		} else {
			e.line("return %s;", e.expr(s.Value, owned))
		}
	case *ir.If:
		e.ifChain(s, "")
	case *ir.Loop:
		lbl := ""
		if s.Label != "" {
			lbl = label(s.Label) + ": "
		}
		switch s.Kind {
		case ir.LoopInfinite:
			e.line("%sloop {", lbl)
		case ir.LoopWhile:
			e.line("%swhile %s {", lbl, e.expr(s.Cond, natural))
		case ir.LoopRange:
			op := ".."
			if s.Incl {
				op = "..="
			}
			e.line("%sfor %s in %s%s%s {", lbl, ident(s.Var.Name), e.operand(s.Lo, 1, false), op, e.operand(s.Hi, 1, true))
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
	var names []string
	for _, v := range s.Vars {
		name := ident(v.Name)
		if s.Declare && v.Reassigned && v.Name != "_" {
			name = "mut " + name
		}
		names = append(names, name)
	}
	if s.Declare {
		e.line("let (%s) = %s;", strings.Join(names, ", "), e.expr(s.Value, owned))
		return
	}
	t := s.Value.Type().(*ir.Tuple)
	promote := false
	for i, v := range s.Vars {
		if v.Name != "_" && v.Type != t.Elems[i] {
			promote = true
		}
	}
	if !promote {
		e.line("(%s) = %s;", strings.Join(names, ", "), e.expr(s.Value, owned))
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
	e.line("let (%s) = %s;", strings.Join(temps, ", "), e.expr(s.Value, owned))
	for i, v := range s.Vars {
		if v.Name == "_" {
			continue
		}
		value := temps[i]
		if v.Type != t.Elems[i] {
			value = "Some(" + value + ")"
		}
		e.line("%s = %s;", ident(v.Name), value)
	}
}

func (e *emitter) branch(word, l string) {
	if l != "" {
		e.line("%s %s;", word, label(l))
	} else {
		e.line("%s;", word)
	}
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
		return "(" + code + ").as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from(\"nil\"))"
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
	switch x := x.(type) {
	case *ir.Const:
		return constText(x)
	case *ir.Str:
		if c == owned {
			return "String::from(" + quote(x.Value) + ")"
		}
		return quote(x.Value)
	case *ir.Interp:
		f, args := e.format(x)
		return adapt("format!("+strings.Join(append([]string{f}, args...), ", ")+")", c, true)
	case *ir.VarRef:
		name := ident(x.Var.Name)
		if x.Var.Type != ir.String {
			if !ir.IsCopy(x.Var.Type) {
				if x.Var.Param && c == owned {
					return "(*" + name + ").clone()"
				}
				if !x.Var.Param && c == view {
					return "&" + name
				}
			}
			return name
		}
		if x.Var.Param { // vista
			if c == owned {
				return name + ".to_string()"
			}
			return name
		}
		switch c {
		case view:
			return "&" + name
		case asStr:
			return name + ".as_str()"
		}
		return name
	case *ir.Call:
		var args []string
		for i, a := range x.Args {
			ac := natural
			if !ir.IsCopy(x.Func.Params[i].Type) {
				ac = view
			}
			args = append(args, e.expr(a, ac))
		}
		code := ident(x.Func.Name) + "(" + strings.Join(args, ", ") + ")"
		if x.Func.Ret == ir.String {
			return adapt(code, c, true)
		}
		if !ir.IsCopy(x.Func.Ret) && c == view {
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
		case *ir.Binary, *ir.Cond:
			inner = "(" + inner + ")"
		case *ir.Const:
			if strings.HasPrefix(y.Text, "-") {
				inner = "(" + inner + ")"
			}
		}
		return x.Op + inner
	case *ir.Cond:
		bc := natural
		if !ir.IsCopy(x.Type()) {
			bc = owned
		}
		code := fmt.Sprintf("if %s { %s } else { %s }", e.expr(x.C, natural), e.expr(x.A, bc), e.expr(x.B, bc))
		if x.Type() == ir.String {
			if c == view {
				return "&(" + code + ")"
			}
			return adapt(code, c, false)
		}
		if !ir.IsCopy(x.Type()) && c == view {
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
			if y.Var.Param {
				code = ident(y.Var.Name) + ".to_string()"
			} else {
				code = ident(y.Var.Name) + ".clone()"
			}
		case *ir.Str:
			code = "String::from(" + quote(y.Value) + ")"
		default:
			code = e.expr(x.X, owned) // ya es una copia nueva
		}
		return adapt(code, c, true)
	case *ir.Nil:
		if c == view && !ir.IsCopy(x.Type()) {
			return "&None"
		}
		return "None"
	case *ir.Some:
		payload := e.expr(x.X, owned)
		if c == view && !ir.IsCopy(x.Type()) {
			payload = e.copyExpr(x.X)
		}
		code := "Some(" + payload + ")"
		if c == view && !ir.IsCopy(x.Type()) {
			return "&" + code
		}
		return code
	case *ir.HasValue:
		return "(" + e.expr(x.X, natural) + ").is_some()"
	case *ir.Unwrap:
		code := e.expr(x.X, natural)
		if ir.IsCopy(x.Type()) {
			return "(" + code + ").unwrap()"
		}
		if c == owned {
			return "(" + e.expr(x.X, owned) + ").unwrap()"
		}
		if x.Type() == ir.String {
			return "(" + code + ").as_deref().unwrap()"
		}
		return "(" + code + ").as_ref().unwrap()"
	case *ir.ErrorValue:
		code := "ZrError { msg: (" + e.expr(x.Msg, view) + ").to_string() }"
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

// copyExpr conserva el origen al construir un valor para una llamada prestada.
func (e *emitter) copyExpr(x ir.Expr) string {
	if ir.IsCopy(x.Type()) {
		return e.expr(x, owned)
	}
	if x.Type() == ir.String {
		return "(" + e.expr(x, view) + ").to_string()"
	}
	switch x := x.(type) {
	case *ir.Some:
		return "Some(" + e.copyExpr(x.X) + ")"
	case *ir.TupleValue:
		var elems []string
		for _, elem := range x.Elems {
			elems = append(elems, e.copyExpr(elem))
		}
		return "(" + strings.Join(elems, ", ") + ")"
	}
	return "(*(" + e.expr(x, view) + ")).clone()"
}

func constText(x *ir.Const) string {
	switch {
	case x.T == ir.Bool, x.T == ir.I32, x.T == ir.F64 && !x.FromInt:
		return x.Text
	}
	return x.Text + x.T.String() // 42i64, 1f64, 3.5f32
}
