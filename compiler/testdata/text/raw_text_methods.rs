#![forbid(unsafe_code)]
// Generado por zer desde raw_text_methods.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait>;
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait;
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait;
    fn errmsg(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn clone(&self) -> Self { self.__zr_clone_error() }
}
impl ZrErrorTrait for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait> { ZrErrorTrait::__zr_clone_error(&**self) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { &**self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { &mut **self }
    fn errmsg(&self) -> String { ZrErrorTrait::errmsg(&**self) }
}
pub(crate) type ZrError = ::std::boxed::Box<dyn ZrErrorTrait>;
#[derive(Clone)]
struct ZrBasicError(String);
impl ZrErrorTrait for ZrBasicError {
    fn __zr_clone_error(&self) -> ZrError { ::std::boxed::Box::new(self.clone()) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { self }
    fn errmsg(&self) -> String { self.0.clone() }
}
impl ::std::convert::From<String> for ZrError {
    fn from(message: String) -> Self { ::std::boxed::Box::new(ZrBasicError(message)) }
}
impl ::std::fmt::Display for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { f.write_str(&self.errmsg()) }
}
impl ::std::fmt::Debug for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { ::std::fmt::Display::fmt(self, f) }
}

mod __zr_text {

    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub(crate) struct Utf16(pub(crate) Vec<[u8; 2]>);
    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub(crate) struct Utf32(pub(crate) Vec<[u8; 4]>);
    impl std::ops::Deref for Utf16 { type Target = [[u8; 2]]; fn deref(&self) -> &[[u8; 2]] { &self.0 } }
    impl std::ops::Deref for Utf32 { type Target = [[u8; 4]]; fn deref(&self) -> &[[u8; 4]] { &self.0 } }
    // Wide units are stored as native byte arrays so byte views borrow the same buffer.
    fn decode16(unit: &[u8; 2]) -> u16 { u16::from_ne_bytes(*unit) }
    fn decode32(unit: &[u8; 4]) -> char { char::from_u32(u32::from_ne_bytes(*unit)).expect("invalid UTF-32") }
    fn encode32(rune: char) -> [u8; 4] { (rune as u32).to_ne_bytes() }
    pub(crate) fn units<S: Source + ?Sized>(source: &S) -> impl Iterator<Item=S::Unit> + '_ {
        (0..source.unit_len()).map(move |i| source.unit_at(i))
    }

    pub(crate) trait Source {
        type Unit: Copy + std::fmt::Display + PartialEq;
        type View: Source<Unit=Self::Unit> + ?Sized;
        fn text(&self) -> String;
        fn unit_at(&self, index: usize) -> Self::Unit;
        fn unit_len(&self) -> usize;
        fn runes(&self)->Runes<'_>;
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View;
        fn text_trim(&self,start:bool,end:bool)->&Self::View;
    }
    impl Source for str {
        type Unit=u8;type View=str;
        fn text(&self)->String {self.to_string()}
        fn unit_at(&self, index: usize) -> u8 { self.as_bytes()[index] }
        fn unit_len(&self) -> usize { self.len() }
        fn runes(&self)->Runes<'_> {Runes::from8(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice8(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {match(start,end){(true,true)=>(self).trim(),(true,false)=>(self).trim_start(),_=>(self).trim_end()}}
    }
    impl Source for String {
        type Unit=u8;type View=str;
        fn text(&self)->String {self.clone()}
        fn unit_at(&self, index: usize) -> u8 { self.as_bytes()[index] }
        fn unit_len(&self) -> usize { self.len() }
        fn runes(&self)->Runes<'_> {Runes::from8(self.as_str())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice8(self.as_str(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {match(start,end){(true,true)=>(self.as_str()).trim(),(true,false)=>(self.as_str()).trim_start(),_=>(self.as_str()).trim_end()}}
    }
    impl Source for [[u8; 2]] {
        type Unit=u16;type View=[[u8; 2]];
        fn text(&self)->String {self.runes().collect()}
        fn unit_at(&self, index: usize) -> u16 { decode16(&self[index]) }
        fn unit_len(&self) -> usize { self.len() }
        fn runes(&self)->Runes<'_> {Runes::from16(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice16(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim16(self,start,end)}
    }
    impl Source for [[u8; 4]] {
        type Unit=char;type View=[[u8; 4]];
        fn text(&self)->String {self.runes().collect()}
        fn unit_at(&self, index: usize) -> char { decode32(&self[index]) }
        fn unit_len(&self) -> usize { self.len() }
        fn runes(&self)->Runes<'_> {Runes::from32(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice32(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim32(self,start,end)}
    }
    impl Source for Utf16 {
        type Unit=u16;type View=[[u8; 2]];
        fn text(&self)->String {self.0.as_slice().text()}
        fn unit_at(&self, index: usize) -> u16 { decode16(&self.0[index]) }
        fn unit_len(&self) -> usize { self.0.len() }
        fn runes(&self)->Runes<'_> {Runes::from16(self.0.as_slice())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice16(self.0.as_slice(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim16(self.0.as_slice(),start,end)}
    }
    impl Source for Utf32 {
        type Unit=char;type View=[[u8; 4]];
        fn text(&self)->String {self.0.as_slice().text()}
        fn unit_at(&self, index: usize) -> char { decode32(&self.0[index]) }
        fn unit_len(&self) -> usize { self.0.len() }
        fn runes(&self)->Runes<'_> {Runes::from32(self.0.as_slice())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice32(self.0.as_slice(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim32(self.0.as_slice(),start,end)}
    }
    pub(crate) trait Utf: Source + Clone {
        fn from_text(s:&str)->Self;
        fn text_push(&mut self,s:&str);
        fn text_pop(&mut self)->Option<char>;
        fn text_cap(&self)->usize;
        fn text_clear(&mut self);
        fn text_reserve(&mut self,n:usize);
        fn text_set(&mut self,i:usize,v:Self::Unit);
    }
    impl Utf for String {
        fn from_text(s:&str)->Self {s.to_string()}
        fn text_push(&mut self,s:&str){push8(self,s)}
        fn text_pop(&mut self)->Option<char>{pop8(self)}
        fn text_cap(&self)->usize{self.capacity()}
        fn text_clear(&mut self){self.clear()}
        fn text_reserve(&mut self,n:usize){self.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set8(self,i,v)}
    }
    impl Utf for Utf16 {
        fn from_text(s:&str)->Self {Self(s.encode_utf16().map(u16::to_ne_bytes).collect())}
        fn text_push(&mut self,s:&str){push16(self,s)}
        fn text_pop(&mut self)->Option<char>{pop16(self)}
        fn text_cap(&self)->usize{self.0.capacity()}
        fn text_clear(&mut self){self.0.clear()}
        fn text_reserve(&mut self,n:usize){self.0.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set16(self,i,v)}
    }
    impl Utf for Utf32 {
        fn from_text(s:&str)->Self {Self(s.chars().map(encode32).collect())}
        fn text_push(&mut self,s:&str){push32(self,s)}
        fn text_pop(&mut self)->Option<char>{pop32(self)}
        fn text_cap(&self)->usize{self.0.capacity()}
        fn text_clear(&mut self){self.0.clear()}
        fn text_reserve(&mut self,n:usize){self.0.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set32(self,i,v)}
    }
    impl std::fmt::Display for Utf16 { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"{}",self.text()) } }
    impl std::fmt::Display for Utf32 { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"{}",self.text()) } }
    fn boundary16(s:&[[u8; 2]],i:usize)->bool { i<=s.len() && (i==0 || i==s.len() || !(0xDC00..=0xDFFF).contains(&decode16(&s[i]))) }
    pub(crate) fn slice8(s:&str,lo:usize,hi:Option<usize>)->&str { &s[lo..hi.unwrap_or(s.len())] }
    pub(crate) fn slice16(s:&[[u8; 2]],lo:usize,hi:Option<usize>)->&[[u8; 2]] { let hi=hi.unwrap_or(s.len()); assert!(boundary16(s,lo)&&boundary16(s,hi),"character boundary"); &s[lo..hi] }
    pub(crate) fn slice32(s:&[[u8; 4]],lo:usize,hi:Option<usize>)->&[[u8; 4]] { &s[lo..hi.unwrap_or(s.len())] }
    pub(crate) fn trim16(s:&[[u8; 2]],start:bool,end:bool)->&[[u8; 2]] { let text=s.text(); let trimmed=match(start,end){(true,true)=>text.trim(),(true,false)=>text.trim_start(),_=>text.trim_end()}; let lo=text[..text.len()-text.trim_start().len()].encode_utf16().count(); let lo=if start{lo}else{0}; &s[lo..lo+trimmed.encode_utf16().count()] }
    pub(crate) fn trim32(s:&[[u8; 4]],start:bool,end:bool)->&[[u8; 4]] { let mut lo=0;let mut hi=s.len();if start{while lo<hi&&decode32(&s[lo]).is_whitespace(){lo+=1}}if end{while hi>lo&&decode32(&s[hi-1]).is_whitespace(){hi-=1}} &s[lo..hi] }
    pub(crate) fn push8(s:&mut String,t:&str){s.push_str(t)}
    pub(crate) fn push16(s:&mut Utf16,t:&str){s.0.extend(t.encode_utf16().map(u16::to_ne_bytes))}
    pub(crate) fn push32(s:&mut Utf32,t:&str){s.0.extend(t.chars().map(encode32))}
    pub(crate) fn pop8(s:&mut String)->Option<char>{s.pop()}
    pub(crate) fn pop16(s:&mut Utf16)->Option<char>{let c=s.runes().last()?;s.0.truncate(s.0.len()-c.len_utf16());Some(c)}
    pub(crate) fn pop32(s:&mut Utf32)->Option<char>{s.0.pop().as_ref().map(decode32)}
    pub(crate) fn set8(s:&mut String,i:usize,v:u8){assert!(s.is_char_boundary(i)&&s.is_char_boundary(i+1)&&v.is_ascii(),"character boundary");s.replace_range(i..i+1,std::str::from_utf8(&[v]).unwrap())}
    pub(crate) fn set16(s:&mut Utf16,i:usize,v:u16){assert!(i<s.len()&&boundary16(s,i)&&boundary16(s,i+1)&&!(0xD800..=0xDFFF).contains(&v),"character boundary");s.0[i]=v.to_ne_bytes()}
    pub(crate) fn set32(s:&mut Utf32,i:usize,v:char){s.0[i]=encode32(v)}
    type Unit16Iter<'a> = std::iter::Map<std::slice::Iter<'a, [u8; 2]>, fn(&[u8; 2]) -> u16>;
    type Rune32Iter<'a> = std::iter::Map<std::slice::Iter<'a, [u8; 4]>, fn(&[u8; 4]) -> char>;
    #[derive(Clone)]
    pub(crate) enum Runes<'a> {
        U8(std::str::Chars<'a>),
        U16(std::char::DecodeUtf16<Unit16Iter<'a>>),
        U32(Rune32Iter<'a>),
    }
    impl<'a> Runes<'a> {
        pub(crate) fn from8(s: &'a str) -> Self { Self::U8(s.chars()) }
        pub(crate) fn from16(s: &'a [[u8; 2]]) -> Self { Self::U16(std::char::decode_utf16(s.iter().map(decode16 as fn(&[u8; 2]) -> u16))) }
        pub(crate) fn from32(s: &'a [[u8; 4]]) -> Self { Self::U32(s.iter().map(decode32)) }
    }
    impl Iterator for Runes<'_> {
        type Item = char;
        fn next(&mut self) -> Option<char> {
            match self {
                Self::U8(iter) => iter.next(),
                Self::U16(iter) => iter.next().map(|c| c.expect("invalid UTF-16")),
                Self::U32(iter) => iter.next(),
            }
        }
    }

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
}

mod zr_rt {
    pub(super) struct Failure { pub message: ::std::string::String }
    pub(super) fn fail(message: &str) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string() })
    }
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        super::ZrError::from(message(payload.as_ref()))
    }
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        if let Some(e) = payload.downcast_ref::<Failure>() { return e.message.clone(); }
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
}

