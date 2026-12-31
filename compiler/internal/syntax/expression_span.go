package syntax

import "strings"

// ExprPos de una llamada o índice señala el delimitador. Conservamos también
// el comienzo para poder sugerir la expresión tal como se escribió.
type expressionSpan struct{ start, end Pos }

func (ps *parser) recordSpan(x Expr, start Pos) {
	if ps.spans == nil || ps.p == 0 {
		return
	}
	switch x.(type) {
	case *Call, *Selector, *Index, *DerefExpr, *Ident, *Paren, *AsExpr, *LockExpr, *CheckedExpr:
	default:
		return
	}
	last := ps.toks[ps.p-1]
	end := last.Pos
	end.Col += max(1, len(last.Text))
	ps.spans[x.ExprPos()] = expressionSpan{start, end}
}

func (f *File) ExpressionAt(pos Pos) (Pos, string) {
	if f == nil {
		return pos, ""
	}
	span, ok := f.spans[pos]
	if !ok {
		return pos, ""
	}
	return span.start, span.text(f.source)
}

func (span expressionSpan) text(source string) string {
	offset := func(p Pos) int {
		at := 0
		for line := 1; line < p.Line; line++ {
			n := strings.IndexByte(source[at:], '\n')
			if n < 0 {
				return len(source)
			}
			at += n + 1
		}
		return min(len(source), at+p.Col-1)
	}
	start, end := offset(span.start), offset(span.end)
	if start >= end {
		return ""
	}
	return source[start:end]
}
