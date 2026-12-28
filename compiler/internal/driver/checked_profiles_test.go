package driver

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// Un solo programa por perfil. Un rescue exterior distingue un pánico que
// salió de la llamada de un error devuelto por el propio checked.
func TestCheckedProfiles(t *testing.T) {
	const maxTime = "170141183460469231731687303715884105727i128"
	const minTime = "-170141183460469231731687303715884105728"
	const zero = "división entera por cero"
	const overflow = "overflow entero"
	cases := []struct{ name, typ, body, message, wrapped string }{
		{"add", "i8", "n := 127i8; return n + 1", overflow, "-128"},
		{"subtract", "i8", "n := -128i8; return n - 1", overflow, "127"},
		{"multiply", "i8", "n := 100i8; return n * 2", overflow, "-56"},
		{"shiftLeft", "u8", "n := 8; return 5u8 << n", "corrimiento de 8 bits en un u8", "5"},
		{"shiftRightAssign", "i8", "n := -1i64; x := -5i8; x >>= n; return x", "corrimiento de -1 bits en un i8", "-1"},
		{"negative", "i8", "n := -128i8; return -n", overflow, "-128"},
		{"absolute", "i8", "n := -128i8; return abs(n)", overflow, "-128"},
		{"power", "i8", "n := 100i8; return pow(n, 2)", overflow, ""},
		{"root", "i8", "n := -1i8; return sqrt(n)", "raíz cuadrada de un entero negativo", ""},
		{"bounds", "i8", "lo := 2i8; hi := 0i8; return clamp(1, lo, hi)", "clamp(): el mínimo es mayor que el máximo", ""},
		{"sum", "i32", "n := 0; xs := [2147483647, 1]; for x in xs { n += x }; return n", overflow, "-2147483648"},
		{"field", "i8", "v := Counter { n: -128i8 }; v.n -= 1; return v.n", overflow, "127"},
		{"element", "i8", "xs := [100i8]; xs[0] *= 2; return xs[0]", overflow, "-56"},
		{"index", "i32", "xs := [7]; i := 255u8; return xs[i + 1]", overflow, "7"},
		{"slice", "usize", "xs := [7]; i := 255u8; return xs[0u8..(i + 1)].len()", overflow, "0"},
		{"rangeEnd", "i32", "i := 255u8; for x in 0u8..(i + 1) { return 1 }; return 0", overflow, "0"},
		{"deferred", "i8", "n := 127i8; defer sink(n + 1); return n", overflow, "127"},
		{"divide", "i8", "n := -128i8; return n / -1i8", overflow, ""},
		{"remainder", "i8", "n := -128i8; return n % -1i8", overflow, ""},
		{"divideZero", "i32", "z := 0; return 1 / z", zero, ""},
		{"remainZero", "i32", "z := 0; return 1 % z", zero, ""},
		{"divideAssign", "i32", "z := 0; n := 1; n /= z; return n", zero, ""},
		{"remainAssign", "i32", "z := 0; n := 1; n %= z; return n", zero, ""},
		{"duration", "i128", "n := Time:asNanos(" + maxTime + "); return (n + Time:asNanos(1)).totalNanos()", overflow, minTime},
		{"scale", "i128", "n := " + maxTime + "; return Time:asMicros(n).totalNanos()", overflow, "-1000"},
		{"factor", "i128", "n := Time:asNanos(" + maxTime + "); return (n * 2).totalNanos()", overflow, "-2"},
		{"wide", "i128", "n := 170141183460469231731687303715884105728u128; return Time:asNanos(n).totalNanos()", overflow, minTime},
		{"instant", "bool", "i := Instant:now() + Time:asNanos(1); return i + Time:asNanos(" + maxTime + ") < i", overflow, "true"},
		{"calendar", "bool", "d := DateTime:now(); return d + Time:asNanos(" + maxTime + ") < d", overflow, "true"},
	}
	var source, main strings.Builder
	source.WriteString(`import { Time, Instant, DateTime } from "zr:time"
import { abs, pow, sqrt, clamp } from "zr:math"
struct Counter { n: i8 }
sink(x: i8) {}
interface Measure { value(): i8 }
Counter.value(): i8 => this.n * 2
double(n: i8): i8 => n * 2
absoluteGeneric<T: Integer>(n: T): T => abs(n)

indirect(m: Measure) {
  f := (n: i8): i8 => n * 2
  named := double
  _, methodError := checked({ depth: 1 }) m.value()
  _, arrowError := checked({ depth: 1 }) f(100i8)
  _, namedError := checked({ depth: 1 }) named(100i8)
  _, genericError := checked({ depth: 1 }) absoluteGeneric(-128i8)
  if methodError == nil { raise "overflow perdido en interfaz" }
  if arrowError == nil { raise "overflow perdido en arrow" }
  if namedError == nil { raise "overflow perdido en referencia" }
  if genericError == nil { raise "overflow perdido en abs genérico" }
}
`)
	for _, tc := range cases {
		fmt.Fprintf(&source, "%s(): %s { %s }\n", tc.name, tc.typ, tc.body)
		fmt.Fprintf(&main, `  { v, e := checked { %s }; stdo.line("local {v} {e}") }
  { v, e := checked({ depth: 1 }) %s(); stdo.line("depth {v} {e}") }
  { v, e := checked %s(); stdo.line("call {v} {e}") } rescue(e) { stdo.line("call rescue {e}") }
  { stdo.line("plain {%s()}") } rescue(e) { stdo.line("plain rescue {e}") }
`, tc.body, tc.name, tc.name, tc.name)
	}
	source.WriteString("main() {\n  indirect(Counter { n: 100i8 })\n" + main.String() + "}\n")
	if _, err := CompileSource("main.zr", source.String()); err != nil {
		t.Fatal(err)
	}
	runner := mustRunner(t)
	path := filepath.Join(sharedTempDir(t), "main.zr")
	if err := os.WriteFile(path, []byte(source.String()), 0o644); err != nil {
		t.Fatal(err)
	}
	cleanBuilds(t)
	for _, release := range []bool{false, true} {
		t.Run(fmt.Sprintf("release=%t", release), func(t *testing.T) {
			bin, err := Build(path, release)
			if err != nil {
				t.Fatal(err)
			}
			got, err := runner.ExecCmd(nil, nil, bin).CombinedOutput()
			if err != nil {
				t.Fatalf("%v\n%s", err, got)
			}
			lines := strings.Split(strings.TrimSuffix(string(got), "\n"), "\n")
			if len(lines) != 4*len(cases) {
				t.Fatalf("salida inesperada:\n%s", got)
			}
			for i, tc := range cases {
				native := tc.message
				if strings.HasPrefix(tc.name, "shift") {
					// Solo checked conoce la cantidad y el tipo al informar el fallo.
					native = overflow
				}
				want := []string{"local nil " + tc.message, "depth nil " + tc.message, "call rescue " + native, "plain rescue " + native}
				if release && tc.wrapped != "" {
					want[2], want[3] = "call "+tc.wrapped+" nil", "plain "+tc.wrapped
				}
				for j, line := range want {
					if actual := lines[4*i+j]; actual != line {
						t.Errorf("%s: llegó %q, esperaba %q", tc.name, actual, line)
					}
				}
			}
		})
	}
}