fn utf8Of(datos: &[u8]) -> String {
    let (s, e) = (match crate::__zr_text::strict8(&(datos)[..]).map_err(ZrError::from) { ::std::result::Result::Ok(__zr_value_0) => (Some(__zr_value_0), None), ::std::result::Result::Err(__zr_error_1) => (None, Some(__zr_error_1)) });
    if !(e).is_some() {
        return (s).unwrap();
    }
    crate::zr_rt::fail(&("UTF-8 inesperadamente inválido").to_string());
}

fn utf16Of(datos: &[u16]) -> crate::__zr_text::Utf16 {
    let (s, e) = (match crate::__zr_text::strict16(&(datos)[..]).map_err(ZrError::from) { ::std::result::Result::Ok(__zr_value_2) => (Some(__zr_value_2), None), ::std::result::Result::Err(__zr_error_3) => (None, Some(__zr_error_3)) });
    if !(e).is_some() {
        return (s).unwrap();
    }
    crate::zr_rt::fail(&("UTF-16 inesperadamente inválido").to_string());
}

fn broken8() {
    let datos: Vec<u8> = vec![32u8, 226u8, 128u8, 131u8, 195u8, 44u8, 128u8, 32u8];
    let vista = crate::__zr_text::trim_units(&(&(&(datos))[(0) as usize..(8) as usize])[..], true, true);
    println!("utf8 trim {} {} {}", ((vista).len()), (vista)[(0) as usize], (vista)[(2) as usize]);
    println!("utf8 extremos {} {}", (&(vista)[..]).starts_with(&(&(vec![195u8]))[..]), (&(vista)[..]).ends_with(&(&(vec![128u8]))[..]));
    let partes: Vec<Vec<u8>> = crate::__zr_text::split_units(&(vista)[..], (",").as_bytes(), |__zr_tmp_4| __zr_tmp_4.to_vec());
    println!("utf8 split {} {} {}", ((partes).len()), ((partes)[(0) as usize])[(0) as usize], ((partes)[(1) as usize])[(0) as usize]);
    let reemplazo: Vec<u8> = crate::__zr_text::replace_units(&(vista)[..], &(&(vec![195u8]))[..], ("ñ").as_bytes());
    println!("utf8 replace {} {} {} {}", ((reemplazo).len()), (reemplazo)[(0) as usize], (reemplazo)[(1) as usize], (reemplazo)[(3) as usize]);
}

