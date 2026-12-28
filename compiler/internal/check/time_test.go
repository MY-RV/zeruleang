package check

import "testing"

func TestTimeWaitThroughBorrowedTaskParameters(t *testing.T) {
	file := moduleFile(t, "main.zr", `import { Time } from "zr:time"

poll(task: Async<text>) { _ := task.wait({ timeout: Time:asNanos(0) }) }
doublePoll(task: Async<text>) { poll(task); poll(task) }

main() {
  job := async { return "ok" }
  doublePoll(job)
  _ := job.wait()
}`)
	if _, errs := Check(file); len(errs) != 0 {
		t.Fatal(errs)
	}
}
