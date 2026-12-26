package lsp

import "github.com/my-rv/zeruleang/internal/syntax"

func (x *index) cancelBuiltin() *symbol {
	token := &symbol{
		name: "CancelToken", signature: "CancelToken",
		docs:   "Manija de cancelación de `zr:sync`. Cada `clone` comparte el mismo estado.",
		fields: map[string]*symbol{},
	}
	token.fields["new"] = &symbol{
		name: "new", signature: "CancelToken:new(): CancelToken", ret: token,
		docs: "Crea un token sin cancelar.",
	}
	putMethod(x.native, token, "child", &symbol{
		name: "child", signature: "child(): CancelToken", ret: token,
		docs: "El hijo recibe la cancelación del padre. Cancelar al hijo deja intacto al padre.",
	})
	putMethod(x.native, token, "cancel", &symbol{
		name: "cancel", signature: "cancel()",
		docs: "Avisa a quienes esperan con este token o sus descendientes. Repetir el aviso no tiene efecto.",
	})
	putMethod(x.native, token, "cancelled", &symbol{
		name: "cancelled", signature: "cancelled(): bool", ret: x.primitives["bool"],
		docs: "Indica si el token ya se canceló.",
	})
	return token
}

const waitOptions = "{ timeout: Time, cancel: CancelToken }?"

const waitDocs = "Acepta timeout, cancel o ambos. Si la espera se interrumpe, la tarea sigue y se puede volver a esperar."

func waitOptionUses(fi *fileIndex, call *syntax.Call, fn *symbol) {
	if fn == nil || !fn.waitOptions || len(call.Args) == 0 {
		return
	}
	opts, ok := call.Args[len(call.Args)-1].(*syntax.GroupLit)
	if !ok {
		return
	}
	for _, field := range opts.Fields {
		if field.Name == "cancel" {
			fi.recordName(field.Pos, field.Name, &symbol{
				name: "cancel", signature: "cancel: CancelToken",
				docs: "Presta el token mientras espera. Si el resultado o la condición ya están listos, tienen prioridad.",
			})
		}
	}
}

// Conserva el tipo de la tarea al combinarla o compartirla con iref,
// para que el editor reconozca las opciones de la espera posterior.
func (x *index) taskReceipt(call *syntax.Call, fn, arg *symbol) *symbol {
	sel, ok := call.Fun.(*syntax.Selector)
	if !ok || !sel.Associated || len(call.Args) != 1 {
		return nil
	}
	owner, ok := sel.X.(*syntax.Ident)
	if !ok {
		return nil
	}
	async := x.primitives["Async"]
	switch {
	case owner.Name == "Async":
		switch sel.Name {
		case "all", "allSettled", "any", "race":
			return async
		}
	case call.HandleWord && owner.Name == "IRef" || fn != nil && fn == x.native[x.exports["IRef"]]["new"]:
		if sel.Name == "new" && (arg == async || arg == async.fields["sleep"].ret) {
			return &symbol{name: "IRef<" + arg.name + ">", fields: map[string]*symbol{"v": {name: "v", typ: arg}}}
		}
	}
	return nil
}
