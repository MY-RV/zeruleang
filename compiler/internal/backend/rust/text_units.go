package rust

import (
	"strconv"

	"github.com/my-rv/zeruleang/internal/ir"
)

func textDecodeCall(name string) bool {
	return name == "fromBytes" || name == "fromUnits" || name == "repair"
}

func (e *emitter) decodeText(x *ir.StringCall, c ctx) string {
	a := x.X.Type().(*ir.Array)
	width := 8
	switch a.Elem {
	case ir.U16:
		width = 16
	case ir.U32:
		width = 32
	}
	module := "crate::" + e.textModule + "::"
	data := e.textSequenceView(x.X, a)
	if x.Name != "repair" {
		code := module + "strict" + strconv.Itoa(width) + "(" + data + ").map_err(" + e.errorName() + "::from)"
		return e.valueAdapt(code, x.T, c)
	}
	value, warning := e.temp(), e.temp()
	code := "{ let (" + value + ", " + warning + ") = " + module + "repair" + strconv.Itoa(width) + "(" + data + "); (" +
		value + ", " + warning + ".map(" + e.errorName() + "::from)) }"
	return e.valueAdapt(code, x.T, c)
}

func textUnitCall(x *ir.StringCall) bool {
	switch x.Name {
	case "split", "trim", "trimStart", "trimEnd", "replace", "startsWith", "endsWith", "contains", "indexOf":
		t := x.X.Type()
		return t.Kind() == ir.KArray || t == ir.String || t == ir.Utf16 || t == ir.Utf32
	}
	return false
}

// Use slices in the receiver's encoding. Wide text stores each unit as native
// bytes, whereas a plain u16 array stores u16 values directly.
func (e *emitter) textSequenceView(x ir.Expr, owner ir.Type) string {
	if a, raw := owner.(*ir.Array); raw {
		code := "(" + e.textView(x) + ")"
		switch x.Type() {
		case ir.String:
			return code + ".as_bytes()"
		case ir.Utf16:
			return "&" + e.textUnits(code) + ".collect::<::std::vec::Vec<" + e.rustType(a.Elem, false) + ">>()"
		default:
			return "&" + code + "[..]"
		}
	}
	if owner == ir.String {
		if x.Type() == owner {
			return "(" + e.textView(x) + ").as_bytes()"
		}
		return "(" + e.text8(x) + ").as_bytes()"
	}
	if x.Type() == owner {
		return "&(" + e.textView(x) + ")[..]"
	}
	return "&(" + e.textBuild(e.text8(x), owner) + ")[..]"
}

func (e *emitter) textUnitCall(x *ir.StringCall, c ctx) string {
	owner := x.X.Type()
	module := "crate::" + e.textModule + "::"
	switch x.Name {
	case "trim", "trimStart", "trimEnd":
		var name, data string
		if owner == ir.String {
			name, data = "trim_text8", e.textView(x.X)
		} else {
			name, data = "trim_units", e.textSequenceView(x.X, owner)
		}
		code := module + name + "(" + data + ", " + strconv.FormatBool(x.Name != "trimEnd") + ", " + strconv.FormatBool(x.Name != "trimStart") + ")"
		if c == owned {
			return e.ownView(code, x.T)
		}
		return code
	case "split":
		data, sep := e.textSequenceView(x.X, owner), e.textSequenceView(x.Args[0], owner)
		part := e.temp()
		code := module + "split_units(" + data + ", " + sep + ", |" + part + "| " + e.textFromUnits(part+".to_vec()", owner) + ")"
		return e.valueAdapt(code, x.T, c)
	case "replace":
		data, from := e.textSequenceView(x.X, owner), e.textSequenceView(x.Args[0], owner)
		to := e.textSequenceView(x.Args[1], owner)
		code := module + "replace_units(" + data + ", " + from + ", " + to + ")"
		return e.valueAdapt(e.textFromUnits(code, owner), x.T, c)
	case "contains", "indexOf":
		if owner == ir.String {
			name := "contains"
			if x.Name == "indexOf" {
				name = "find"
			}
			pattern := "&(" + e.textView(x.Args[0]) + ")[..]"
			if x.Args[0].Type() != owner {
				pattern = "(" + e.text8(x.Args[0]) + ").as_str()"
			}
			return e.valueAdapt("("+e.textView(x.X)+")."+name+"("+pattern+")", x.T, c)
		}
		data, pattern, unit := e.temp(), e.temp(), e.temp()
		code := "{ let " + data + " = " + e.textSequenceView(x.X, owner) + "; let " + pattern + " = " + e.textSequenceView(x.Args[0], owner) +
			"; if " + pattern + ".is_empty() { " + e.some + "(0usize) } else { " + data + ".windows(" + pattern + ".len()).position(|" + unit + "| " + unit + " == " + pattern + ") } }"
		if x.Name == "contains" {
			return "(" + code + ".is_some())"
		}
		return e.valueAdapt("("+code+")", x.T, c)
	case "startsWith", "endsWith":
		data, pattern := e.textSequenceView(x.X, owner), e.textSequenceView(x.Args[0], owner)
		method := "starts_with"
		if x.Name == "endsWith" {
			method = "ends_with"
		}
		return "(" + data + ")." + method + "(" + pattern + ")"
	}
	panic("operación de texto por unidades desconocida: " + x.Name)
}

