package syntax

import "testing"

func TestLabelTokens(t *testing.T) {
	var errs []Error
	tokens := Lex("if#pick return#pick return# defer# for#rows switch#choice checked#math", Pos{1, 1}, &errs)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	labels := []string{"pick", "pick", "", "", "rows", "choice", "math"}
	for i, label := range labels {
		if !tokens[i].HasLabel || tokens[i].Label != label {
			t.Fatalf("token %d: %+v", i, tokens[i])
		}
	}
	if tokens[len(labels)].Kind != EOF {
		t.Fatalf("# debe pertenecer al token: %+v", tokens)
	}
}

func TestInvalidScopeLabels(t *testing.T) {
	for _, src := range []string{"if# true {}", "for# {}", "switch# 1 {}", "break#", "continue#", "checked# {}", "for#123 {}"} {
		var errs []Error
		Lex(src, Pos{1, 1}, &errs)
		if len(errs) == 0 {
			t.Errorf("aceptó etiqueta inválida: %s", src)
		}
	}
}
