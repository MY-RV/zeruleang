package syntax

// Al leer una sentencia ya sabemos que nadie recibe el valor. Solo las
// flechas de estas cabeceras se descartan. Las de una expresión (incluida
// la cabecera de una tarea) conservan su destino, igual que un return escrito.
func flowStatement(s Stmt) Stmt {
	switch x := s.(type) {
	case *IfStmt:
		effectBody(x.Then)
		switch other := x.Else.(type) {
		case *IfStmt:
			flowStatement(other)
		case *Block:
			effectBody(other)
		}
		if x.Rescue != nil {
			effectBody(x.Rescue.Body)
		}
	case *ForStmt:
		effectBody(x.Body)
	}
	return s
}

func effectBody(b *Block) {
	if b.Effect {
		return
	}
	b.Effect = true
	if b.Rescue != nil {
		effectBody(b.Rescue.Body)
	}
	if len(b.Stmts) != 1 {
		return
	}
	if !b.Arrow {
		// Las cabeceras encadenadas comparten el cuerpo de la última.
		flowStatement(b.Stmts[0])
		return
	}
	r, ok := b.Stmts[0].(*ReturnStmt)
	if !ok {
		return
	}
	b.Arrow = false
	value := r.Value
	for {
		p, ok := value.(*Paren)
		if !ok {
			break
		}
		value = p.X
	}
	switch x := value.(type) {
	case *IfExpr:
		b.Stmts[0] = flowStatement(x.If)
	case *ForExpr:
		b.Stmts[0] = flowStatement(x.For)
	default:
		b.Stmts[0] = &ExprStmt{Pos: r.Pos, X: r.Value, Discard: true}
	}
}

// EndsProcess reconoce stdp.exit(n), que no vuelve a quien lo llama.
func EndsProcess(e Expr) bool {
	call, ok := e.(*Call)
	if !ok {
		return false
	}
	sel, ok := call.Fun.(*Selector)
	if !ok || sel.Associated || sel.Name != "exit" {
		return false
	}
	owner, ok := sel.X.(*Ident)
	return ok && owner.Name == "stdp"
}