fn broken16() {
    let datos: Vec<u16> = vec![32u16, 8195u16, 55357u16, 44u16, 56832u16, 32u16];
    let vista = crate::__zr_text::trim_units(&(&(&(datos))[(0) as usize..(6) as usize])[..], true, true);
    println!("utf16 trim {} {} {}", ((vista).len()), (vista)[(0) as usize], (vista)[(2) as usize]);
    println!("utf16 extremos {} {}", (&(vista)[..]).starts_with(&(&(vec![55357u16]))[..]), (&(vista)[..]).ends_with(&(&(vec![56832u16]))[..]));
    let partes: Vec<Vec<u16>> = crate::__zr_text::split_units(&(vista)[..], &(&(vec![44u16]))[..], |__zr_tmp_5| __zr_tmp_5.to_vec());
    println!("utf16 split {} {} {}", ((partes).len()), ((partes)[(0) as usize])[(0) as usize], ((partes)[(1) as usize])[(0) as usize]);
    let reemplazo: Vec<u16> = crate::__zr_text::replace_units(&(vista)[..], &(&(vec![55357u16]))[..], &crate::__zr_text::units((&[const { 55357u16.to_ne_bytes() }, const { 56832u16.to_ne_bytes() }][..])).collect::<::std::vec::Vec<u16>>());
    println!("utf16 replace {} {} {} {}", ((reemplazo).len()), (reemplazo)[(0) as usize], (reemplazo)[(1) as usize], (reemplazo)[(3) as usize]);
}

