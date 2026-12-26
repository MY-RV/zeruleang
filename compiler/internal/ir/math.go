package ir

const MathModule = "zr:math"

// IsMathDeclaration identifica las firmas de la biblioteca que el revisor
// baja directamente a operaciones numéricas.
func (f *Func) IsMathDeclaration() bool {
	if f == nil || f.Module == nil || f.Module.Package != MathModule || f.Module.Path != MathModule+".zr" {
		return false
	}
	_, ok := LookupMathOperation(f.Name)
	return ok && (f.Owner == nil || f.Associated && f.Owner.String() == "Math")
}

// MathOperation describe la firma común al revisor y al editor.
type MathOperation struct {
	Params    []string
	FloatOnly bool
	Predicate bool
	Mixed     bool
}

var mathOperations = map[string]MathOperation{
	"sqrt":       {},
	"round":      {FloatOnly: true},
	"trunc":      {FloatOnly: true},
	"abs":        {},
	"min":        {Params: []string{"b"}, Mixed: true},
	"max":        {Params: []string{"b"}, Mixed: true},
	"cbrt":       {FloatOnly: true},
	"pow":        {Params: []string{"n"}},
	"exp":        {FloatOnly: true},
	"ln":         {FloatOnly: true},
	"log2":       {FloatOnly: true},
	"log10":      {FloatOnly: true},
	"log":        {Params: []string{"base"}, FloatOnly: true},
	"sin":        {FloatOnly: true},
	"cos":        {FloatOnly: true},
	"tan":        {FloatOnly: true},
	"asin":       {FloatOnly: true},
	"acos":       {FloatOnly: true},
	"atan":       {FloatOnly: true},
	"atan2":      {Params: []string{"x"}, FloatOnly: true, Mixed: true},
	"sinh":       {FloatOnly: true},
	"cosh":       {FloatOnly: true},
	"tanh":       {FloatOnly: true},
	"hypot":      {Params: []string{"y"}, FloatOnly: true, Mixed: true},
	"floor":      {FloatOnly: true},
	"ceil":       {FloatOnly: true},
	"sign":       {},
	"clamp":      {Params: []string{"min", "max"}, Mixed: true},
	"toRadians":  {FloatOnly: true},
	"toDegrees":  {FloatOnly: true},
	"isNaN":      {FloatOnly: true, Predicate: true},
	"isInfinite": {FloatOnly: true, Predicate: true},
	"isFinite":   {FloatOnly: true, Predicate: true},
}

func LookupMathOperation(name string) (MathOperation, bool) {
	method, ok := mathOperations[name]
	return method, ok
}

func (f *Func) MayLimitNumberMath() bool {
	return f.IsNumberMethod() && (f.Name == "clamp" ||
		f.Name == "pow" && IsInt(f.Owner) || (f.Name == "sqrt" || f.Name == "abs") && IsSigned(f.Owner))
}

func (m *TypeListMethod) HasNumberMathLimitation() bool {
	if m != nil {
		for _, impl := range m.Implementations {
			if impl.MayLimitNumberMath() {
				return true
			}
		}
	}
	return false
}
