package lsp

import "github.com/my-rv/zeruleang/compiler/internal/syntax"

func (x *index) cancelBuiltin() *symbol {
	token := &symbol{
		name: "CancelToken", signature: "CancelToken",
		docs:   "Cancellation handle from `zr:sync`. Each `clone` shares the same state.",
		fields: map[string]*symbol{},
	}
	token.fields["new"] = &symbol{
		name: "new", signature: "CancelToken:new(): CancelToken", ret: token,
		docs: "Creates an uncancelled token.",
	}
	putMethod(x.native, token, "child", &symbol{
		name: "child", signature: "child(): CancelToken", ret: token,
		docs: "Cancelling the parent cancels the child. Cancelling the child leaves the parent unchanged.",
	})
	putMethod(x.native, token, "cancel", &symbol{
		name: "cancel", signature: "cancel()",
		docs: "Notifies waiters using this token or its descendants. Repeated notifications have no effect.",
	})
	putMethod(x.native, token, "cancelled", &symbol{
		name: "cancelled", signature: "cancelled(): bool", ret: x.primitives["bool"],
		docs: "Reports whether the token has been cancelled.",
	})
	return token
}

const waitOptions = "{ timeout: Time, cancel: CancelToken }?"

const waitDocs = "Accepts timeout, cancel, or both. If the wait is interrupted, the task continues and can be waited on again."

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
				docs: "Borrows the token while waiting. A ready result or condition takes priority.",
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