fn valid8() {
    let s: String = String::from(" ñ,😀 ");
    let datos: Vec<u8> = (&s).as_bytes().to_vec();
    println!("válido utf8 trim {}", ((&utf8Of(crate::__zr_text::trim_units(&(&(datos))[..], true, true))).to_string() == (crate::__zr_text::trim_text8(&s, true, true)).to_string()));
    println!("válido utf8 extremos {} {}", (&(&(datos))[..]).starts_with((" ").as_bytes()) == ((&s).as_bytes()).starts_with((" ").as_bytes()), (&(&(datos))[..]).ends_with((" ").as_bytes()) == ((&s).as_bytes()).ends_with((" ").as_bytes()));
    println!("válido utf8 replace {}", ((&utf8Of(&(crate::__zr_text::replace_units(&(&(datos))[..], ("").as_bytes(), ("|").as_bytes())))).to_string() == (&::std::string::String::from_utf8(crate::__zr_text::replace_units((&s).as_bytes(), ("").as_bytes(), ("|").as_bytes())).expect("valid UTF-8")).to_string()));
    let partes: Vec<Vec<u8>> = crate::__zr_text::split_units(&(&(datos))[..], (",").as_bytes(), |__zr_tmp_6| __zr_tmp_6.to_vec());
    let esperadas: Vec<String> = crate::__zr_text::split_units((&s).as_bytes(), (",").as_bytes(), |__zr_tmp_7| ::std::string::String::from_utf8(__zr_tmp_7.to_vec()).expect("valid UTF-8"));
    println!("válido utf8 split {} {} {}", ((partes).len()) == ((esperadas).len()), ((&utf8Of(&((partes)[(0) as usize]))).to_string() == (((esperadas)[(0) as usize]).as_str()).to_string()), ((&utf8Of(&((partes)[(1) as usize]))).to_string() == (((esperadas)[(1) as usize]).as_str()).to_string()));
    let repetido: Vec<u8> = ("aaabaaa").as_bytes().to_vec();
    let bordes: Vec<Vec<u8>> = crate::__zr_text::split_units(&(&(repetido))[..], ("aab").as_bytes(), |__zr_tmp_8| __zr_tmp_8.to_vec());
    println!("coincidencias [{}] [{}] [{}]", utf8Of(&((bordes)[(0) as usize])), utf8Of(&((bordes)[(1) as usize])), utf8Of(&(crate::__zr_text::replace_units(&(&(repetido))[..], ("aa").as_bytes(), ("x").as_bytes()))));
}

