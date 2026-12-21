package ir

func (b *Binary) HandleComparison() bool {
	switch b.Op {
	case "==", "!=", "===":
		return IsHandleType(b.X.Type()) && IsHandleType(b.Y.Type())
	}
	return false
}

// Cada destino conserva una sola expresión, en orden de evaluación.
// En @lugar, Address conserva también el lugar que debe seguir vivo.
// Global identifica la declaración completa, incluso para @alias.campo.
type LockTarget struct {
	Port, Address Expr
	Global        *Global
	Value         *Var
	Write, Frozen bool
	Reentries     map[Expr]bool // usos del token que necesitan el dato sin préstamos
}

func (t *LockTarget) Expr() Expr {
	if t.Port != nil {
		return t.Port
	}
	return t.Address
}

// Para el permiso de .v importa la portilla exacta. Para detectar dos
// escrituras, read y write de la misma manija designan una sola caja.
func (t *LockTarget) SameDestination(other *LockTarget) bool {
	if t.Global != nil || other.Global != nil {
		return t.Global != nil && t.Global == other.Global
	}
	if t.Port != nil && other.Port != nil {
		a, b := PortProjection(t.Port), PortProjection(other.Port)
		if a != nil && b != nil {
			return SameSharedKey(a.X, b.X)
		}
		return SameSharedKey(t.Port, other.Port)
	}
	a, direct := t.Address.(*Address)
	b, also := other.Address.(*Address)
	if direct && also {
		return SameSharedKey(a.X, b.X)
	}
	return t.Address != nil && other.Address != nil && SameSharedKey(t.Address, other.Address)
}

// Es una capacidad opaca del runtime, sin operaciones de puntero crudo.
var LockToken Type = &Basic{KLockToken, "@LockToken"}

func IsLockToken(t Type) bool {
	if o, ok := t.(*Optional); ok {
		t = o.Elem
	}
	return t == LockToken
}

// A diferencia de TaskUntil, la condición se presta para cada intento.
// El plazo se evalúa en la cabecera, antes de tomar los permisos.
type LockUntil struct {
	Condition, Timeout Expr
	Line, Col          int
}

type LockOptions struct {
	Until                    *LockUntil
	Immediate, PoisonedError Expr // booleanos; nil representa false
	Token                    Expr // @LockToken?; nil si no hay permiso de origen
}

func (opts LockOptions) AlwaysImmediate() bool {
	flag, ok := opts.Immediate.(*Const)
	return ok && flag.Text == "true"
}

type Lock struct {
	Options   LockOptions
	Token     *Var
	Targets   []*LockTarget
	Suspend   bool
	Line, Col int
	Body      *Block
	T         Type
	Label     string
	Value     bool
}

func (r *Lock) Type() Type {
	if r.Value {
		return ResultOf(r.T)
	}
	return r.T
}

// SameSharedKey compara las rutas estables de dos lugares.
func SameSharedKey(a, b Expr) bool {
	switch a := a.(type) {
	case *VarRef:
		b, ok := b.(*VarRef)
		return ok && a.Var == b.Var
	case *Unwrap:
		b, ok := b.(*Unwrap)
		return ok && SameSharedKey(a.X, b.X)
	case *Index:
		b, ok := b.(*Index)
		if !ok || !SameSharedKey(a.X, b.X) {
			return false
		}
		// Un índice calculado podría cambiar entre la cabecera y el uso.
		i, left := a.At.(*Const)
		j, right := b.At.(*Const)
		return left && right && i.T == j.T && i.Text == j.Text
	case *FieldRef:
		b, ok := b.(*FieldRef)
		return ok && a.Field == b.Field && SameSharedKey(a.X, b.X)
	}
	return false
}