func (e *emitter) textFromUnits(code string, owner ir.Type) string {
	switch owner {
	case ir.String:
		return "::std::string::String::from_utf8(" + code + ").expect(\"valid UTF-8\")"
	case ir.Utf16, ir.Utf32:
		return e.rustType(owner, false) + "(" + code + ")"
	default:
		return code
	}
}

const textScalarsRuntime = `
    // The width of an invalid span matches Rust's lossy decoders.
    pub(crate) trait TextUnit: Copy + Eq {
        const MAX_WIDTH: usize;
        fn next_part(data: &[Self]) -> (Option<char>, usize);
    }

    impl TextUnit for u8 {
        const MAX_WIDTH: usize = 4;
        fn next_part(data: &[Self]) -> (Option<char>, usize) {
            if data[0].is_ascii() {
                return (Some(data[0] as char), 1);
            }
            let prefix = &data[..data.len().min(Self::MAX_WIDTH)];
            let valid = match std::str::from_utf8(prefix) {
                Ok(s) => s,
                Err(err) if err.valid_up_to() == 0 => {
                    return (None, err.error_len().unwrap_or(prefix.len()));
                }
                Err(err) => std::str::from_utf8(&prefix[..err.valid_up_to()]).unwrap(),
            };
            let rune = valid.chars().next().unwrap();
            (Some(rune), rune.len_utf8())
        }
    }

    fn next16(first: u16, second: Option<u16>) -> (Option<char>, usize) {
        let rune = std::char::decode_utf16(std::iter::once(first).chain(second)).next().unwrap().ok();
        (rune, rune.map_or(1, char::len_utf16))
    }

    impl TextUnit for u16 {
        const MAX_WIDTH: usize = 2;
        fn next_part(data: &[Self]) -> (Option<char>, usize) {
            next16(data[0], data.get(1).copied())
        }
    }

    impl TextUnit for [u8; 2] {
        const MAX_WIDTH: usize = 2;
        fn next_part(data: &[Self]) -> (Option<char>, usize) {
            next16(decode16(&data[0]), data.get(1).map(decode16))
        }
    }

    impl TextUnit for [u8; 4] {
        const MAX_WIDTH: usize = 1;
        fn next_part(data: &[Self]) -> (Option<char>, usize) {
            (Some(decode32(&data[0])), 1)
        }
    }
`

