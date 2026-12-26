package rust

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

type asmTargets uint8

const (
	asmArm asmTargets = 1 << iota
	asmArm64
	asmX86
	asmX64
	asmAll = asmArm | asmArm64 | asmX86 | asmX64
)

const asmUnsupportedArch = "zr:asm no admite la arquitectura del destino"

var asmFamilies = [...]struct {
	mask asmTargets
	name string
	rust string
}{
	{asmArm, "Arm", "arm"},
	{asmArm64, "Arm64", "aarch64"},
	{asmX86, "X86", "x86"},
	{asmX64, "X64", "x86_64"},
}

func (targets asmTargets) cfg() string {
	var conditions []string
	for _, family := range asmFamilies {
		if targets&family.mask != 0 {
			conditions = append(conditions, "target_arch = "+quote(family.rust))
		}
	}
	if len(conditions) == 1 {
		return conditions[0]
	}
	return "any(" + strings.Join(conditions, ", ") + ")"
}

// El destino se conoce antes de que Rust expanda asm!, incluso bajo un nombre fijo.
func asmBranches(x *ir.Switch) map[*ir.SwitchBranch]asmTargets {
	if !ir.IsTargetArch(x.Subject) {
		return nil
	}
	targets := make(map[*ir.SwitchBranch]asmTargets, len(x.Branches))
	remaining := asmAll
	for _, b := range x.Branches {
		for _, key := range b.Keys {
			for _, family := range asmFamilies {
				if key.(*ir.EnumCase).Name == family.name {
					targets[b] |= family.mask
					remaining &^= family.mask
				}
			}
		}
	}
	for _, b := range x.Branches {
		if b.Else {
			targets[b] = remaining
		}
	}
	return targets
}

func (e *emitter) asmSwitch(x *ir.Switch, branches map[*ir.SwitchBranch]asmTargets) {
	e.line("{")
	e.ind++
	if e.asmTargets == asmAll {
		e.line("#[cfg(not(%s))]", asmAll.cfg())
		e.line("::core::compile_error!(%s);", quote(asmUnsupportedArch))
	}
	outer := e.asmTargets
	for _, b := range x.Branches {
		targets := branches[b] & outer
		if targets == 0 {
			continue
		}
		e.line("#[cfg(%s)]", targets.cfg())
		e.line("{")
		e.asmTargets = targets
		e.stmts(b.Body)
		e.asmTargets = outer
		e.line("}")
	}
	e.ind--
	e.line("}")
}

func (e *emitter) asmArch(x *ir.AsmArch) string {
	path := e.declarationName(x.Enum)
	var code strings.Builder
	code.WriteString("({\n")
	for _, family := range asmFamilies {
		fmt.Fprintf(&code, "    #[cfg(%s)] let arch = %s::%s;\n", family.mask.cfg(), path, family.name)
	}
	fmt.Fprintf(&code, "    #[cfg(not(%s))] let arch = { ::core::compile_error!(%s); };\n",
		asmAll.cfg(), quote(asmUnsupportedArch))
	code.WriteString("    arch\n})")
	return code.String()
}

func asmHas(x *ir.AsmHas) string {
	var code strings.Builder
	code.WriteString("({\n")
	var matched asmTargets
	detect := func(targets asmTargets, macro string) {
		fmt.Fprintf(&code, "    #[cfg(%s)] let has = ::std::arch::%s!(%s);\n", targets.cfg(), macro, quote(x.Feature))
		matched |= targets
	}
	if x.Aarch64 {
		detect(asmArm64, "is_aarch64_feature_detected")
	}
	if x.X86 {
		detect(asmX86|asmX64, "is_x86_feature_detected")
	}
	fmt.Fprintf(&code, "    #[cfg(not(%s))] let has = false;\n    has\n})", matched.cfg())
	return code.String()
}

type asmFunction struct {
	node    *ir.AsmExec
	targets asmTargets
	index   int
}

