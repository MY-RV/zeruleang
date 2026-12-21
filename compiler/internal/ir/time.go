package ir

// TimeType es un valor opaco del módulo zr:time.
type TimeType struct{ name string }

func (*TimeType) Kind() Kind       { return KTime }
func (t *TimeType) String() string { return t.name }

func (t *TimeType) DeclName() string  { return t.name }
func (*TimeType) DeclModule() *Module { return nil }
func (*TimeType) Visibility() string  { return "pub" }

var (
	Time     = &TimeType{name: "Time"}
	Instant  = &TimeType{name: "Instant"}
	DateTime = &TimeType{name: "DateTime"}
)

func IsTime(t Type) bool {
	_, ok := t.(*TimeType)
	return ok
}

func IsMoment(t Type) bool { return t == Instant || t == DateTime }

type TimeUnit struct {
	Constructor string
	Reader      string
	Nanoseconds int64
}

var TimeUnits = [...]TimeUnit{
	{"asNs", "ns", 1},
	{"asUs", "us", 1_000},
	{"asMs", "ms", 1_000_000},
	{"asSeconds", "seconds", 1_000_000_000},
	{"asMinutes", "minutes", 60_000_000_000},
	{"asHours", "hours", 3_600_000_000_000},
	{"asDays", "days", 86_400_000_000_000},
	{"asMonths", "months", 2_629_800_000_000_000},
	{"asYears", "years", 31_557_600_000_000_000},
}

// TimeCall convierte entre una unidad y el valor opaco, o consulta un reloj.
// X y Unit se omiten para now().
type TimeCall struct {
	X    Expr
	Unit int64
	T    Type
}

func (e *TimeCall) Type() Type { return e.T }

type TaskSleep struct {
	Duration Expr
	Thread   bool
}

func (e *TaskSleep) Type() Type {
	if e.Thread {
		return Void
	}
	return AsyncOf(Void)
}

type TaskUntil struct {
	Condition Expr
	Timeout   Expr
}

func (*TaskUntil) Type() Type { return AsyncOf(Void) }
