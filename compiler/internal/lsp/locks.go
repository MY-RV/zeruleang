package lsp

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func (x *index) lock(fi *fileIndex, n *syntax.LockExpr, e *environment) {
	inner := x.label(fi, n.Pos, n.Label, scope(e))
	x.walkType(fi, n.Type, inner)
	x.expr(fi, n.X, inner)
	x.expr(fi, n.Options, inner)
	if n.Body == nil {
		return
	}
	body := scope(inner)
	if n.Active != nil {
		x.lockName(fi, body, *n.Active, ir.ActiveLock.String())
	}
	if n.As != nil {
		for _, name := range n.As.Names {
			switch name.Text {
			case "token":
				x.lockName(fi, body, name, ir.LockToken.String())
			case "key":
				x.lockName(fi, body, name, ir.LockKey.String())
			case "release":
				x.lockName(fi, body, name, ir.ActiveLock.String())
			}
		}
	}
	x.blockBody(fi, n.Body, body)
	// El rescue pegado queda fuera del alcance de los permisos.
	x.rescue(fi, n.Body.Rescue, inner)
}

func (x *index) lockName(fi *fileIndex, e *environment, name syntax.Token, fallback string) {
	s := fi.declare(name.Pos, name.Text, "")
	s.typ = x.declType(fi, name.Pos, name.Text)
	if s.typ == nil {
		s.typ = &symbol{name: fallback}
	}
	s.signature = name.Text + ": " + symbolType(s.typ)
	e.names[name.Text] = s
}
