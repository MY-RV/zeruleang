package syntax

// El alias importado permite leer Math:operación como valor fuera del
// brazo central de un ternario, donde los dos puntos lo cerrarían.
func (ps *parser) recordMathNamespace(path Token, names []Token) {
	if path.Kind != STRING || path.Text != "zr:math" {
		return
	}
	for i, t := range names {
		if t.Kind != IDENT || t.Text != "Math" || i > 0 && names[i-1].Kind == AS {
			continue
		}
		name := t.Text
		if i+2 < len(names) && names[i+1].Kind == AS && names[i+2].Kind == IDENT {
			name = names[i+2].Text
		}
		if ps.mathNamespaces == nil {
			ps.mathNamespaces = map[string]bool{}
		}
		ps.mathNamespaces[name] = true
	}
}
