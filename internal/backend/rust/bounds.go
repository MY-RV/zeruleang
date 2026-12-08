package rust

import (
	"encoding/json"
	"strings"
)

// BoundaryBound records obligations whose final proof belongs to rustc.
// Recognized conversion families also expose rustdoc's concrete From candidates.
type BoundaryBound struct {
	Trait, Class, Target string
	From                 []string
}
type Conversion struct{ From, To string }

func (im *importer) bounds(raw json.RawMessage) []BoundaryBound {
	var out []BoundaryBound
	for _, entry := range ids(raw) {
		bound := object(object(entry)["trait_bound"])
		if bound == nil {
			continue
		}
		tr := object(bound["trait"])
		name := str(tr["path"])
		if name == "" {
			name = str(tr["name"])
		}
		parts := strings.Split(name, "::")
		base := parts[len(parts)-1]
		class := "deferred"
		switch base {
		case "Into", "From":
			class = "conversion"
		case "AsRef", "Borrow":
			class = "borrow"
		case "Display":
			class = "display"
		case "IntoIterator":
			class = "iterator"
		case "Fn", "FnMut", "FnOnce":
			class = "callable"
		}
		b := BoundaryBound{Trait: name, Class: class}
		args := ids(object(object(tr["args"])["angle_bracketed"])["args"])
		if len(args) > 0 {
			if t := object(args[0])["type"]; t != nil {
				b.Target = im.nativeType(im.typ(t, nil))
			}
		}
		out = append(out, b)
	}
	return out
}
func (im *importer) obligations(raw json.RawMessage, fn *ExternalCall) {
	body := object(raw)
	generic := map[string][]BoundaryBound{}
	for _, p := range ids(object(body["generics"])["params"]) {
		d := object(p)
		t := object(object(d["kind"])["type"])
		if t != nil {
			generic[str(d["name"])] = im.bounds(t["bounds"])
		}
	}
	for _, p := range ids(object(body["generics"])["where_predicates"]) {
		d := object(object(p)["bound_predicate"])
		name := str(object(d["type"])["generic"])
		if name != "" {
			generic[name] = append(generic[name], im.bounds(d["bounds"])...)
		}
	}
	fn.Obligations = map[int][]BoundaryBound{}
	for i, p := range fn.Params {
		t := object(p)
		if ref := object(t["borrowed_ref"]); ref != nil {
			t = object(ref["type"])
		}
		if n := str(t["generic"]); n != "" {
			fn.Obligations[i] = generic[n]
		}
		if bounds := t["impl_trait"]; bounds != nil {
			fn.Obligations[i] = im.bounds(bounds)
		}
	}
}
func (im *importer) conversions() {
	for _, item := range im.doc.Index {
		b := object(item.Inner["impl"])
		tr := object(b["trait"])
		if tr == nil {
			continue
		}
		name := str(tr["path"])
		if name != "From" && !strings.HasSuffix(name, "::From") {
			continue
		}
		args := ids(object(object(tr["args"])["angle_bracketed"])["args"])
		if len(args) == 0 {
			continue
		}
		from := object(args[0])["type"]
		if from == nil {
			continue
		}
		im.lib.Conversions = append(im.lib.Conversions, Conversion{From: im.nativeType(im.typ(from, nil)), To: im.nativeType(im.typ(b["for"], nil))})
	}
	for _, call := range im.lib.Calls {
		for i, bounds := range call.Obligations {
			for n, bound := range bounds {
				if bound.Class != "conversion" {
					continue
				}
				for _, candidate := range im.lib.Conversions {
					if candidate.To == bound.Target {
						bounds[n].From = append(bounds[n].From, candidate.From)
					}
				}
			}
			call.Obligations[i] = bounds
		}
	}
}