func (e *emitter) asmExec(x *ir.AsmExec, c ctx) string {
	targets := e.asmTargets
	if lexical, ok := e.asmLexicalTargets[x]; ok {
		targets &= lexical
	}
	if targets == 0 {
		code := fmt.Sprintf("({ let asm_result: %s = ::core::unreachable!(); asm_result })", e.rustType(x.T, false))
		return e.valueAdapt(code, x.T, c)
	}
	if e.asmFunctions == nil {
		e.asmFunctions = map[*ir.AsmExec]*asmFunction{}
	}
	f := e.asmFunctions[x]
	if f == nil {
		f = &asmFunction{node: x, index: len(e.asmBridges)}
		e.asmFunctions[x] = f
		e.asmBridges = append(e.asmBridges, f)
	}
	f.targets |= targets
	args := make([]string, len(x.Inputs))
	for i, arg := range x.Inputs {
		value := e.expr(arg, natural)
		if _, ok := arg.Type().(*ir.Pointer); ok {
			value = "(" + value + ").__zr_raw()"
		}
		args[i] = value
	}
	code := fmt.Sprintf("::asmbridge::exec_%d(%s)", f.index, strings.Join(args, ", "))
	if p, ok := x.T.(*ir.Pointer); ok {
		code = "::zrrt::pointer::Ptr::<" + e.rustType(p.Elem, false) + ">::__zr_addr(" + code + ")"
	}
	// Un defer dirigido a un ámbito externo se registra en su rama, aunque
	// el emisor coloque su limpieza fuera de ese bloque.
	if targets != e.asmTargets {
		code = fmt.Sprintf("({ #[cfg(%s)] let asm_result = %s; #[cfg(not(%s))] let asm_result: %s = ::core::unreachable!(); asm_result })",
			targets.cfg(), code, targets.cfg(), e.rustType(x.T, false))
	}
	return e.valueAdapt(code, x.T, c)
}

func (e *emitter) bridges() map[string]string {
	bridges := map[string]string{}
	if e.cbridge.code.Len() != 0 {
		bridges["cbridge"] = e.cbridge.code.String()
	}
	if len(e.asmBridges) == 0 {
		return bridges
	}
	var code strings.Builder
	code.WriteString("// Generado por zer. No editar.\n")
	for _, f := range e.asmBridges {
		if f.targets == asmAll {
			fmt.Fprintf(&code, "#[cfg(not(%s))]\n::core::compile_error!(%s);\n", asmAll.cfg(), quote(asmUnsupportedArch))
			break
		}
	}
	for _, f := range e.asmBridges {
		f.emit(&code)
	}
	bridges["asmbridge"] = code.String()
	return bridges
}

func (f *asmFunction) emit(w *strings.Builder) {
	x := f.node
	var generic, params []string
	typ := func(t ir.Type, name string) string {
		if _, ok := t.(*ir.Pointer); ok {
			generic = append(generic, name)
			return "*mut " + name
		}
		return t.String()
	}
	for i, arg := range x.Inputs {
		params = append(params, fmt.Sprintf("arg%d: %s", i, typ(arg.Type(), fmt.Sprintf("P%d", i))))
	}
	result, resultType := "", ""
	if x.T != ir.Void {
		resultType = typ(x.T, "Out")
		result = " -> " + resultType
	}
	generics := ""
	if len(generic) != 0 {
		generics = "<" + strings.Join(generic, ", ") + ">"
	}
	fmt.Fprintf(w, "\n#[cfg(%s)]\npub fn exec_%d%s(%s)%s {\n", f.targets.cfg(), f.index, generics, strings.Join(params, ", "), result)
	if resultType != "" {
		fmt.Fprintf(w, "    let out: %s;\n", resultType)
	}

	type variant struct {
		body    string
		targets asmTargets
	}
	var variants []variant
	for _, family := range asmFamilies {
		if f.targets&family.mask == 0 {
			continue
		}
		body := asmInstruction(x, family.mask)
		i := 0
		for i < len(variants) && variants[i].body != body {
			i++
		}
		if i == len(variants) {
			variants = append(variants, variant{body: body})
		}
		variants[i].targets |= family.mask
	}
	for _, v := range variants {
		if v.targets != f.targets {
			fmt.Fprintf(w, "    #[cfg(%s)]\n", v.targets.cfg())
		}
		w.WriteString(v.body)
	}
	if resultType != "" {
		w.WriteString("    out\n")
	}
	w.WriteString("}\n")
}

