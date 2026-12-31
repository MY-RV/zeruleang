package check

import (
	"strings"
	"testing"
)

func TestPreludeAndBaseTypeNamesCannotBeLocalDeclarations(t *testing.T) {
	names := strings.Fields("i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64 bool byte rune utf8 text utf16 utf32")
	for name := range prelude {
		names = append(names, name)
	}
	for _, name := range names {
		t.Run(name, func(t *testing.T) {
			_, errs := checkedSource(t, "main() { "+name+" := 1 }")
			for _, err := range errs {
				if strings.Contains(err.Msg, "is in the prelude") {
					return
				}
			}
			t.Fatalf("reserved name %s accepted as local: %v", name, errs)
		})
	}
}
