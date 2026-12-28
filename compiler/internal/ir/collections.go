package ir

// Los tipos nativos se reconocen por su declaración, también con un alias.
var (
	HashMap = &Struct{Name: "HashMap", Vis: "pub", TypeParams: []*TypeParam{hashKey("K"), {Name: "V"}}}
	HashSet = &Struct{Name: "HashSet", Vis: "pub", TypeParams: []*TypeParam{hashKey("T")}}
	// Los dos recorridos prestan el mismo mapa. Solo cambia la proyección al recorrer.
	MapKeys   = &Struct{Name: "keys", Vis: "pub", TypeParams: HashMap.TypeParams}
	MapValues = &Struct{Name: "values", Vis: "pub", TypeParams: HashMap.TypeParams}
	Filtered  = &Struct{Name: "filter", Vis: "pub", TypeParams: []*TypeParam{{Name: "T"}}}
)

func hashKey(name string) *TypeParam {
	return &TypeParam{Name: name, Constraints: []Constraint{{Name: "Hashable"}}}
}

func IsCollection(t Type) bool {
	s, ok := t.(*Struct)
	return ok && s != nil && (s == HashMap || s == HashSet || s.Base == HashMap || s.Base == HashSet)
}

// ComparesByParts dice si == mira las partes del valor en lugar de un número,
// un texto o un caso con nombre.
func ComparesByParts(t Type) bool {
	switch t := t.(type) {
	case *Array, *Tuple, *Optional:
		return true
	case *Union:
		return !t.LiteralOnly()
	case *Struct:
		return !IsHandleType(t) && !IsCollectionView(t)
	}
	return false
}

func IsCollectionView(t Type) bool {
	s, ok := t.(*Struct)
	return ok && s != nil && (s.Base == MapKeys || s.Base == MapValues || s.Base == Filtered)
}

func IsFiltered(t Type) bool {
	s, ok := t.(*Struct)
	return ok && s != nil && s.Base == Filtered
}

func CollectionElement(t Type) Type {
	s, ok := t.(*Struct)
	if !ok || s == nil {
		return nil
	}
	switch s.Base {
	case HashMap:
		return TupleOf(s.Args...)
	case HashSet, MapKeys, Filtered:
		return s.Args[0]
	case MapValues:
		return s.Args[1]
	}
	return nil
}

// CollectionMethod comparte la firma entre el revisor y las consultas de tipos.
func CollectionMethod(t Type, name string, associated bool) *Func {
	s, ok := t.(*Struct)
	if !ok || !IsCollection(s) || len(s.Args) == 0 {
		return nil
	}
	fn := &Func{Name: name, Owner: s, Vis: "pub", Ret: Void, Associated: associated}
	if associated {
		if name != "new" {
			return nil
		}
		fn.Ret = s
		return fn
	}
	fn.Receiver = &Var{Name: "this", Type: s, Param: true}
	param := func(n string, t Type, mode string) {
		fn.Params = append(fn.Params, &Var{Name: n, Type: t, Param: true, Mode: mode})
	}
	key, n := s.Args[0], "k"
	if s.Base == HashSet {
		n = "x"
	}
	switch name {
	case "len":
		fn.Ret = Usize
	case "clear":
		fn.Receiver.Mode = "&"
	case "contains":
		param(n, key, "")
		fn.Ret = Bool
	case "remove":
		fn.Receiver.Mode = "&"
		param(n, key, "")
		fn.Ret = ResultOf(Void)
		if s.Base == HashMap {
			fn.Ret = ResultOf(s.Args[1])
		}
	case "add", "tryAdd":
		if s.Base != HashSet {
			return nil
		}
		fn.Receiver.Mode = "&"
		param(n, key, "*")
		if name == "tryAdd" {
			fn.Ret = ResultOf(Void)
		}
	case "set", "trySet", "getOrSet":
		if s.Base != HashMap {
			return nil
		}
		fn.Receiver.Mode = "&"
		param(n, key, "*")
		param("v", s.Args[1], "*")
		if name == "trySet" {
			fn.Ret = ResultOf(Void)
		}
		if name == "getOrSet" {
			fn.Ret = s.Args[1]
			fn.ReturnBorrow = &BorrowResult{Sources: []int{-1}, Mutable: true}
		}
	case "get":
		if s.Base != HashMap {
			return nil
		}
		param(n, key, "")
		fn.Ret = OptionalOf(s.Args[1])
	case "keys", "values":
		if s.Base != HashMap {
			return nil
		}
		projection := MapKeys
		if name == "values" {
			projection = MapValues
		}
		fn.Ret = Instantiate(projection, s.Args)
		fn.ReturnBorrow = &BorrowResult{Sources: []int{-1}}
	default:
		return nil
	}
	return fn
}
