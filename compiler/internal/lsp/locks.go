package lsp

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func (x *index) lock(fi *fileIndex, n *syntax.LockExpr, e *environment) {
	inner := x.label(fi, n.Pos, n.Label, scope(e))
	x.walkType(fi, n.Type, inner)
	body := scope(inner)
	x.lockTarget(fi, n.X, inner, body)
	if opts, ok := n.Options.(*syntax.GroupLit); ok {
		for _, field := range opts.Fields {
			env := inner
			if field.Name == "entry" {
				env = body
			}
			x.expr(fi, field.Value, env)
		}
	} else {
		x.expr(fi, n.Options, inner)
	}
	if n.Body == nil {
		return
	}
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

func (x *index) lockTarget(fi *fileIndex, target syntax.Expr, outer, body *environment) {
	switch t := target.(type) {
	case *syntax.Paren:
		x.lockTarget(fi, t.X, outer, body)
	case *syntax.TupleExpr:
		for _, elem := range t.Elems {
			x.lockTarget(fi, elem, outer, body)
		}
	case *syntax.LockDestructure:
		x.expr(fi, t.X, outer)
		for _, field := range t.Fields {
			if field.Name.Text != "_" {
				x.lockName(fi, body, field.Name, "?")
			}
		}
	default:
		x.expr(fi, target, outer)
	}
}
