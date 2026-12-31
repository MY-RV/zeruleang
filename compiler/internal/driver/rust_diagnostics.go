package driver

import (
	"bytes"
	"encoding/json"
	"fmt"
	"os"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/backend/rust"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

type rustSpan struct {
	File    string `json:"file_name"`
	Start   int    `json:"byte_start"`
	End     int    `json:"byte_end"`
	Primary bool   `json:"is_primary"`
	Label   string `json:"label"`
}
type rustMessage struct {
	Message, Level, Rendered string
	Code                     *struct{ Code string }
	Spans                    []rustSpan
	Children                 []rustMessage
}

// rustc uses byte offsets in main.rs. In a nested expression the smallest
// enclosing bridge identifies the zerulean call that introduced the obligation.
func rustCallAt(spans []rustSpan, out rust.Emission) *rust.CallSite {
	for _, primary := range []bool{true, false} {
		var best *rust.CallRange
		for _, span := range spans {
			if span.Primary != primary || !(span.File == "src/main.rs" || strings.HasSuffix(span.File, "/src/main.rs")) {
				continue
			}
			for i := range out.CallRanges {
				r := &out.CallRanges[i]
				if r.Start <= span.Start && span.End <= r.End && (best == nil || r.End-r.Start < best.End-best.Start) {
					best = r
				}
			}
		}
		if best != nil {
			return &out.RustCalls[best.Call]
		}
	}
	return nil
}

func rustBuildError(stdout []byte, stderr string, out rust.Emission, cause error) error {
	var errors []syntax.Error
	sources := map[string]string{}
	var unmatched []string
	dec := json.NewDecoder(bytes.NewReader(stdout))
	for dec.More() {
		var m struct {
			Reason  string
			Message rustMessage
		}
		if err := dec.Decode(&m); err != nil {
			break
		}
		if m.Reason != "compiler-message" || m.Message.Level != "error" {
			continue
		}
		site := rustCallAt(m.Message.Spans, out)
		if site == nil {
			for _, detail := range m.Message.Children {
				if site = rustCallAt(detail.Spans, out); site != nil {
					break
				}
			}
		}
		if site == nil {
			msg := strings.TrimSpace(m.Message.Rendered)
			if msg == "" {
				msg = m.Message.Message
			}
			unmatched = append(unmatched, msg)
			continue
		}
		reason := m.Message.Message
		if m.Message.Code != nil {
			switch m.Message.Code.Code {
			case "E0277":
				if bound, ok := strings.CutPrefix(reason, "the trait bound "); ok && strings.HasSuffix(bound, " is not satisfied") {
					reason = "argument does not satisfy " + strings.TrimSuffix(bound, " is not satisfied")
				} else {
					reason = "argument does not satisfy the required Rust trait (" + reason + ")"
				}
			case "E0308":
				reason = "argument types do not match"
				for _, s := range m.Message.Spans {
					if s.Primary && s.Label != "" {
						reason += " (" + s.Label + ")"
						break
					}
				}
			case "E0282", "E0283":
				reason = "Rust needs more information to infer the types for this call (" + reason + ")"
			}
		}
		subject := "these arguments"
		if site.Callback {
			subject = "this function"
		}
		errors = append(errors, syntax.Error{File: site.File, Pos: syntax.Pos{Line: site.Line, Col: site.Col}, Msg: fmt.Sprintf("%s does not accept %s: %s", site.Path, subject, reason)})
		if _, ok := sources[site.File]; !ok {
			data, _ := os.ReadFile(site.File)
			sources[site.File] = string(data)
		}
	}
	if len(errors) > 0 {
		msg := FormatSources(sources, errors)
		if len(unmatched) > 0 {
			msg += strings.Join(unmatched, "\n") + "\n"
		}
		return &Diagnostics{Text: msg}
	}
	if s := strings.TrimSpace(stderr); s != "" {
		unmatched = append(unmatched, s)
	}
	return fmt.Errorf("could not compile the Rust project: %w\n%s", cause, strings.Join(unmatched, "\n"))
}
