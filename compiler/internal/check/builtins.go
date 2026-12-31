package check

import (
	"maps"
	"slices"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

type builtinFamily uint8

const (
	builtinNumber builtinFamily = iota + 1
	builtinArray
	builtinFixedArray
	builtinText
	builtinTextNamespace
	builtinError
	builtinIterator
	builtinIterable
	builtinAsync
	builtinTime
	builtinPointer
	builtinUninit
)

type builtinType func(ir.Type) ir.Type

type builtinMethod struct {
	result     builtinType
	rawResult  builtinType
	params     []builtinType
	variadic   builtinType
	mode       string
	view       bool
	applicable func(ir.Type) bool
}

var (
	builtinUsize = builtinConstantType(ir.Usize)
	builtinU32   = builtinConstantType(ir.U32)
	builtinVoid  = builtinConstantType(ir.Void)
	builtinBool  = builtinConstantType(ir.Bool)
	builtinUTF   = builtinConstantType(ir.UTF)
)

var builtinMethods = map[builtinFamily]map[string]builtinMethod{
	builtinNumber: {
		"toFixed":       {result: builtinConstantType(ir.String), params: []builtinType{builtinU32}, applicable: ir.IsFloat},
		"countOnes":     {result: builtinU32, applicable: ir.IsInt},
		"countZeros":    {result: builtinU32, applicable: ir.IsInt},
		"leadingZeros":  {result: builtinU32, applicable: ir.IsInt},
		"trailingZeros": {result: builtinU32, applicable: ir.IsInt},
		"rotateLeft":    {result: builtinSelf, params: []builtinType{builtinU32}, applicable: ir.IsInt},
		"rotateRight":   {result: builtinSelf, params: []builtinType{builtinU32}, applicable: ir.IsInt},
	},
	builtinArray: {
		"len":         {result: builtinUsize},
		"cap":         {result: builtinUsize},
		"clear":       {result: builtinVoid, mode: "&"},
		"push":        {result: builtinVoid, variadic: builtinArrayElem, mode: "&"},
		"pushStart":   {result: builtinVoid, variadic: builtinArrayElem, mode: "&"},
		"pushAt":      {result: builtinVoid, params: []builtinType{builtinUsize}, variadic: builtinArrayElem, mode: "&"},
		"reserve":     {result: builtinVoid, params: []builtinType{builtinUsize}, mode: "&"},
		"pop":         {result: builtinArrayElem, mode: "&"},
		"popStart":    {result: builtinArrayElem, mode: "&"},
		"popAt":       {result: builtinArrayElem, params: []builtinType{builtinUsize}, mode: "&"},
		"tryPop":      {result: builtinArrayResult, mode: "&"},
		"tryPopStart": {result: builtinArrayResult, mode: "&"},
		"swap":        {result: builtinVoid, params: []builtinType{builtinUsize, builtinUsize}, mode: "&"},
	},
	builtinFixedArray: {
		"len":      {result: builtinUsize},
		"swap":     {result: builtinVoid, params: []builtinType{builtinUsize, builtinUsize}, mode: "&"},
		"copyFrom": {result: builtinVoid, params: []builtinType{builtinSelf}, mode: "&"},
		"toArray":  {result: builtinDynamicArray},
	},
	builtinText: {
		"trim":       {result: builtinSelf, rawResult: builtinDynamicArray, view: true},
		"trimStart":  {result: builtinSelf, view: true, applicable: builtinNotUTF},
		"trimEnd":    {result: builtinSelf, view: true, applicable: builtinNotUTF},
		"toUpper":    {result: builtinSelf},
		"toLower":    {result: builtinSelf},
		"replace":    {result: builtinSelf, rawResult: builtinDynamicArray, params: []builtinType{builtinSelf, builtinSelf}},
		"startsWith": {result: builtinBool, rawResult: builtinBool, params: []builtinType{builtinSelf}, applicable: builtinNotUTF},
		"endsWith":   {result: builtinBool, rawResult: builtinBool, params: []builtinType{builtinSelf}, applicable: builtinNotUTF},
		"contains":   {result: builtinBool, params: []builtinType{builtinSelf}, applicable: builtinNotUTF},
		"indexOf":    {result: builtinConstantType(ir.OptionalOf(ir.Usize)), params: []builtinType{builtinSelf}, applicable: builtinNotUTF},
		"isEmpty":    {result: builtinBool, applicable: builtinNotUTF},
		"len":        {result: builtinUsize, applicable: builtinNotUTF},
		"cap":        {result: builtinUsize, applicable: builtinNotUTF},
		"split":      {result: builtinTextArray, rawResult: builtinRawSplit, params: []builtinType{builtinSelf}},
		"push":       {result: builtinVoid, variadic: builtinSelf, mode: "&"},
		"reserve":    {result: builtinVoid, params: []builtinType{builtinUsize}, mode: "&"},
		"clear":      {result: builtinVoid, mode: "&"},
		"pop":        {result: builtinConstantType(ir.Rune), mode: "&"},
		"tryPop":     {result: builtinRuneResult, mode: "&"},
		"bytes":      {result: builtinByteArray, view: true, applicable: builtinNotUTF},
		"toBytes":    {result: builtinByteArray, applicable: builtinNotUTF},
		"runes":      {result: builtinConstantType(ir.TextRunes)},
		"toRunes":    {result: builtinRuneArray},
	},
	builtinTextNamespace: {
		"toUtf8":  {result: builtinConstantType(ir.String), params: []builtinType{builtinUTF}},
		"toText":  {result: builtinConstantType(ir.String), params: []builtinType{builtinUTF}},
		"toUtf16": {result: builtinConstantType(ir.Utf16), params: []builtinType{builtinUTF}},
		"toUtf32": {result: builtinConstantType(ir.Utf32), params: []builtinType{builtinUTF}},
		"repair":  {result: builtinRepairType, params: []builtinType{builtinSelf}},
	},
	builtinError: {
		"errmsg": {result: builtinConstantType(ir.String)},
	},
	builtinIterator: {
		"next": {result: func(elem ir.Type) ir.Type { return ir.TupleOf(elem, ir.Bool) }, mode: "&"},
	},
	builtinIterable: {
		"[iterator]": {result: func(elem ir.Type) ir.Type { return ir.TraversalOf(elem) }},
	},
	builtinAsync: {
		"wait": {result: func(owner ir.Type) ir.Type { return ir.ResultOf(owner.(*ir.Async).Elem) }},
	},
	builtinPointer: {
		"add":                  {result: builtinSelf, params: []builtinType{builtinUsize}},
		"sub":                  {result: builtinSelf, params: []builtinType{builtinUsize}},
		"readVolatile":         {result: builtinPointerElem},
		"writeVolatile":        {result: builtinVoid, params: []builtinType{builtinPointerElem}},
		"copyTo":               {result: builtinVoid, params: []builtinType{builtinSelf, builtinUsize}},
		"copyToNonOverlapping": {result: builtinVoid, params: []builtinType{builtinSelf, builtinUsize}},
	},
	builtinUninit: {
		"assumeInit": {result: func(t ir.Type) ir.Type { return t.(*ir.Uninit).Elem }, mode: "*"},
	},
	builtinTime: timeReaders(),
}

// Iterable extensions have element-dependent results. map also needs the
// callback's inferred result, which is nil until the callback is known.
type iterableBuiltin struct {
	result             func(owner, elem, callback ir.Type) ir.Type
	arity              int
	optional           bool // admite un argumento o ninguno
	text               bool
	excludesFixedArray bool
	optionalArrayMode  string
}

var builtinIterableExtensions = map[string]iterableBuiltin{
	"get": {
		result: func(_, elem, _ ir.Type) ir.Type { return ir.ResultOf(elem) },
		arity:  1,
	},
	"contains": {
		result: func(_, _, _ ir.Type) ir.Type { return ir.Bool },
		arity:  1,
	},
	"filter": {
		result:             func(_, elem, _ ir.Type) ir.Type { return ir.ArrayOf(elem) },
		arity:              1,
		text:               true,
		excludesFixedArray: true,
	},
	"indexOf": {
		result: func(_, _, _ ir.Type) ir.Type { return ir.OptionalOf(ir.Usize) },
		arity:  1,
	},
	"sort": {
		result:            func(_, _, _ ir.Type) ir.Type { return ir.Void },
		optional:          true,
		optionalArrayMode: "&",
	},
	"toSorted": {
		result:   func(_, elem, _ ir.Type) ir.Type { return ir.ArrayOf(elem) },
		text:     true,
		optional: true,
	},
	"map": {result: builtinMapResult, arity: 1, text: true},
}

func builtinMapResult(owner, _, callback ir.Type) ir.Type {
	if callback == nil {
		return nil
	}
	if a, ok := owner.(*ir.Array); ok && a.Len != nil {
		return ir.FixedArrayOf(callback, a.Len)
	}
	return ir.ArrayOf(callback)
}

// Async combinators transform the task element. The inverse supplies the
// contextual task element when a call has an expected result type.
type taskCombiner struct {
	result     builtinType
	sourceHint builtinType
}

var builtinTaskCombiners = map[string]taskCombiner{
	"all": {
		result:     func(elem ir.Type) ir.Type { return ir.ArrayOf(elem) },
		sourceHint: taskArrayElement,
	},
	"allSettled": {
		result: func(elem ir.Type) ir.Type { return ir.ArrayOf(ir.ResultOf(elem)) },
		sourceHint: func(elem ir.Type) ir.Type {
			elem = taskArrayElement(elem)
			if result, ok := elem.(*ir.Result); ok {
				return result.Elem
			}
			return elem
		},
	},
	"race": {result: builtinSelf, sourceHint: builtinSelf},
	"any":  {result: builtinSelf, sourceHint: builtinSelf},
}

func taskArrayElement(owner ir.Type) ir.Type {
	if a, ok := owner.(*ir.Array); ok {
		return a.Elem
	}
	return owner
}

func builtinRepairType(input ir.Type) ir.Type {
	if a, ok := input.(*ir.Array); ok && a.Len == nil {
		return rawTextType(a)
	}
	return nil
}

func rawTextType(input ir.Type) ir.Type {
	if a, ok := input.(*ir.Array); ok {
		switch a.Elem {
		case ir.U8:
			return ir.String
		case ir.U16:
			if a.Len == nil {
				return ir.Utf16
			}
		}
	}
	return nil
}

func builtinConstantType(t ir.Type) builtinType {
	return func(ir.Type) ir.Type { return t }
}

func builtinSelf(owner ir.Type) ir.Type { return owner }

func builtinPointerElem(owner ir.Type) ir.Type { return owner.(*ir.Pointer).Elem }
func builtinArrayElem(owner ir.Type) ir.Type   { return owner.(*ir.Array).Elem }
func builtinArrayResult(owner ir.Type) ir.Type { return ir.ResultOf(builtinArrayElem(owner)) }
func builtinDynamicArray(owner ir.Type) ir.Type {
	return ir.ArrayOf(builtinArrayElem(owner))
}

func builtinNotUTF(owner ir.Type) bool       { return owner != ir.UTF }
func builtinTextArray(owner ir.Type) ir.Type { return ir.ArrayOf(owner) }
func builtinRawSplit(owner ir.Type) ir.Type  { return ir.ArrayOf(builtinDynamicArray(owner)) }
func builtinByteArray(ir.Type) ir.Type       { return ir.ArrayOf(ir.U8) }
func builtinRuneArray(ir.Type) ir.Type       { return ir.ArrayOf(ir.Rune) }
func builtinRuneResult(ir.Type) ir.Type      { return ir.ResultOf(ir.Rune) }

func (f builtinFamily) isArray() bool {
	return f == builtinArray || f == builtinFixedArray
}

// Each program owns its Error interface and its method definitions.
func preludeError() *ir.Interface {
	owner := &ir.Interface{Name: "Error", Vis: "pub", Explicit: true}
	methods := builtinMethods[builtinError]
	for _, name := range slices.Sorted(maps.Keys(methods)) {
		owner.Methods = append(owner.Methods, methods[name].interfaceSignature(owner, owner, name))
	}
	return owner
}

func (m builtinMethod) interfaceSignature(owner, input ir.Type, name string) *ir.Func {
	if m.result == nil {
		return nil
	}
	_, generic := owner.(*ir.TypeParam)
	return &ir.Func{Name: name, Owner: owner, Vis: "pub", Ret: m.result(input),
		Receiver: &ir.Var{Name: "this", Type: owner, Param: true, Mode: m.mode, Generic: generic}}
}

func iteratorBuiltinMethod(owner ir.Type, name string) *ir.Func {
	cursor, ok := owner.(*ir.Iterator)
	if !ok {
		return nil
	}
	family := builtinIterator
	if cursor.Iterable {
		family = builtinIterable
	} else if cursor.Traversal {
		return nil
	}
	return lookupBuiltinInFamily(family, cursor.Elem, name).interfaceSignature(owner, cursor.Elem, name)
}

func constraintBuiltinMethod(owner ir.Type, constraint ir.Constraint, name string) *ir.Func {
	switch constraint.Name {
	case "Iterator":
		return lookupBuiltinInFamily(builtinIterator, constraint.Elem, name).interfaceSignature(owner, constraint.Elem, name)
	case "Iterable":
		return lookupBuiltinInFamily(builtinIterable, constraint.Elem, name).interfaceSignature(owner, constraint.Elem, name)
	}
	return nil
}

func builtinFamilyOf(owner ir.Type) builtinFamily {
	switch owner.(type) {
	case *ir.Pointer:
		return builtinPointer
	case *ir.Uninit:
		return builtinUninit
	}
	if ir.IsTime(owner) {
		return builtinTime
	}
	if _, ok := owner.(*ir.Async); ok {
		return builtinAsync
	}
	if a, ok := owner.(*ir.Array); ok {
		if a.Len != nil {
			return builtinFixedArray
		}
		return builtinArray
	}
	if ir.IsText(owner) {
		return builtinText
	}
	if owner != nil && ir.IsNumeric(owner) {
		return builtinNumber
	}
	return 0
}

// lookupBuiltinMethod describes a method without resolving extensions or
// evaluating the receiver. Callers choose when the built-in takes precedence.
func lookupBuiltinMethod(owner ir.Type, name string) (builtinFamily, builtinMethod) {
	family := builtinFamilyOf(owner)
	method := lookupBuiltinInFamily(family, owner, name)
	if method.result == nil {
		if family.isArray() && rawTextType(owner) != nil {
			textMethod := lookupBuiltinInFamily(builtinText, owner, name)
			if textMethod.rawResult != nil {
				textMethod.result = textMethod.rawResult
				return builtinText, textMethod
			}
		}
		return 0, builtinMethod{}
	}
	return family, method
}

func lookupBuiltinInFamily(family builtinFamily, owner ir.Type, name string) builtinMethod {
	method := builtinMethods[family][name]
	if method.applicable != nil && !method.applicable(owner) {
		return builtinMethod{}
	}
	return method
}

func (m builtinMethod) returnType(owner ir.Type) ir.Type {
	if m.result == nil {
		return nil
	}
	return m.result(owner)
}

func (m builtinMethod) numberSignature(owner ir.Type, name string) *ir.Func {
	fn := &ir.Func{Name: name, Owner: owner, Ret: m.result(owner),
		Receiver: &ir.Var{Name: "this", Type: owner, Param: true}}
	for _, param := range m.params {
		fn.Params = append(fn.Params, &ir.Var{Name: "other", Type: param(owner), Param: true})
	}
	return fn
}

// Los métodos del asignador calculan el resultado con el tipo del valor
// entregado (create) o con el argumento de tipo explícito (alloc).
type memMethod struct{ array, try bool }

var builtinMemMethods = map[string]memMethod{
	"create":    {},
	"tryCreate": {try: true},
	"alloc":     {array: true},
	"tryAlloc":  {array: true, try: true},
}

func (m memMethod) result(receiver, elem ir.Type) ir.Type {
	if elem == nil || elem == ir.Invalid {
		return ir.Invalid
	}
	var t ir.Type
	if m.array {
		t = ir.ArrayOf(elem)
	} else {
		t = ir.OwnerOf(receiver, elem)
	}
	if m.try {
		return ir.OptionalOf(t)
	}
	return t
}

func (c *checker) associatedBuiltin(e *syntax.Call, f *syntax.Selector, explicit []*syntax.TypeExpr, want ir.Type) ir.Expr {
	if base, args := c.handleOwner(e, f); base != nil {
		if len(explicit) != 0 {
			c.errf(f.Pos, "put the type on the handle; use %s<T>:new(…)", base.Name)
			return bad
		}
		return c.handleCall(e, base, args, want)
	}
	if te := c.atomicOwner(f.X); te != nil {
		return c.atomicCall(e, f, nil, c.resolveType(te), explicit)
	}
	if owner := c.timeOwner(f.X); owner != nil {
		return c.timeConstructor(e, f, owner, explicit)
	}
	if c.asmOwner(f.X) {
		if x := c.asmCall(e, f, explicit); x != nil {
			return x
		}
	}
	switch c.languageName(f.X) {
	case "Lock":
		if f.Name == "keys" && len(explicit) == 0 {
			return c.lockKeys(e)
		}
		c.errf(f.Pos, "use Lock:keys(…) to assemble the lock keys")
		return bad
	case "ActiveLock", "LockOptions", "LockToken":
		c.errf(f.Pos, "%s is provided by lock and cannot be constructed directly", c.languageName(f.X))
		return bad
	case "LockKey":
		c.errf(f.Pos, "LockKey cannot be constructed directly; use as {key}")
		return bad
	case "Array":
		if x := c.arrayNamespace(e, f, explicit); x != nil {
			return x
		}
	case "Text":
		if f.Name == "join" {
			return c.joinCall(e, f)
		}
		return c.textConvert(e, f)
	case "Thread":
		if f.Name == "sleep" {
			return c.taskSleep(e, f, true, explicit)
		}
	case "Async":
		switch f.Name {
		case "sleep":
			return c.taskSleep(e, f, false, explicit)
		case "until":
			return c.taskUntil(e, f, explicit)
		default:
			return c.taskCombine(e, f, want)
		}
	}
	return nil
}

// Antes de evaluar el receptor, algunos métodos ya se conocen por su tipo.
func (c *checker) hintedBuiltin(e *syntax.Call, f *syntax.Selector) ir.Expr {
	if !f.Associated && ir.IsText(c.typeHint(f.X)) {
		method := lookupBuiltinInFamily(builtinText, c.typeHint(f.X), f.Name)
		if method.result != nil || oldTextNames[f.Name] != "" || f.Name == "grph" || f.Name == "toGrph" {
			return c.stringCall(e, f)
		}
	}
	if !f.Associated && c.typeHint(f.X) == ir.UTF && lookupBuiltinInFamily(builtinText, ir.String, f.Name).result != nil {
		c.errf(f.Pos, "%s needs a concrete encoding; use Text:toUtf8, Text:toUtf16, or Text:toUtf32", f.Name)
		return bad
	}
	if te := c.arrayConstructor(f); te != nil {
		return c.arrayNew(e, te)
	}
	if !f.Associated {
		if family, _ := lookupBuiltinMethod(c.typeHint(f.X), f.Name); family.isArray() {
			return c.arrayCall(e, f)
		}
		if t := c.typeHint(f.X); c.iterableExtension(t, f.Name) {
			return c.iterableCall(e, f)
		}
	}
	return nil
}

func (c *checker) receiverBuiltin(e *syntax.Call, f *syntax.Selector, recv ir.Expr, explicit []*syntax.TypeExpr) ir.Expr {
	if ir.IsFiltered(recv.Type()) && f.Name == "len" {
		if len(e.Args) != 0 || len(explicit) != 0 {
			c.errf(e.Pos, "len() takes 0 arguments")
			return bad
		}
		return &ir.Len{X: recv}
	}
	if x := c.lockBuiltin(e, f, recv, explicit); x != nil {
		return x
	}
	if memoryMethod(recv.Type(), f.Name) {
		return c.memCall(e, f, recv, explicit)
	}
	if recv.Type() == ir.CancelToken {
		return c.cancelCall(e, f, recv, explicit)
	}
	if ir.IsAtomic(recv.Type()) {
		return c.atomicCall(e, f, recv, recv.Type(), explicit)
	}
	switch family, method := lookupBuiltinMethod(recv.Type(), f.Name); family {
	case builtinText:
		return c.stringCallResolved(e, f, recv, method)
	case builtinTime:
		return c.timeReader(e, f, recv, explicit)
	case builtinPointer:
		return c.pointerCall(e, f, recv, explicit, method)
	case builtinUninit:
		return c.assumeInit(e, f, recv, explicit)
	}
	// Una cadena de callbacks puede revelar el tipo al revisar el cuerpo.
	if family, _ := lookupBuiltinMethod(recv.Type(), f.Name); family.isArray() {
		return c.arrayCallResolved(e, f, recv)
	}
	if t := recv.Type(); c.iterableExtension(t, f.Name) {
		return c.iterableCallResolved(e, f, recv)
	}

	if _, ok := recv.Type().(*ir.Async); ok {
		return c.taskJoin(e, f, recv)
	}
	return nil
}
