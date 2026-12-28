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

// TimeUnit une los nombres de una unidad. Reader da lo que sobra de la unidad
// siguiente, y Total la cuenta entera.
type TimeUnit struct {
	Constructor string
	Reader      string
	Total       string
	Nanoseconds int64
	Cycle       int64
}

// Un año son 365.2425 días, el promedio exacto del calendario gregoriano, y
// un mes es la doceava parte. Por eso no tienen constructor ni lector aquí:
// están en zr:time/inaccurate.
var TimeUnits = [...]TimeUnit{
	{"asNanos", "nanos", "totalNanos", 1, 1000},
	{"asMicros", "micros", "totalMicros", 1_000, 1000},
	{"asMillis", "millis", "totalMillis", 1_000_000, 1000},
	{"asSeconds", "seconds", "totalSeconds", 1_000_000_000, 60},
	{"asMinutes", "minutes", "totalMinutes", 60_000_000_000, 60},
	{"asHours", "hours", "totalHours", 3_600_000_000_000, 24},
	{"asDays", "", "totalDays", 86_400_000_000_000, 0},
	{"", "", "totalMonths", 2_629_746_000_000_000, 0},
	{"", "", "totalYears", 31_556_952_000_000_000, 0},
}

// TimeCall convierte entre una unidad y el valor opaco, o consulta un reloj.
// X y Unit se omiten para now(). Cycle, si no es cero, deja solo lo que sobra.
type TimeCall struct {
	X     Expr
	Unit  int64
	Cycle int64
	T     Type
}

func (e *TimeCall) Type() Type { return e.T }

// DateCall usa el calendario de un DateTime.
type DateCall struct {
	Name  string
	X     Expr
	Args  []Expr
	Carry bool
	T     Type
}

func (e *DateCall) Type() Type { return e.T }

// DateFields es el orden de los argumentos de DateTime:from.
var DateFields = []string{"year", "month", "day", "hour", "minute", "second", "milli", "micro", "nano"}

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
	WaitOptions
}

func (*TaskUntil) Type() Type { return AsyncOf(Void) }
