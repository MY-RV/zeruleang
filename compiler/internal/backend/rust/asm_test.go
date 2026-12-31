package rust

import (
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/compiler/internal/check"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func TestAsmBridgeDefersStayInTheirArchitecture(t *testing.T) {
	f, errs := syntax.Parse(`import { Asm } from "zr:asm"
main() {
  unsafe({ level: "unstructured" }) {
    match Asm:arch() {
      Arm64 => { defer# { Asm:exec("mov x0, xzr // \{zr_in_0\}", { clobbers: ["x0"] }) } }
      else => {}
    }
  }
}`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	f.Path = "asm-defer.zr"
	p, errs := check.CheckProgram([]*syntax.File{f})
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	out := EmitArtifact(p, f.Path, Options{})
	bridge := out.Bridges["asmbridge"]
	for _, want := range []string{
		"#[cfg(target_arch = \"aarch64\")]\npub fn exec_0()",
		"\"mov x0, xzr // {{zr_in_0}}\"",
		"out(\"x0\") _",
	} {
		if !strings.Contains(bridge, want) {
			t.Fatalf("missing %q in the bridge:\n%s", want, bridge)
		}
	}
	if strings.Count(bridge, "::core::arch::asm!(") != 1 {
		t.Fatalf("assembly was emitted outside the branch target:\n%s", bridge)
	}
	if !strings.Contains(out.Code, "#[cfg(target_arch = \"aarch64\")] let asm_result = ::asmbridge::exec_0();") {
		t.Fatalf("cleanup lost the branch cfg:\n%s", out.Code)
	}
}
