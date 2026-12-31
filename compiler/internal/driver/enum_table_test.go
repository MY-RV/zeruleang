package driver

import "testing"

func TestEnumTableArrayCapabilities(t *testing.T) {
	mustRunner(t)
	got := runTaskRuntimeSource(t, "std", `enum Entry {
 nums: i32[]
 A = { nums: [3, 4] }
}
main() {
 stdo.line(Entry.A().nums.cap())
 data := Entry.A()
 data.nums.push(9)
 stdo.line(Entry.A().nums.len())
}`)
	if got != "2\n2\n" {
		t.Fatalf("temporary ownership modified table: %q", got)
	}
}
