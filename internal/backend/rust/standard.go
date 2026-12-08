package rust

import (
	"encoding/json"
	"fmt"

	"github.com/my-rv/zeruleang/internal/ir"
)

// The installed toolchain has no standard-library rustdoc JSON. These declarations
// are the manual fallback of the interop pipeline; final cargo check verifies them.
func StandardLibrary(module string) (*Library, error) {
	if module != "std/str" {
		return nil, fmt.Errorf("todavía no: API de rust:%s; usa rust:std/str para from_utf8", module)
	}
	m := &ir.Module{Path: "rust:" + module}
	slice := &ir.Opaque{Name: "[u8]"}
	fn := &ir.Func{Name: "from_utf8", Module: m, External: true, Vis: "pub", ValueOrError: true,
		Params: []*ir.Var{{Name: "v", Type: slice, Param: true}},
		Ret:    ir.TupleOf(ir.OptionalOf(ir.String), ir.OptionalOf(ir.Error))}
	path := "std::str::from_utf8"
	return &Library{
		Module: &ir.ExternalModule{Declarations: map[string]ir.Declaration{"from_utf8": fn}},
		Names:  map[ir.Declaration]string{fn: path},
		Calls:  map[*ir.Func]*ExternalCall{fn: {Path: path, Params: []json.RawMessage{json.RawMessage(`{"borrowed_ref":{"type":{"slice":{"primitive":"u8"}},"is_mutable":false}}`)}, ResultPair: true, Shape: &boundaryShape{Kind: "Result", Elem: &boundaryShape{Kind: "Owned"}}}},
	}, nil
}
