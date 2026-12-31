package syntax

import (
	"encoding/json"
	"os"
	"regexp"
	"testing"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

func TestVSCodeGrammar(t *testing.T) {
	data, err := os.ReadFile("../../../tools/vscode/syntaxes/zerulean.tmLanguage.json")
	if err != nil {
		t.Fatal(err)
	}
	var grammar struct {
		FileTypes  []string
		Repository map[string]struct {
			Patterns []struct{ Name, Match string }
		}
	}
	if err := json.Unmarshal(data, &grammar); err != nil {
		t.Fatal(err)
	}
	if len(grammar.FileTypes) != 1 || grammar.FileTypes[0] != "zr" {
		t.Error(grammar.FileTypes)
	}
	// Respeta la primera coincidencia, incluso si solo consume un prefijo.
	match := func(section, word string) string {
		for _, rule := range grammar.Repository[section].Patterns {
			re, err := regexp.Compile("^(" + rule.Match + ")")
			if err != nil {
				t.Error(err)
				continue
			}
			if got := re.FindString(word); got != "" {
				if got != word {
					t.Errorf("%s: matched only %q of %q", section, got, word)
				}
				if rule.Name == "" {
					return "capture"
				}
				return rule.Name
			}
		}
		return ""
	}
	for word, k := range keywords {
		if k == VOID {
			continue
		}
		got := match("keywords", word)
		if got == "" || (k == EXPORT) != (got == "invalid.deprecated.zr") {
			t.Errorf("keyword %q: %q", word, got)
		}
	}
	for _, word := range []string{"await", "select", "type", "interface", "explicit"} {
		if match("keywords", word) != "" {
			t.Errorf("unexpected keyword %q", word)
		}
	}
	if match("keywords", "stdp") != "support.variable.zr" {
		t.Error("missing stdp")
	}
	types := []string{"bool", "text", "utf8", "utf16", "utf32", "rune", "void"}
	for name := range numSuffixes {
		types = append(types, name)
		if match("numbers", "1"+name) != "constant.numeric.zr" {
			t.Errorf("missing suffix %s", name)
		}
	}
	for _, name := range types {
		if _, ok := ir.Lookup(name); !ok && keywords[name] != VOID {
			t.Errorf("unknown primitive %s", name)
		}
		if match("types", name) != "support.type.primitive.zr" {
			t.Errorf("missing primitive %s", name)
		}
	}
	for _, p := range puncts {
		switch p.k {
		case LPAREN, RPAREN, LBRACE, RBRACE, LBRACK, RBRACK, COMMA, COLON, DOT, HASH:
			continue
		}
		if match("operators", p.s) == "" {
			t.Errorf("missing operator %q", p.s)
		}
	}
	for _, literal := range []string{"0b101", "0b1_0byte", "0byte", "1byte", "0x1_Fbyte"} {
		if match("numbers", literal) == "" {
			t.Errorf("missing number %s", literal)
		}
	}
	if match("numbers", "1.1i32") != "invalid.illegal.numeric-suffix.zr" {
		t.Error("float with an integer suffix")
	}
	for _, literal := range []string{"0x1__2", "0xF_", "0b1__0", "0b1_"} {
		if match("numbers", literal) != "" {
			t.Errorf("invalid number %s", literal)
		}
	}
}
