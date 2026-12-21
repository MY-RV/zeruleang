package driver

import (
	"path/filepath"
	"testing"
)

func TestLayoutCABI(t *testing.T) {
	runner := mustRunner(t)
	code, err := Compile(filepath.Join(root, "structs", "layout_c.zr"))
	if err != nil {
		t.Fatal(err)
	}

	// Cargo evalúa las aserciones sobre los structs emitidos para Lima (AArch64).
	const assertions = `
use ::std::mem::{align_of, offset_of, size_of};

const _: () = {
    assert!(size_of::<LayoutPair>() == 12);
    assert!(align_of::<LayoutPair>() == 4);
    assert!(offset_of!(LayoutPair, tag) == 0);
    assert!(offset_of!(LayoutPair, value) == 4);
    assert!(offset_of!(LayoutPair, flags) == 8);

    assert!(size_of::<LayoutFrame>() == 20);
    assert!(align_of::<LayoutFrame>() == 4);
    assert!(offset_of!(LayoutFrame, kind) == 0);
    assert!(offset_of!(LayoutFrame, pair) == 4);
    assert!(offset_of!(LayoutFrame, code) == 16);

    assert!(size_of::<LayoutBox<i32>>() == 8);
    assert!(align_of::<LayoutBox<i32>>() == 4);
    assert!(offset_of!(LayoutBox<i32>, tag) == 0);
    assert!(offset_of!(LayoutBox<i32>, value) == 4);
};
`
	const name = "layout_c_abi"
	dir, err := runner.BuildDir(filepath.Join(t.TempDir(), "layout_c.zr"), name)
	if err != nil {
		t.Fatal(err)
	}
	cfg := projectConfig{}
	if err := runner.Apply(map[string]string{
		filepath.Join(dir, "Cargo.toml"):     cfg.manifest(name, manifestNeeds{}),
		filepath.Join(dir, "src", "main.rs"): code + assertions,
	}, nil); err != nil {
		t.Fatal(err)
	}
	if out, err := runner.CargoCmd(dir, nil, "build", "--offline").CombinedOutput(); err != nil {
		t.Fatalf("falló la comprobación del layout de C: %v\n%s", err, out)
	}
}