func asmInstruction(x *ir.AsmExec, target asmTargets) string {
	var operands []string
	modifiers := map[string]string{}
	for i, arg := range x.Inputs {
		name := fmt.Sprintf("zr_in_%d", i)
		class, modifier := asmRegister(target, arg.Type())
		modifiers[name] = modifier
		operands = append(operands, fmt.Sprintf("%s = in(%s) arg%d", name, class, i))
	}
	if x.T != ir.Void {
		class, modifier := asmRegister(target, x.T)
		modifiers["zr_out"] = modifier
		operands = append(operands, "zr_out = out("+class+") out")
	}
	for _, reg := range x.Clobbers {
		operands = append(operands, "out("+quote(reg)+") _")
	}
	var code strings.Builder
	code.WriteString("    // SAFETY: el autor del bloque unstructured garantiza el contrato de asm!.\n")
	code.WriteString("    unsafe {\n        ::core::arch::asm!(\n")
	fmt.Fprintf(&code, "            %s,\n", quote(asmTemplate(x.Template, modifiers)))
	for _, op := range operands {
		fmt.Fprintf(&code, "            %s,\n", op)
	}
	code.WriteString("        );\n    }\n")
	return code.String()
}

func asmRegister(target asmTargets, t ir.Type) (class, modifier string) {
	switch target {
	case asmArm:
		switch t {
		case ir.F32:
			return "sreg", ""
		case ir.F64, ir.I64, ir.U64:
			return "dreg", ""
		}
	case asmArm64:
		switch t {
		case ir.F32:
			return "vreg", "s"
		case ir.F64:
			return "vreg", "d"
		case ir.I8, ir.U8, ir.I16, ir.U16, ir.I32, ir.U32:
			return "reg", "w"
		}
	case asmX86, asmX64:
		switch t {
		case ir.F32, ir.F64:
			return "xmm_reg", ""
		case ir.I8, ir.U8:
			return "reg_byte", ""
		case ir.I16, ir.U16:
			return "reg", "x"
		case ir.I32, ir.U32:
			return "reg", "e"
		case ir.I64, ir.U64:
			if target == asmX86 {
				return "xmm_reg", ""
			}
		}
	}
	return "reg", ""
}

// El revisor entrega los literales con llaves dobles y los operandos ya
// renombrados para Rust. Solo las llaves sencillas reciben un modificador.
func asmTemplate(template string, modifiers map[string]string) string {
	var code strings.Builder
	for i := 0; i < len(template); {
		if template[i] != '{' {
			code.WriteByte(template[i])
			i++
			continue
		}
		if i+1 < len(template) && template[i+1] == '{' {
			code.WriteString("{{")
			i += 2
			continue
		}
		size := strings.IndexByte(template[i:], '}') + 1
		if size == 0 {
			code.WriteString(template[i:])
			break
		}
		key := template[i+1 : i+size-1]
		code.WriteString(template[i : i+size-1])
		if modifier := modifiers[key]; modifier != "" {
			code.WriteByte(':')
			code.WriteString(modifier)
		}
		code.WriteByte('}')
		i += size
	}
	return code.String()
}

func (e *scanState) scanAsmExec(x *ir.AsmExec) {
	if e.asmLexicalTargets == nil {
		e.asmLexicalTargets = make(map[*ir.AsmExec]asmTargets)
	}
	e.asmLexicalTargets[x] |= e.asmScope
	for _, arg := range x.Inputs {
		e.scanExpr(arg)
	}
}
