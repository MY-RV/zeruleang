package check

import (
	"fmt"
	"slices"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

const asmModule = "zr:asm"

type asmModuleState struct {
	arch     *ir.Enum
	usesArch bool
}

func newAsmModule() *asmModuleState {
	module := &ir.Module{Path: asmModule, Package: asmModule}
	arch := &ir.Enum{Module: module, Name: "Asm", Vis: "pub", ValueType: ir.Void}
	for _, name := range []string{"Arm", "Arm64", "X86", "X64"} {
		arch.Cases = append(arch.Cases, &ir.EnumCase{Enum: arch, Name: name})
	}
	module.Enums = []*ir.Enum{arch}
	return &asmModuleState{arch: arch}
}

func (m *asmModuleState) finish(p *ir.Program) {
	if m.usesArch {
		p.Enums = append(p.Enums, m.arch)
		p.Modules = append(p.Modules, m.arch.Module)
		return
	}
	for _, module := range p.Modules {
		module.Imports = slices.DeleteFunc(module.Imports, func(imp ir.Import) bool {
			return imp.Decl == m.arch
		})
	}
}

func (c *checker) useAsmEnum(t ir.Type) {
	if c.asm != nil && ir.ContainsOwned(t, func(t ir.Type) bool { return t == c.asm.arch }) {
		c.asm.usesArch = true
	}
}

func (c *checker) asmOwner(x syntax.Expr) bool {
	if c.asm == nil {
		return false
	}
	if app, ok := unparen(x).(*syntax.TypeApply); ok {
		x = app.X
	}
	id, ok := unparen(x).(*syntax.Ident)
	return ok && c.enums[id.Name] == c.asm.arch
}

func (c *checker) asmHint(sel *syntax.Selector, explicit []*syntax.TypeExpr) ir.Type {
	switch sel.Name {
	case "arch":
		return c.asm.arch
	case "has":
		return ir.Bool
	case "exec":
		switch len(explicit) {
		case 0:
			return ir.Void
		case 1:
			probe := c.typeProbe()
			return probe.resolveType(explicit[0])
		default:
			return ir.Invalid
		}
	}
	return nil
}

func (c *checker) asmCall(call *syntax.Call, sel *syntax.Selector, explicit []*syntax.TypeExpr) ir.Expr {
	if sel.Name != "arch" && sel.Name != "has" && sel.Name != "exec" {
		return nil
	}
	_, applied := unparen(sel.X).(*syntax.TypeApply)
	if applied || len(explicit) > 0 && sel.Name != "exec" {
		c.errf(sel.Pos, "Asm:%s no recibe argumentos de tipo", sel.Name)
		return bad
	}
	switch sel.Name {
	case "arch":
		if len(call.Args) != 0 {
			c.errf(call.Pos, "Asm:arch() no recibe argumentos")
			return bad
		}
		c.useAsmEnum(c.asm.arch)
		return &ir.AsmArch{Enum: c.asm.arch}
	case "has":
		return c.asmHas(call)
	case "exec":
		return c.asmExec(call, explicit)
	}
	return nil
}

func (c *checker) asmExec(call *syntax.Call, explicit []*syntax.TypeExpr) ir.Expr {
	c.requireUnsafe(ir.UnsafeUnstructured, call.Pos, "Asm:exec() solo se llama")
	if len(call.Args) < 1 || len(call.Args) > 2 {
		c.errf(call.Pos, "Asm:exec pide un texto y puede recibir opciones { clobbers: […] }")
		return bad
	}
	lit, ok := unparen(call.Args[0]).(*syntax.StringLit)
	if !ok {
		c.errf(call.Args[0].ExprPos(), "Asm:exec necesita un literal de texto")
		return bad
	}
	if len(explicit) > 1 {
		c.errf(call.Pos, "Asm:exec admite un solo tipo de resultado: usa Asm:exec<T>(…)")
		return bad
	}
	out := &ir.AsmExec{T: ir.Void}
	if len(explicit) == 1 {
		out.T = c.resolveType(explicit[0])
		if out.T != ir.Invalid && !asmType(out.T) {
			c.errf(call.Pos, "el resultado de Asm:exec tiene tipo %s; usa un entero de hasta 64 bits, f32, f64 o @T", out.T)
		}
	}
	var template strings.Builder
	hasOut := false
	operands := map[string]int{}
	for _, part := range lit.Parts {
		if part.Expr == nil {
			asmBraces.WriteString(&template, part.Lit)
			continue
		}
		id, ok := unparen(part.Expr).(*syntax.Ident)
		if !ok {
			c.errf(part.Expr.ExprPos(), "un operando de Asm:exec debe ser el nombre de una variable")
			continue
		}
		if id.Name == "out" {
			hasOut = true
			template.WriteString("{zr_out}")
			continue
		}
		index, seen := operands[id.Name]
		if !seen {
			if c.lookup(id.Name) == nil && (c.constants[id.Name] != nil || c.funcs[id.Name] != nil) {
				c.errf(id.Pos, "un operando de Asm:exec debe ser el nombre de una variable")
				continue
			}
			x := c.expr(id, ir.Invalid)
			if x.Type() != ir.Invalid && !asmType(x.Type()) {
				c.errf(id.Pos, "el operando %s de Asm:exec tiene tipo %s; usa un entero de hasta 64 bits, f32, f64 o @T", id.Name, x.Type())
			}
			index = len(out.Inputs)
			operands[id.Name] = index
			out.Inputs = append(out.Inputs, x)
		}
		fmt.Fprintf(&template, "{zr_in_%d}", index)
	}
	if hasOut && len(explicit) == 0 {
		c.errf(lit.Pos, "{out} en Asm:exec necesita un tipo de resultado <T>")
	}
	if !hasOut && len(explicit) != 0 {
		c.errf(lit.Pos, "Asm:exec<T> necesita {out} en el texto")
	}
	out.Template = template.String()
	if len(call.Args) == 2 {
		out.Clobbers = c.asmClobbers(call.Args[1])
	}
	return out
}

var asmBraces = strings.NewReplacer("{", "{{", "}", "}}")

func asmType(t ir.Type) bool {
	return ir.IsInt(t) && ir.Bits(t) <= 64 || t == ir.F32 || t == ir.F64 || t.Kind() == ir.KPointer
}

func plainAsmText(e syntax.Expr) (string, bool) {
	lit, ok := unparen(e).(*syntax.StringLit)
	if !ok || len(lit.Parts) > 1 || len(lit.Parts) == 1 && lit.Parts[0].Expr != nil {
		return "", false
	}
	if len(lit.Parts) == 0 {
		return "", true
	}
	return lit.Parts[0].Lit, true
}

func (c *checker) asmClobbers(options syntax.Expr) []string {
	space, ok := unparen(options).(*syntax.GroupLit)
	if !ok {
		c.errf(options.ExprPos(), "Asm:exec necesita opciones { clobbers: [\"x0\"] }")
		return nil
	}
	var registers []string
	seen := false
	for _, field := range space.Fields {
		if field.Name != "clobbers" {
			c.errf(field.Pos, "opción desconocida %s en Asm:exec; usa clobbers", field.Name)
			continue
		}
		if seen {
			c.errf(field.Pos, "opción clobbers repetida; déjala una vez")
			continue
		}
		seen = true
		array, ok := unparen(field.Value).(*syntax.ArrayLit)
		if !ok {
			c.errf(field.Pos, "clobbers necesita un arreglo literal de nombres de registros")
			continue
		}
		for _, item := range array.Elems {
			name, ok := plainAsmText(item)
			if !ok || name == "" {
				c.errf(item.ExprPos(), "cada registro de clobbers necesita un literal de texto con su nombre")
				continue
			}
			registers = append(registers, name)
		}
	}
	return registers
}

func (c *checker) asmHas(call *syntax.Call) ir.Expr {
	if len(call.Args) != 1 {
		c.errf(call.Pos, "Asm:has pide el nombre de una característica")
		return bad
	}
	arg := call.Args[0]
	feature, ok := plainAsmText(arg)
	if !ok {
		c.errf(arg.ExprPos(), "Asm:has necesita un literal de texto")
		return bad
	}
	out := &ir.AsmHas{Feature: feature, Aarch64: slices.Contains(aarch64Features, feature), X86: slices.Contains(x86Features, feature)}
	if !out.Aarch64 && !out.X86 {
		c.errf(arg.ExprPos(), "Asm:has no conoce la característica %q", feature)
	}
	return out
}

// Nombres que las macros de detección aceptan en Rust estable. Las entradas
// experimentales y las que stdarch marca sin detección quedan fuera.
// https://doc.rust-lang.org/src/std_detect/detect/arch/aarch64.rs.html
var aarch64Features = strings.Fields(`
	aes asimd bf16 bti crc dit dotprod dpb dpb2 f32mm f64mm fcma fhm flagm fp fp16
	frintts i8mm jsconv lse lse2 mte neon paca pacg pmull rand rcpc rcpc2 rdm sb sha2
	sha3 sm4 ssbs sve sve2 sve2-aes sve2-bitperm sve2-sha3 sve2-sm4 tme
`)

// https://doc.rust-lang.org/src/std_detect/detect/arch/x86.rs.html
var x86Features = strings.Fields(`
	abm adx aes avx avx2 avx512bf16 avx512bitalg avx512bw avx512cd avx512dq avx512er
	avx512f avx512fp16 avx512gfni avx512ifma avx512pf avx512vaes avx512vbmi avx512vbmi2
	avx512vl avx512vnni avx512vp2intersect avx512vpclmulqdq avx512vpopcntdq avxifma
	avxneconvert avxvnni avxvnniint16 avxvnniint8 bmi1 bmi2 cmpxchg16b ermsb f16c fma
	fxsr gfni kl lzcnt mmx movbe pclmulqdq popcnt rdrand rdseed rtm sha sha512 sm3 sm4
	sse sse2 sse3 sse4.1 sse4.2 sse4a ssse3 tbm tsc vaes vpclmulqdq widekl xsave
	xsavec xsaveopt xsaves
`)
