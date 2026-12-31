package check

import (
	"maps"
	"reflect"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

type liveViews map[string]bool

type viewLoop struct {
	label       string
	repeat, end liveViews
	outer       *viewLoop
}

// Work backwards through statements. Overwriting a binding ends the lifetime of
// its old value, and checking either branch starts with the same continuation.
func liveBeforeViewBlock(b *syntax.Block, after liveViews, loop *viewLoop) liveViews {
	if b == nil {
		return after
	}
	if b.Rescue != nil {
		after = joinLiveViews(after, liveBeforeViewBlock(b.Rescue.Body, after, loop))
	}
	for i := len(b.Stmts) - 1; i >= 0; i-- {
		after = liveBeforeViewStmt(b.Stmts[i], after, loop)
	}
	return after
}

func liveBeforeViewStmt(s syntax.Stmt, after liveViews, loop *viewLoop) liveViews {
	switch s := s.(type) {
	case *syntax.DeclStmt:
		before := maps.Clone(after)
		forgetView(before, s.Name)
		return joinLiveViews(before, viewReads(s.Value))
	case *syntax.AssignStmt:
		if id, ok := unparen(s.Target).(*syntax.Ident); ok && s.Op == syntax.ASSIGN {
			before := maps.Clone(after)
			forgetView(before, id.Name)
			return joinLiveViews(before, viewReads(s.Value))
		}
	case *syntax.Block:
		return liveBeforeViewBlock(s, after, loop)
	case *syntax.IfStmt:
		if s.Rescue == nil {
			branches := liveBeforeViewBlock(s.Then, after, loop)
			return joinLiveViews(branches, liveBeforeViewStmt(s.Else, after, loop), viewReads(s.Cond))
		}
	case *syntax.ForStmt:
		return joinLiveViews(loopLiveViews(s, after, loop).repeat, viewReads(s.Iter))
	case *syntax.BranchStmt:
		for l := loop; l != nil; l = l.outer {
			if s.Label == "" || s.Label == l.label {
				if s.Tok == syntax.BREAK {
					return l.end
				}
				return l.repeat
			}
		}
	}
	return joinLiveViews(after, viewReads(s))
}

func loopLiveViews(s *syntax.ForStmt, after liveViews, outer *viewLoop) *viewLoop {
	flow := &viewLoop{label: s.Label, repeat: joinLiveViews(after, viewReads(s.Cond)), end: after, outer: outer}
	for {
		next := joinLiveViews(flow.repeat, liveBeforeViewBlock(s.Body, flow.repeat, flow))
		if s.Kind == syntax.ForIn {
			forgetView(next, s.Key.Text)
			bindPattern(s.Value, ir.Invalid, func(n syntax.Token, _ ir.Type) { forgetView(next, n.Text) })
		}
		if maps.Equal(flow.repeat, next) {
			return flow
		}
		flow.repeat = next
	}
}

func forgetView(names liveViews, name string) {
	for n := range names {
		if n == name || strings.HasPrefix(n, name+".") {
			delete(names, n)
		}
	}
}

func joinLiveViews(sets ...liveViews) liveViews {
	out := liveViews{}
	for _, set := range sets {
		maps.Copy(out, set)
	}
	return out
}

func viewReads(node any) liveViews {
	out := liveViews{}
	var add func(reflect.Value)
	add = func(v reflect.Value) {
		if !v.IsValid() {
			return
		}
		switch v.Kind() {
		case reflect.Pointer, reflect.Interface:
			if v.IsNil() {
				return
			}
			switch n := v.Interface().(type) {
			case *syntax.Ident:
				out[n.Name] = true
				return
			case *syntax.Selector:
				if id, ok := unparen(n.X).(*syntax.Ident); ok {
					out[id.Name+"."+n.Name] = true
					return
				}
			case *syntax.TypeExpr:
				return
			}
			add(v.Elem())
		case reflect.Struct:
			for i := 0; i < v.NumField(); i++ {
				add(v.Field(i))
			}
		case reflect.Slice:
			for i := 0; i < v.Len(); i++ {
				add(v.Index(i))
			}
		}
	}
	add(reflect.ValueOf(node))
	return out
}

func (c *checker) viewLive(v *ir.Var) bool {
	if c.liveViewReads == nil || len(c.deferred[v]) > 0 {
		return true
	}
	name := v.Name
	if field := c.viewNames[v]; field != "" {
		name = field
		group, _, _ := strings.Cut(field, ".")
		if c.liveViewReads[group] {
			return true
		}
	}
	for n := range c.liveViewReads {
		if n == name || strings.HasPrefix(n, name+".") {
			return true
		}
	}
	for _, loans := range c.st.arrowLoans {
		for _, l := range loans {
			if l.v == v {
				return true
			}
		}
	}
	return false
}