const textUnitsRuntime = `
    fn trim_bounds<U: TextUnit>(data: &[U], start: bool, end: bool) -> std::ops::Range<usize> {
        let mut lo = 0;
        let mut hi = data.len();
        if start {
            while lo < hi {
                let (rune, width) = U::next_part(&data[lo..hi]);
                if !rune.is_some_and(char::is_whitespace) {
                    break;
                }
                lo += width;
            }
        }
        if end {
            while lo < hi {
                // A valid scalar at the end starts within the last MAX_WIDTH units.
                let from = lo.max(hi.saturating_sub(U::MAX_WIDTH));
                let whitespace = (from..hi).rev().find(|&at| {
                    let (rune, width) = U::next_part(&data[at..hi]);
                    width == hi - at && rune.is_some_and(char::is_whitespace)
                });
                match whitespace {
                    Some(at) => hi = at,
                    None => break,
                }
            }
        }
        lo..hi
    }

    pub(crate) fn trim_units<U: TextUnit>(data: &[U], start: bool, end: bool) -> &[U] {
        &data[trim_bounds(data, start, end)]
    }

    pub(crate) fn trim_text8(data: &str, start: bool, end: bool) -> &str {
        &data[trim_bounds(data.as_bytes(), start, end)]
    }

    fn advance_match<U: Eq>(pattern: &[U], prefix: &[usize], mut matched: usize, unit: &U) -> usize {
        while matched > 0 && pattern[matched] != *unit {
            matched = prefix[matched - 1];
        }
        if pattern[matched] == *unit {
            matched += 1;
        }
        matched
    }

    fn each_part<U: TextUnit>(mut data: &[U], sep: &[U], mut part: impl FnMut(&[U])) {
        if sep.is_empty() {
            part(&data[..0]);
            while !data.is_empty() {
                let (_, width) = U::next_part(data);
                part(&data[..width]);
                data = &data[width..];
            }
            part(data);
            return;
        }
        if sep.len() == 1 {
            data.split(|unit| *unit == sep[0]).for_each(part);
            return;
        }
        if sep.len() > data.len() {
            part(data);
            return;
        }

        // Prefix lengths let both operations search for a literal in one pass.
        let mut prefix = vec![0; sep.len()];
        for i in 1..sep.len() {
            prefix[i] = advance_match(sep, &prefix, prefix[i - 1], &sep[i]);
        }
        let mut start = 0;
        let mut matched = 0;
        for (i, unit) in data.iter().enumerate() {
            matched = advance_match(sep, &prefix, matched, unit);
            if matched == sep.len() {
                let end = i + 1;
                part(&data[start..end - sep.len()]);
                start = end;
                matched = 0;
            }
        }
        part(&data[start..]);
    }

    pub(crate) fn split_units<U: TextUnit, T>(data: &[U], sep: &[U], mut build: impl FnMut(&[U]) -> T) -> Vec<T> {
        let mut parts = Vec::new();
        each_part(data, sep, |part| parts.push(build(part)));
        parts
    }

    pub(crate) fn replace_units<U: TextUnit>(data: &[U], from: &[U], to: &[U]) -> Vec<U> {
        let mut result = Vec::with_capacity(data.len());
        let mut first = true;
        each_part(data, from, |part| {
            if !first {
                result.extend_from_slice(to);
            }
            result.extend_from_slice(part);
            first = false;
        });
        result
    }
`

const textDecodeRuntime = `
    pub(crate) fn strict8(data: &[u8]) -> Result<String, String> {
        std::str::from_utf8(data).map(str::to_owned).map_err(|err| {
            let why = if err.error_len().is_none() { "incompleta" } else { "inválida" };
            format!("secuencia UTF-8 {why} en la posición {}", err.valid_up_to())
        })
    }

    pub(crate) fn strict16(data: &[u16]) -> Result<Utf16, String> {
        let mut at = 0;
        while at < data.len() {
            let (rune, width) = u16::next_part(&data[at..]);
            if rune.is_none() {
                let why = if data[at] <= 0xDBFF {
                    "sustituto alto sin sustituto bajo"
                } else {
                    "sustituto bajo sin sustituto alto"
                };
                return Err(format!("UTF-16 inválido en la posición {at}: {why}"));
            }
            at += width;
        }
        Ok(Utf16(data.iter().copied().map(u16::to_ne_bytes).collect()))
    }

    pub(crate) fn strict32(data: &[u32]) -> Result<Utf32, String> {
        for (at, &unit) in data.iter().enumerate() {
            if char::from_u32(unit).is_none() {
                let why = if unit > 0x10FFFF { "valor mayor que U+10FFFF" } else { "sustituto UTF-16" };
                return Err(format!("UTF-32 inválido en la posición {at}: {why}"));
            }
        }
        Ok(Utf32(data.iter().copied().map(u32::to_ne_bytes).collect()))
    }

    fn repair<U: TextUnit>(data: &[U], mut write: impl FnMut(char)) -> Option<String> {
        let mut at = 0;
        let mut first = None;
        let mut count = 0;
        while at < data.len() {
            let (rune, width) = U::next_part(&data[at..]);
            if rune.is_none() {
                first.get_or_insert(at);
                count += 1;
            }
            write(rune.unwrap_or(char::REPLACEMENT_CHARACTER));
            at += width;
        }
        first.map(|at| if count == 1 {
            format!("se reemplazó 1 tramo inválido; el primero en la posición {at}")
        } else {
            format!("se reemplazaron {count} tramos inválidos; el primero en la posición {at}")
        })
    }

    pub(crate) fn repair8(data: &[u8]) -> (String, Option<String>) {
        let mut value = String::with_capacity(data.len());
        let warning = repair(data, |rune| value.push(rune));
        (value, warning)
    }

    pub(crate) fn repair16(data: &[u16]) -> (Utf16, Option<String>) {
        let mut value = Vec::with_capacity(data.len());
        let warning = repair(data, |rune| value.extend(rune.encode_utf16(&mut [0; 2]).iter().copied().map(u16::to_ne_bytes)));
        (Utf16(value), warning)
    }
`