fn valid16() {
    let s: crate::__zr_text::Utf16 = crate::__zr_text::Utf16((&[const { 8195u16.to_ne_bytes() }, const { 241u16.to_ne_bytes() }, const { 44u16.to_ne_bytes() }, const { 55357u16.to_ne_bytes() }, const { 56832u16.to_ne_bytes() }, const { 32u16.to_ne_bytes() }]).to_vec());
    let datos: Vec<u16> = vec![8195u16, 241u16, 44u16, 55357u16, 56832u16, 32u16];
    let inicio: crate::__zr_text::Utf16 = crate::__zr_text::Utf16((&[const { 8195u16.to_ne_bytes() }]).to_vec());
    println!("válido utf16 trim {}", (crate::__zr_text::Source::text(&utf16Of(crate::__zr_text::trim_units(&(&(datos))[..], true, true))) == crate::__zr_text::Source::text(crate::__zr_text::trim_units(&(&s[..])[..], true, true))));
    println!("válido utf16 extremos {} {}", (&(&(datos))[..]).starts_with(&crate::__zr_text::units((&inicio[..])).collect::<::std::vec::Vec<u16>>()) == (&(&s[..])[..]).starts_with(&(&inicio[..])[..]), (&(&(datos))[..]).ends_with(&crate::__zr_text::units((&[const { 32u16.to_ne_bytes() }][..])).collect::<::std::vec::Vec<u16>>()) == (&(&s[..])[..]).ends_with(&(&[const { 32u16.to_ne_bytes() }][..])[..]));
    println!("válido utf16 replace {}", (crate::__zr_text::Source::text(&utf16Of(&(crate::__zr_text::replace_units(&(&(datos))[..], &crate::__zr_text::units((&[const { 44u16.to_ne_bytes() }][..])).collect::<::std::vec::Vec<u16>>(), &crate::__zr_text::units((&[const { 47u16.to_ne_bytes() }][..])).collect::<::std::vec::Vec<u16>>())))) == crate::__zr_text::Source::text(&(crate::__zr_text::Utf16(crate::__zr_text::replace_units(&(&s[..])[..], &(&[const { 44u16.to_ne_bytes() }][..])[..], &(&[const { 47u16.to_ne_bytes() }][..])[..]))))));
    let partes: Vec<Vec<u16>> = crate::__zr_text::split_units(&(&(datos))[..], &crate::__zr_text::units(((&[] as &[[u8; 2]]))).collect::<::std::vec::Vec<u16>>(), |__zr_tmp_9| __zr_tmp_9.to_vec());
    let esperadas: Vec<crate::__zr_text::Utf16> = crate::__zr_text::split_units(&(&s[..])[..], &((&[] as &[[u8; 2]]))[..], |__zr_tmp_10| crate::__zr_text::Utf16(__zr_tmp_10.to_vec()));
    println!("válido utf16 split {} {} {}", ((partes).len()) == ((esperadas).len()), (crate::__zr_text::Source::text(&utf16Of(&((partes)[(4) as usize]))) == crate::__zr_text::Source::text(&((esperadas)[(4) as usize]))), ((&((partes)[(4) as usize])).len()));
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    broken8();
    broken16();
    valid8();
    valid16();
    let fijo: [u8; 5] = [32u8, 195u8, 177u8, 44u8, 32u8];
    println!("fijo [{}] [{}]", utf8Of(crate::__zr_text::trim_units(&(&(fijo))[..], true, true)), utf8Of(&(crate::__zr_text::replace_units(&(&(fijo))[..], (",").as_bytes(), ("!").as_bytes()))));
}
