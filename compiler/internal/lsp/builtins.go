package lsp

import (
	"fmt"
	"slices"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Short reference excerpts paraphrased from docs/language/definition.md, sections
// 2-17. Kept in Go so the installed binary needs no checkout or network access.
var builtinDocs = map[string]string{
	"countOnes":     "Counts the one bits in the integer.",
	"countZeros":    "Counts the zero bits in the integer.",
	"leadingZeros":  "Counts consecutive zeros from the most significant bit. For zero, returns the width of the type.",
	"trailingZeros": "Counts consecutive zeros from the least significant bit. For zero, returns the width of the type.",
	"rotateLeft":    "Rotates the bits left. Bits that fall off come back in on the right.",
	"rotateRight":   "Rotates the bits right. Bits that fall off come back in on the left.",

	"UTF":        "Interface implemented by utf8, utf16, and utf32. Use the constraint <T: UTF> for text that is always valid.",
	"Text":       "Infallible conversions between encodings and repair of raw data with Text:repair(data).",
	"repair":     "Reads a borrowed byte[] or u16[], including a view. Replaces invalid spans with U+FFFD and returns the text with Error?, which reports how many spans were replaced and where the first one starts.",
	"toUtf8":     "Converts any UTF to utf8 without failure.",
	"toText":     "Alias for Text:toUtf8. Converts any UTF to text without failure.",
	"toUtf16":    "Converts any UTF to utf16 without failure.",
	"toUtf32":    "Converts any UTF to utf32 without failure.",
	"trim":       "View with Unicode whitespace trimmed from both ends. Preserves invalid spans in raw data.",
	"trimStart":  "View of text with leading Unicode whitespace trimmed.",
	"trimEnd":    "View of text with trailing Unicode whitespace trimmed.",
	"split":      "Returns an array of owned pieces. In raw data, searches for the separator by code unit and preserves invalid spans in each piece.",
	"replace":    "Returns a copy with all matches replaced. Searches raw data by code unit.",
	"toUpper":    "Returns a Unicode uppercase copy in the receiver's encoding.",
	"toLower":    "Returns a Unicode lowercase copy in the receiver's encoding.",
	"startsWith": "Checks whether the receiver starts with the argument. Compares raw data by code unit.",
	"endsWith":   "Checks whether the receiver ends with the argument. Compares raw data by code unit.",
	"isEmpty":    "Reports whether the text is empty.",
	"bytes":      "View of the bytes of the text in machine order, without copying.",
	"runes":      "View of the runes of the text, without copying. It can be iterated and indexed.",
	"toFixed":    "Writes the number with that many decimals, rounded.\n\n```zr\ns := price.toFixed(2)\n```",
	"toBytes":    "Mutable byte[] copy of the bytes in native byte order.",
	"toRunes":    "Mutable rune[] copy of the Unicode scalar values of any UTF.",

	"stdo":      "Standard output. `line` appends a newline. `write` writes without one.\n\n```zr\nstdo.line(\"hello\")\n```",
	"stde":      "Standard error.\n\n```zr\nstde.line(\"failed\")\n```",
	"stdi":      "Standard input. `line(): text?` reads a line without its newline and returns `nil` at end of input. I/O failures are catchable limitations.\n\n```zr\nname := stdi.line()\n```",
	"stdp":      "The process: `args(): text[]` gives the arguments without the program name, `env(name): text?` reads an environment variable, and `exit(n)` ends right there, without running the defers. The usual way out is the return of main.\n\n```zr\nport := stdp.env(\"PORT\") ?? \"3000\"\n```",
	"len":       "Number of elements or text code units (`usize`). For UTF-8, counts bytes.\n\n```zr\nn := xs.len()\n```",
	"cap":       "Reserved capacity of the array or text.\n\n```zr\nn := xs.cap()\n```",
	"push":      "Appends in place. Accepts multiple elements or text values and spread arguments.\n\n```zr\nxs.push(a, b)\n```",
	"pop":       "Removes and returns the last element or rune. If empty, fails and can be handled with rescue.\n\n```zr\nx := xs.pop()\n```",
	"reserve":   "Reserves capacity for more elements.\n\n```zr\nxs.reserve(10)\n```",
	"clear":     "Empties the array or text and keeps its capacity.\n\n```zr\nxs.clear()\n```",
	"pushStart": "Library extension that prepends elements to the array. Supports spread and requires ownership or an exclusive borrow.",
	"pushAt":    "Library extension that inserts elements at a usize index. Supports spread and fails if the index is out of bounds.",
	"popStart":  "Removes and returns the first element of the array. If empty, fails and can be handled with rescue.",
	"popAt":     "Removes and returns the array element at the usize index. If the index is out of bounds, fails and can be handled with rescue.",

	"tryPop":      "Removes the last element or rune and returns a Result. Returns an error if empty.",
	"tryPopStart": "Removes the first element of the array and returns a Result. Returns an error if empty.",

	"get":       "Extension of Iterable<T>: lends the element at that position, or gives an error if there is none.\n\n```zr\nx, e := xs.get(0)\n```",
	"contains":  "Searches Iterable<T> for an element using ==.",
	"map":       "Iterable<T> extension that transforms its elements and returns an independent array.",
	"indexOf":   "Extension of Iterable<T>: returns the position of the first equal element, or nil if there is none.",
	"sort":      "Sorts the same array without copying it. Takes an optional comparison.\n\n```zr\nxs.sort((a, b) => a.age < b.age)\n```",
	"toSorted":  "Extension of Iterable<T>: returns a new sorted array with cloned elements. Takes an optional comparison.",
	"swap":      "Swaps two positions of the array without cloning the elements.\n\n```zr\nxs.swap(0, 1)\n```",
	"fill":      "Fills every position of an array with the value.\n\n```zr\nArray:fill(xs, 0)\n```",
	"join":      "Joins the parts with a separator.\n\n```zr\nText:join(parts, \", \")\n```",
	"filter":    "Iterable<T> extension that returns an array of elements that satisfy the predicate.",
	"text":      "Alias for `utf8` representing always-valid UTF-8 text. Braces interpolate expressions.\n\n```zr\ns: text = \"hello {name}\"\n```",
	"utf8":      "Valid UTF-8 text with bytes as code units.\n\n```zr\ns: utf8 = \"hello\"\n```",
	"utf16":     "Valid UTF-16 text with `u16` code units.\n\n```zr\ns := Text:toUtf16(\"hello\")\n```",
	"utf32":     "Valid UTF-32 text with runes as code units.\n\n```zr\ns := Text:toUtf32(\"hello\")\n```",
	"byte":      "Alias of `u8`: an unsigned 8-bit integer, with no conversion between the two.\n\n```zr\nb: byte = 65\n```",
	"rune":      "A valid 4-byte Unicode character.\n\n```zr\nc: rune = 'ñ'\n```",
	"void":      "Indicates that a function or task returns no value.",
	"async":     "Starts a lightweight task that can switch threads when it waits. Returns `Async<T>`.\n\n```zr\nt := async getUser(id)\n```",
	"fiber":     "Starts a lightweight task that stays on the thread that started it. Supports `#[sglthrd]` values and returns `Async<T>`.\n\n```zr\nt := fiber getUser(id)\n```",
	"sglthrd":   "Marks a struct that cannot leave its thread. Use `fiber` to keep it live across a wait.",
	"thread":    "Runs a block on a dedicated thread for CPU-bound work or blocking calls.\n\n```zr\nt := thread crunch(data)\n```",
	"defer":     "Runs on block exit. `defer#` attaches to the function.\n\n```zr\ndefer conn.close()\n```",
	"lock":      "Acquires a gate's permit for reading or writing within the block.\n\n```zr\nr := ref 0\n_ := lock r.write { r.write.v += 1 }\n```",
	"checked":   "Lexically catches machine limitations from operations written in its block and returns `T?, Error?`.\n\n```zr\nn := stdp.args().len()\nvalue, err := checked { return 1 / n }\n```",
	"unsafe":    "Marks functions and defines the blocks from which they can be called. The default level is `structured`. Use `{ level: \"unstructured\" }` to select the other level.\n\n```zr\nunsafe f() {}\nmain() { unsafe { f() } }\n```",
	"rescue":    "Handles limitations and `raise` from the preceding block. Receives an `Error`.\n\n```zr\n{ work() } rescue(e) { stde.line(e.errmsg()) }\n```",
	"raise":     "Raises a failure from `text` or `Error`. An enclosing `rescue` can handle it.\n\n```zr\nraise \"missing config\"\n```",
	"ref":       "Moves a value into a box. On a Ref, gives another handle to the same box. To write the type, import Ref from `zr:sync`.\n\n```zr\nr := ref value\n```",
	"iref":      "Freezes a value. If it is a task, s.v.wait() shares its result. To write the type, import IRef from `zr:sync`.",
	"vref":      "Gives a read-only handle to the same box. To write the type, import VRef from `zr:sync`.",
	"clone":     "Uses `[clone]` if the type defines it. Otherwise copies field by field. Handles keep the same box.\n\n```zr\ncopy := clone original\n```",
	"struct":    "Declares a type with fields and methods.\n\n```zr\nstruct User { name: text }\n```",
	"enum":      "Declares nominal constants and can include a fixed data table.\n\n```zr\nenum Color { Red, Green }\n```",
	"interface": "Method contract, implicit by default.\n\n```zr\ninterface Named { name(): text }\n```",
	"explicit":  "An explicit interface must be declared on the implementing struct.\n\n```zr\nexplicit interface Named { name(): text }\n```",
	"type":      "Declares an alias or a compile-time type with no runtime layer.\n\n```zr\ntype Pair = { x: i32, y: i32 }\n```",
	"extend":    "Imports extensions from another module, with an optional alias.\n\n```zr\nextend { clamp } from \"./num.ext\"\n```",
	"import":    "Imports names from a module.\n\n```zr\nimport { User } from \"./user\"\n```",
	"from":      "Specifies the module for an `import` or `extend`.\n\n```zr\nimport { User } from \"./user\"\n```",
	"as":        "Converts values. Fallible conversions return an optional value and error. Also renames imports.\n\n```zr\nn, err := \"42\" as i32\n```",
	"for":       "Repeats a block with or without a condition, or iterates over elements. The optional position goes last, has type usize, and starts at zero.\n\n```zr\nfor#rows row, i in rows {\n  if i == 2 { break#rows }\n  stdo.line(row)\n}\n```",
	"in":        "Iterates over the elements of an iterable. Parentheses take a tuple apart.\n\n```zr\nfor value, i in xs { stdo.line(\"{i}: {value}\") }\nfor (a, b), i in pairs { stdo.line(\"{i}: {a}, {b}\") }\n```",
	"break":     "Exits the loop. `#tag` selects the target block.\n\n```zr\nbreak#rows\n```",
	"continue":  "Continues to the next iteration of the specified loop.\n\n```zr\ncontinue#rows\n```",
	"return":    "Returns a value from the function or labeled block.\n\n```zr\nreturn 42\n```",
	"if":        "Runs a block conditionally and can produce a value.\n\n```zr\nx := if ok => 1 else => 0\n```",
	"elif":      "Adds another condition to an `if`.\n\n```zr\nif a { first() } elif b { second() }\n```",
	"else":      "Fallback branch of an `if` or `match`.\n\n```zr\nif ok { yes() } else { no() }\n```",
	"match":     "Selects a block or value based on the subject.\n\n```zr\nx := match n { 0 => 1; else => 2 }\n```",
	"yield":     "Yields an element and suspends a lazy iterator.\n\n```zr\nyield item\n```",
	"nil":       "Absence of a value in an optional type `T?`.\n\n```zr\nx: i32? = nil\n```",
	"bool":      "Boolean value, either `true` or `false`.\n\n```zr\nok: bool = true\n```",
	"true":      "The boolean value true.\n\n```zr\nok := true\n```",
	"false":     "The boolean value false.\n\n```zr\nok := false\n```",
	"pub":       "Public visibility. Accessible from other packages.\n\n```zr\npub greet() {}\n```",
	"loc":       "Visibility limited to the file.\n\n```zr\nloc helper() {}\n```",
	"itn":       "Visibility limited to the package.\n\n```zr\nitn helper() {}\n```",
	"prv":       "Private field or method.\n\n```zr\nstruct User { prv id: i32 }\n```",
	"Hashable":  "Can be a HashMap key or a HashSet element. Covers integers, bool, rune, text, enums, and types composed of them, without floats or custom equality.",
	"Textable":  "The value can be written as text. Your own types can define the `[text]` method.",
	"Error":     "Explicit interface for errors. A struct that declares it implements `errmsg(): text`.",
	"errmsg":    "Returns the message of an `Error`.",
	"error":     "Creates an `Error` from a `text` message.\n\n```zr\nerr := error(\"invalid data\")\n```",
}

func init() {
	for _, name := range []string{"i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize", "f32", "f64"} {
		builtinDocs[name] = "Numeric type `" + name + "`. An annotation or parameter determines the literal's type.\n\n```zr\nn: " + name + " = 1\n```"
	}
}

func (x *index) integerBuiltins() {
	for name, owner := range x.primitives {
		t, ok := ir.Lookup(name)
		if !ok || !ir.IsInt(t) || owner.name != name {
			continue
		}
		for _, method := range []string{"countOnes", "countZeros", "leadingZeros", "trailingZeros"} {
			putMethod(x.native, owner, method, &symbol{
				name: method, signature: method + "(): u32", docs: builtinDocs[method], ret: x.primitives["u32"],
			})
		}
		for _, method := range []string{"rotateLeft", "rotateRight"} {
			putMethod(x.native, owner, method, &symbol{
				name: method, signature: method + "(n: u32): " + name, docs: builtinDocs[method], ret: owner,
			})
		}
	}
}

func (x *index) rawTextBuiltins() {
	const repairSignature = "Text:repair(data: byte[]): (text, Error?)\nText:repair(data: u16[]): (utf16, Error?)"
	x.primitives["Text"] = &symbol{name: "Text", signature: "Text", docs: builtinDocs["Text"], fields: map[string]*symbol{
		"repair": {name: "repair", signature: repairSignature, docs: builtinDocs["repair"]},
	}}
	for _, width := range []struct{ units, text string }{{"u8", "text"}, {"u16", "utf16"}} {
		array := x.arrayType(x.primitives[width.units])
		arrayName := width.units + "[]"
		pattern := arrayName + " | " + width.text
		method := func(name, signature string, ret *symbol) {
			putMethod(x.native, array, name, &symbol{
				name: name, signature: name + signature, docs: builtinDocs[name], ret: ret,
			})
		}
		method("trim", "(): "+arrayName, array)
		method("split", "(separator: "+pattern+"): "+arrayName+"[]", x.arrayType(array))
		method("replace", "(search: "+pattern+", replacement: "+pattern+"): "+arrayName, array)
		method("startsWith", "(prefix: "+pattern+"): bool", x.primitives["bool"])
		method("endsWith", "(suffix: "+pattern+"): bool", x.primitives["bool"])
	}
}

func (x *index) textRepairResult(input, checked *symbol) *symbol {
	if checked != nil {
		if len(checked.elems) == 0 || checked.elems[0] != x.primitives["text"] {
			return checked
		}
		// La firma pública de repair dice text para el resultado UTF-8.
		result := *checked
		result.elems = slices.Clone(checked.elems)
		result.elems[0] = &symbol{name: "text", alias: checked.elems[0]}
		return &result
	}
	var text *symbol
	switch input {
	case x.arrayType(x.primitives["u8"]):
		text = &symbol{name: "text", alias: x.primitives["text"]}
	case x.arrayType(x.primitives["u16"]):
		text = x.primitives["utf16"]
	default:
		return nil
	}
	return &symbol{elems: []*symbol{text, x.textErrorOptional()}}
}

func (x *index) textErrorOptional() *symbol {
	return &symbol{name: "Error?", alias: x.primitives["Error"]}
}

func (x *index) timeBuiltins() map[string]*symbol {
	duration := &symbol{name: "Time", signature: "Time", docs: "Duration with nanosecond precision. Import it from `zr:time`.", fields: map[string]*symbol{}}
	number := func(owner *symbol, name, args, ret, docs string) {
		putMethod(x.native, owner, name, &symbol{name: name, signature: name + "(" + args + "): " + ret, ret: x.primitives[ret], docs: docs})
	}
	readers := func(owner *symbol) {
		for _, unit := range ir.TimeUnits {
			if unit.Reader != "" {
				number(owner, unit.Reader, "", "i32", fmt.Sprintf("What is left over from the next unit, from 0 to %d.", unit.Cycle-1))
			}
			number(owner, unit.Total, "", "i128", "The whole time in this unit, rounded down.")
		}
		putMethod(x.native, owner, "add", &symbol{name: "add", signature: "add(t: Time): " + owner.name, ret: owner, docs: "Gives another value. With a negative Time, it subtracts."})
	}
	associated := func(owner *symbol, name, args, ret, docs string) {
		owner.fields[name] = &symbol{name: name, signature: owner.name + ":" + name + "(" + args + "): " + ret, ret: owner, docs: docs}
	}
	for _, unit := range ir.TimeUnits {
		if unit.Constructor != "" {
			associated(duration, unit.Constructor, "n: Integer | i128 | u128", "Time", "Constructs a `Time` from an integer quantity.")
		}
	}
	readers(duration)
	moment := func(name, docs string) *symbol {
		s := &symbol{name: name, signature: name, docs: docs, fields: map[string]*symbol{}}
		associated(s, "now", "", name, docs)
		readers(s)
		return s
	}
	date := moment("DateTime", "A date with its time, in UTC. Import it from `zr:time`.")
	associated(date, "fromMillis", "n: Integer | i128 | u128", "DateTime", "The date that many milliseconds after 1970.")
	associated(date, "from", "{ year, month, day, hour, minute, second, milli, micro, nano }", "Result<DateTime>", "Creates a date. From hour on, whatever is missing is zero. Gives an error if the date does not exist.")
	associated(date, "parse", "value: text", "Result<DateTime>", "Reads a date such as `2026-12-28T22:24:00Z`. With `-06:00` at the end, it is turned into UTC.")
	number(date, "years", "", "i64", "The year.")
	number(date, "months", "", "i32", "The month, from 1 to 12.")
	number(date, "days", "", "i32", "The day of the month, from 1 to 31.")
	number(date, "yearDays", "", "i32", "The day of the year, from 1 to 366.")
	for name, unit := range map[string]string{"addMonths": "months", "addYears": "years"} {
		putMethod(x.native, date, name, &symbol{name: name, signature: name + "(n: i64, { overflow: \"cap\" | \"carry\" }?): DateTime", ret: date,
			docs: "Adds calendar " + unit + ". If the day does not exist, `cap` gives the last one of the month and `carry` moves the missing days to the next one."})
	}
	async := x.primitives["Async"]
	putMethod(x.native, async, "wait", &symbol{
		name: "wait", signature: "wait(" + waitOptions + "): Result<T>", docs: waitDocs, waitOptions: true,
	})
	receipt := &symbol{name: "Async<void>"}
	putMethod(x.native, receipt, "wait", &symbol{
		name: "wait", signature: "wait(" + waitOptions + "): Error?", docs: waitDocs, waitOptions: true,
	})
	x.primitives["Async"].fields["sleep"] = &symbol{
		name: "sleep", signature: "Async:sleep(t: Time): Async<void>", ret: receipt,
		docs: "Waits without blocking the thread.",
	}
	x.primitives["Async"].fields["until"] = &symbol{
		name: "until", signature: "Async:until(condition: () => bool, " + waitOptions + "): Async<void>", ret: receipt,
		docs: "Waits until the condition is met, the deadline expires, or the token is cancelled.", waitOptions: true,
	}
	x.primitives["Thread"].fields["sleep"] = &symbol{
		name: "sleep", signature: "Thread:sleep(t: Time)", docs: "Blocks the thread for the specified duration.",
	}
	return map[string]*symbol{
		"Time":     duration,
		"Instant":  moment("Instant", "Instant from a monotonic clock. Import it from `zr:time`."),
		"DateTime": date,
	}
}

func (x *index) atomicType(fi *fileIndex, arg *syntax.TypeExpr, env *environment) *symbol {
	return x.atomicSymbol(fi.typeText(arg), x.typeSymbol(fi, arg, env))
}

func (x *index) atomicSymbol(t string, elem *symbol) *symbol {
	name := "Atomic<" + t + ">"
	a := &symbol{name: name, signature: name, docs: x.exports["Atomic"].docs, fields: map[string]*symbol{}}
	a.fields["new"] = &symbol{name: "new", associated: true, signature: name + ":new(v: " + t + "): " + name, ret: a, docs: "Creates an atomic value with the initial value."}
	method := func(name, signature, docs string, ret *symbol) {
		putMethod(x.native, a, name, &symbol{name: name, signature: name + signature, docs: docs, ret: ret})
	}
	const order = " The default order is `seqcst`."
	const options = ", { order: text }?)"
	method("get", "({ order: text }?): "+t, "Reads the value."+order, elem)
	method("set", "(v: "+t+options, "Stores the value."+order, nil)
	method("change", "((expected, replacement): ("+t+", "+t+")"+options+": bool", "Replaces the value with `replacement` if it matches `expected` and reports whether the change succeeded."+order, x.primitives["bool"])
	method("waitWhileEq", "(v: "+t+options, "Waits while the value equals v. In async or fiber, suspends the task."+order, nil)
	method("wake", "()", "Wakes one waiter on this atomic value.", nil)
	method("wakeAll", "()", "Wakes all waiters on this atomic value.", nil)
	if elem == x.primitives["bool"] {
		for _, op := range []string{"and", "or"} {
			method(op, "(v: bool"+options+": bool", "Applies the Boolean operator `"+op+"` to the stored value and v, returning the previous value."+order, elem)
		}
	} else if typ, ok := ir.Lookup(t); ok && ir.IntegerList().Contains(typ) {
		method("add", "(n: "+t+options+": "+t, "Adds and returns the previous value. Wraps on overflow."+order, elem)
	}
	return a
}
