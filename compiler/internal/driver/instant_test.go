package driver

import (
	"os"
	"path/filepath"
	"runtime"
	"strconv"
	"strings"
	"testing"
)

// Instant cuenta desde el arranque de la máquina: la distancia entre DateTime
// e Instant es el momento de ese arranque, el mismo que Linux publica.
func TestInstantCountsFromBoot(t *testing.T) {
	runner := mustRunner(t)
	if runner.Kind == "local" && runtime.GOOS != "linux" {
		t.Skip("the boot time is read from /proc")
	}
	path := filepath.Join(sharedTempDir(t), "main.zr")
	source := `import { Instant, DateTime } from "zr:time"
main() {
  stdo.line((DateTime:now() - Instant:now()).totalMillis())
}
`
	if err := os.WriteFile(path, []byte(source), 0o644); err != nil {
		t.Fatal(err)
	}
	cleanBuilds(t)
	bin, err := Build(path, false)
	if err != nil {
		t.Fatal(err)
	}
	number := func(program string, args ...string) int64 {
		t.Helper()
		out, err := runner.ExecCmd(nil, nil, program, args...).CombinedOutput()
		if err != nil {
			t.Fatalf("%v\n%s", err, out)
		}
		n, err := strconv.ParseInt(strings.TrimSpace(string(out)), 10, 64)
		if err != nil {
			t.Fatal(err)
		}
		return n
	}
	got := number(bin) / 1000
	want := number("/usr/bin/awk", "/^btime/ {print $2}", "/proc/stat")
	if diff := got - want; diff < -2 || diff > 2 {
		t.Errorf("Instant counts from %d; the machine started at %d", got, want)
	}
}
