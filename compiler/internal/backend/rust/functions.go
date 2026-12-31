// Módulos, declaraciones y emisión de funciones.
package rust

import (
	"fmt"
	"path/filepath"
	"slices"
	"strings"
	"unicode"

	"github.com/my-rv/zeruleang/compiler/internal/adapter"
	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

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
func (e *plan) moduleNames(ms []*ir.Module) {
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
	for name := range e.reserved.names {
		reserved[ident(name)] = true
	}
	for _, m := range ms[1:] {
		path, err := filepath.Rel(filepath.Dir(e.root.Path), m.Path)
		if strings.HasPrefix(m.Path, "rust:") || strings.HasPrefix(m.Path, "c:") || strings.HasPrefix(m.Path, "zr:") && m.Package != "zr:prelude" {
			path = m.Path
		} else if err != nil {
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
		e.reserved.names[name] = true
		e.modules[m] = name
	}
}

func inlineModule(m *ir.Module) bool {
	if m.Package == "zr:prelude" && len(m.Funcs) == 0 {
		return true
	}
	if strings.HasPrefix(m.Path, "c:") {
		return len(m.Structs) == 0
	}
	if !strings.HasPrefix(m.Path, "rust:") {
		return false
	}
	for _, f := range m.Funcs {
		if _, ok := f.Bridge.(*adapter.Call); !ok {
			return false
		}
	}
	return true
}

func (e *emitter) module(m *ir.Module) {
	e.current = m
	e.aliases = map[ir.Declaration]string{}
	for _, imp := range m.Imports {
		if st, ok := imp.Decl.(*ir.Struct); ok && (ir.IsHandleType(st) || st.RustPath != "" || mathNamespace(st) && !e.usesMathNamespace) {
			continue
		}
		if f, ok := imp.Decl.(*ir.Func); ok {
			if f.IsMathDeclaration() {
				continue
			}
			switch f.Bridge.(type) {
			case *adapter.Call, *adapter.CFunction:
				continue
			}
		}
		if i, ok := imp.Decl.(*ir.Interface); ok && i.ExternOnly {
			continue
		}
		if _, ok := imp.Decl.(*ir.Global); ok {
			continue // Cada acceso usa la ruta de la declaración, incluso con varios alias.
		}
		if _, ok := imp.Decl.(*ir.Constant); ok {
			continue
		}
		if _, ok := imp.Decl.(*ir.GroupDecl); ok {
			continue
		}
		if _, ok := imp.Decl.(*ir.TimeType); ok || imp.Decl == ir.HashMap || imp.Decl == ir.HashSet || imp.Decl == ir.Atomic || imp.Decl == ir.CancelToken {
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
	funcs = slices.DeleteFunc(funcs, (*ir.Func).IsMathDeclaration)
	for _, u := range m.Unions {
		if !mathConstraintUnion(u) {
			e.union(u)
		}
	}
	for _, i := range m.Interfaces {
		if ir.IsMemoryInterface(i) {
			e.line("pub(crate) use ::zrrt::owner::Memory;")
			continue
		}
		if !i.ExternOnly {
			e.trait(i)
		}
	}
	e.emitTypeLists(m)
	for _, g := range m.Globals {
		key := ""
		if e.usesGlobalLocks {
			key = ", ::zrrt::refs::Ref<()>"
		}
		e.line("#[allow(non_upper_case_globals)]")
		e.line("%sstatic %s: ::zrrt::global::Global<%s%s> = ::zrrt::global::Global::__zr_new(|| %s);", visibility(g.Vis), e.symbolName(g), e.rustType(g.Var.Type, false), key, e.expr(g.Value, owned))
	}
	structs := m.Structs
	if mathLibrary(m) && !e.usesMathNamespace {
		structs = slices.DeleteFunc(slices.Clone(structs), mathNamespace)
	}
	e.declarations(structs, m.Enums, funcs)
	e.emitTruthImpls(m)
	e.printImpls(m)
}

func (e *emitter) qualified(d ir.Declaration) string {
	path := "crate::"
	if name := e.modules[d.DeclModule()]; name != "" {
		path += name + "::"
	}
	return path + e.declIdent(d)
}

func (e *emitter) declarationName(d ir.Declaration) string {
	if d.DeclModule() == e.current {
		return e.declIdent(d)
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

func (e *emitter) structAttributes(st *ir.Struct, derive string) {
	if st.Attrs.LayoutC {
		e.line("#[repr(C)]")
	}
	if hash, used := e.comparisons[st]; used && st.Protocols["[==]"] == nil {
		if hash {
			e.line("#[derive(PartialEq, Eq, Hash)]")
		} else {
			e.line("#[derive(PartialEq)]")
		}
	}
	if ir.CloneProtocol(st) == nil && ir.SyncClone(st) && !pointerFields(st) {
		e.line("#[derive(%s)]", derive)
	}
}

func (e *emitter) declarations(structs []*ir.Struct, enums []*ir.Enum, funcs []*ir.Func) {
	for _, st := range structs {
		if ir.IsHandleType(st) {
			continue
		}
		if ir.IsSystemMem(st) {
			e.line("pub(crate) use ::zrrt::System as SystemMem;")
			continue
		}
		if ir.IsArenaMem(st) {
			e.line("pub(crate) use ::zrrt::owner::Arena as ArenaMem;")
			continue
		}
		if st.RustPath != "" {
			continue
		}
		e.line("")
		derive := "Clone"
		if st.Small || st.CopyGeneric {
			derive += ", Copy"
		}
		e.structAttributes(st, derive)
		e.structDeclaration(st)
		if pointerFields(st) && ir.CloneProtocol(st) == nil && ir.SyncClone(st) {
			e.pointerStructClone(st)
		}
		if name := e.cbridge.records[st]; name != "" {
			e.cConversions(st, name)
		}
	}
	for _, en := range enums {
		e.enum(en, funcs)
	}
	for _, st := range structs {
		if st.RustPath != "" {
			continue
		}
		var methods []*ir.Func
		for _, f := range funcs {
			if f.Owner == st && !f.Extension {
				methods = append(methods, f)
			}
		}
		fieldsPresent := e.fieldsPresent[st]
		if len(methods) == 0 && fieldsPresent == "" {
			continue
		}
		e.line("")
		e.inherentImpl(st, st.TypeParams)
		e.ind++
		for i, f := range methods {
			if i > 0 {
				e.line("")
			}
			e.fn(f)
		}
		if fieldsPresent != "" {
			if len(methods) > 0 {
				e.line("")
			}
			e.line("pub(crate) fn %s(&self) -> bool { %s }", fieldsPresent, e.completeFields(st, "self"))
		}
		e.ind--
		e.line("}")
	}
	for _, iface := range e.program.Interfaces {
		for _, owner := range iface.Implementors {
			if ir.IsMemoryInterface(iface) && (ir.IsSystemMem(owner) || ir.IsArenaMem(owner)) {
				continue
			}
			home := iface.Module
			if d, ok := owner.(ir.Declaration); ok {
				home = d.DeclModule()
			}
			if home == e.current {
				e.traitImpl(owner, iface, funcs)
			}
		}
	}
	for _, st := range structs {
		if !ir.IsHandleType(st) {
			e.traitProtocols(st, funcs)
		}
	}
	for _, f := range funcs {
		if f.ConditionalReceiver && !f.Extension {
			e.line("")
			e.inherentImpl(f.Owner, f.ReceiverParams)
			e.ind++
			e.fn(f)
			e.ind--
			e.line("}")
		}
	}
	for _, en := range enums {
		e.traitProtocols(en, funcs)
	}
	for _, f := range funcs {
		if f.Extension {
			e.extension(f)
		}
	}
	for _, f := range funcs {
		switch f.Bridge.(type) {
		case *adapter.Call, *adapter.CFunction:
			continue
		}
		if f.Owner == nil {
			e.line("")
			e.fn(f)
		}
	}
}

// ---- funciones y statements ----

func (e *emitter) fn(f *ir.Func) {
	e.emitFunction(f, "")
	if clone := e.checkedClones[f]; clone != nil {
		e.line("")
		e.emitFunction(clone, clone.Params[len(clone.Params)-1].Name)
	}
}
func (e *emitter) emitFunction(f *ir.Func, checked string) {
	priorReturning := e.returning
	e.returning = f
	defer func() { e.returning = priorReturning }()
	priorChecked, priorDeferred := e.checked, e.deferredOrigin
	e.checked, e.deferredOrigin = checked, ""
	defer func() { e.checked, e.deferredOrigin = priorChecked, priorDeferred }()
	priorAsync := e.async
	e.async = ir.FuncWaits(f)
	defer func() { e.async = priorAsync }()
	e.receiver = f.Receiver
	defer func() { e.receiver = nil }()
	if f.Name == "main" && f.Owner == nil && f.Module == e.root && e.usesRuntime {
		if f.Ret == ir.I32 {
			// El código sale después de cerrar las tareas y el runtime.
			call, run := "zr_main()", "zr_rt::run(|| "
			end := ")"
			if ir.FuncWaits(f) {
				call += ".await"
			}
			if e.usesTasks {
				run, end = "zr_rt::run_tasks(async { ", " })"
			}
			e.line("fn main() {")
			e.line("    static CODE: ::std::sync::atomic::AtomicI32 = ::std::sync::atomic::AtomicI32::new(0);")
			e.line("    %sCODE.store(%s, ::std::sync::atomic::Ordering::Relaxed)%s;", run, call, end)
			e.line("    ::std::process::exit(CODE.load(::std::sync::atomic::Ordering::Relaxed));")
			e.line("}")
		} else if e.usesTasks {
			call := "zr_main();"
			if ir.FuncWaits(f) {
				call = "zr_main().await;"
			}
			e.line("fn main() { zr_rt::run_tasks(async { %s }) }", call)
		} else {
			e.line("fn main() { zr_rt::run(zr_main) }")
		}
		e.line("")
	}
	e.line("%s {", e.fnSignature(f))
	if e.usesCallbackClone {
		e.declareCloneCallbacks(f)
	}
	if e.usesChecked {
		e.ind++
		origin := "crate::zr_rt::arrow_origin()"
		if checked != "" {
			origin = "Some(" + checked + ")"
		}
		originValue := e.fresh("call_origin")
		e.line("let %s = %s;", originValue, origin)
		e.deferredOrigin = originValue
		e.line("let %s = crate::zr_rt::Origin::enter(%s);", e.fresh("origin"), originValue)
		e.ind--
	}
	if f.Bridge != nil {
		e.ind++
		if f.Bridge.Waits() {
			e.line("crate::zr_rt::poll_rust(async move {")
			e.ind++
		}
		e.runtimeLines(f.Bridge.(adapter.Wrapper).RustBody(e.errorName()))
		if f.Bridge.Waits() {
			e.ind--
			e.line("}).await")
		}
		e.ind--
	} else {
		for _, v := range append(append([]*ir.Var{}, f.Params...), f.Receiver) {
			if v != nil && v.DeferredTake {
				name := e.varName(v)
				slot := e.fresh("live")
				if e.storageNames == nil {
					e.storageNames = map[*ir.Var]string{}
				}
				e.storageNames[v] = slot
				defer delete(e.storageNames, v)
				e.line("    let mut %s = crate::zr_rt::Live(::std::option::Option::Some(%s));", slot, name)
			}
		}
		e.stmts(f.Body)
	}
	e.line("}")
}
