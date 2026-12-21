package ir

import "testing"

func TestExclusiveTypeArgument(t *testing.T) {
	p := &TypeParam{Name: "T"}
	box := &Struct{Name: "Caja", TypeParams: []*TypeParam{p}}
	own := Instantiate(box, []Type{I32})
	lent := Instantiate(box, []Type{ExclusiveOf(I32)})
	if own == lent || lent != Instantiate(box, []Type{ExclusiveOf(I32)}) {
		t.Fatal("Caja<i32> y Caja<&i32> necesitan identidades distintas y estables")
	}

	// La firma puede resolverse antes de que se conozcan los campos.
	box.Fields = []*Field{{Name: "v", Type: p}}
	RefreshInstances()
	field := lent.FieldByName("v")
	if field.Type != ExclusiveOf(I32) || (&FieldRef{Field: field}).Type() != I32 {
		t.Fatalf("se debe proyectar i32 sin borrar & del campo %v", field.Type)
	}
	if !ContainsExclusive(lent) || IsCloneable(lent) || IsCopy(field.Type) || lent.Small {
		t.Fatalf("no se puede copiar el préstamo de %v", lent)
	}
	if ContainsExclusive(own) || !IsCloneable(own) || own.FieldByName("v").Type != I32 {
		t.Fatalf("se alteró la instancia propia %v", own)
	}
}

func TestNestedExclusiveSubstitution(t *testing.T) {
	p := &TypeParam{Name: "T"}
	box := &Struct{Name: "Caja", TypeParams: []*TypeParam{p}, Fields: []*Field{{Name: "v", Type: p}}}
	wrap := func(t Type) *Struct { return Instantiate(box, []Type{t}) }
	want := wrap(wrap(ExclusiveOf(ArrayOf(I32))))
	got := Substitute(wrap(wrap(ExclusiveOf(ArrayOf(p)))), map[*TypeParam]Type{p: I32})
	if got != want || got.String() != "Caja<Caja<&i32[]>>" {
		t.Fatalf("sustitución anidada: llegó %v, se esperaba %v", got, want)
	}
	if Substitute(wrap(wrap(p)), map[*TypeParam]Type{p: ExclusiveOf(ArrayOf(I32))}) != want {
		t.Fatal("se perdió la marca del argumento al sustituir T")
	}
}
