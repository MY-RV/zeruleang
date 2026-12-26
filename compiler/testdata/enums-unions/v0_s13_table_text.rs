#![forbid(unsafe_code)]
// Generado por zer desde v0_s13_table_text.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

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
}

mod zr_rt {
    ::std::thread_local! {
        static CURRENT_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) };
        static PANIC_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) };
    }
    static NEXT_ORIGIN: ::std::sync::atomic::AtomicU64 = ::std::sync::atomic::AtomicU64::new(1);
    pub(super) fn origin() -> u64 { NEXT_ORIGIN.fetch_add(1, ::std::sync::atomic::Ordering::Relaxed) }
    ::std::thread_local! { static ARROW_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) }; }
    pub(super) fn arrow_origin() -> Option<u64> { ARROW_ORIGIN.with(|c| c.take()) }
    pub(super) fn checked_arrow<T>(origin: u64, call: impl FnOnce() -> T) -> T {
        struct Restore(Option<u64>); impl Drop for Restore { fn drop(&mut self) { ARROW_ORIGIN.with(|c| c.set(self.0)); } }
        let _restore = Restore(ARROW_ORIGIN.with(|c| c.replace(Some(origin)))); call()
    }
    pub(super) struct Origin(Option<u64>);
    impl Origin {
        pub(super) fn enter(origin: Option<u64>) -> Self { Self(CURRENT_ORIGIN.with(|c| c.replace(origin))) }
    }
    impl Drop for Origin {
        fn drop(&mut self) { CURRENT_ORIGIN.with(|c| c.set(self.0)); }
    }
    pub(super) fn is_arithmetic_origin(payload: &(dyn ::std::any::Any + Send), origin: u64) -> bool {
        let native = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied());
        PANIC_ORIGIN.with(|p| p.get()) == Some(origin) && native.is_some_and(|message| {
            message.starts_with("attempt to ") && (message.ends_with("with overflow") || message.ends_with("by zero") || message.ends_with("divisor of zero"))
        })
    }
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        super::ZrError::from(message(payload.as_ref()))
    }
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| PANIC_ORIGIN.with(|p| p.set(CURRENT_ORIGIN.with(|c| c.get())))));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
}

#[derive(Clone, Copy)]
struct Picker {
    n: i32,
}

#[derive(Clone)]
struct __zr_Entry_data {
    label: Option<String>,
    wide: crate::__zr_text::Utf16,
    runes: crate::__zr_text::Utf32,
    nums: Vec<i32>,
}

#[derive(Clone)]
struct __zr_Labels_data {
    label: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Entry {
    A,
    B,
}
impl Entry {
    fn __zr_data_0_table() -> &'static [(Option<&'static str>, &'static [[u8; 2]], &'static [[u8; 4]], &'static [i32]); 2] {
        static DATA: [(Option<&'static str>, &'static [[u8; 2]], &'static [[u8; 4]], &'static [i32]); 2] = [
            (Some("yes"), &[const { 97u16.to_ne_bytes() }, const { 241u16.to_ne_bytes() }, const { 111u16.to_ne_bytes() }], &[const { 241u32.to_ne_bytes() }, const { 128512u32.to_ne_bytes() }], &[3, 4]),
            (None, &[], &[], &[]),
        ];
        &DATA
    }
    fn __zr_data_0(self) -> __zr_Entry_data {
        __zr_Entry_data { label: ((Self::__zr_data_0_table()[self as usize]).0).as_ref().map(|__zr_item_4| ((*__zr_item_4)).to_owned()), wide: crate::__zr_text::Utf16(((Self::__zr_data_0_table()[self as usize]).1).to_vec()), runes: crate::__zr_text::Utf32(((Self::__zr_data_0_table()[self as usize]).2).to_vec()), nums: ((Self::__zr_data_0_table()[self as usize]).3).iter().map(|__zr_item_5| (*__zr_item_5)).collect() }
    }
    fn __zr_values_1() -> &'static [Self; 2] {
        &[Self::A, Self::B]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            "B" => (Some(Self::B), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Entry")))),
        }
    }
    fn __zr_from_value_3(value: &__zr_Entry_data) -> (Option<Self>, Option<ZrError>) {
        if match ((value.label).as_ref(), (Self::__zr_data_0_table()[0]).0) { (Some(a), Some(b)) => (*a) == b, (None, None) => true, _ => false } && &(value.wide).0[..] == (Self::__zr_data_0_table()[0]).1 && &(value.runes).0[..] == (Self::__zr_data_0_table()[0]).2 && value.nums.len() == ((Self::__zr_data_0_table()[0]).3).len() && value.nums.iter().zip(((Self::__zr_data_0_table()[0]).3).iter()).all(|(a, b)| (*a) == (*b)) { return (Some(Self::A), None); }
        if match ((value.label).as_ref(), (Self::__zr_data_0_table()[1]).0) { (Some(a), Some(b)) => (*a) == b, (None, None) => true, _ => false } && &(value.wide).0[..] == (Self::__zr_data_0_table()[1]).1 && &(value.runes).0[..] == (Self::__zr_data_0_table()[1]).2 && value.nums.len() == ((Self::__zr_data_0_table()[1]).3).len() && value.nums.iter().zip(((Self::__zr_data_0_table()[1]).3).iter()).all(|(a, b)| (*a) == (*b)) { return (Some(Self::B), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Entry"))))
    }
    fn __zr_from_value_3_static(value: &(Option<&'static str>, &'static [[u8; 2]], &'static [[u8; 4]], &'static [i32])) -> (Option<Self>, Option<ZrError>) {
        if (match (((*value)).0, (Self::__zr_data_0_table()[0]).0) { (Some(a), Some(b)) => a == b, (None, None) => true, _ => false }) && ((*value)).1 == (Self::__zr_data_0_table()[0]).1 && ((*value)).2 == (Self::__zr_data_0_table()[0]).2 && (((*value)).3).len() == ((Self::__zr_data_0_table()[0]).3).len() && (((*value)).3).iter().zip(((Self::__zr_data_0_table()[0]).3).iter()).all(|(a, b)| (*a) == (*b)) { return (Some(Self::A), None); }
        if (match (((*value)).0, (Self::__zr_data_0_table()[1]).0) { (Some(a), Some(b)) => a == b, (None, None) => true, _ => false }) && ((*value)).1 == (Self::__zr_data_0_table()[1]).1 && ((*value)).2 == (Self::__zr_data_0_table()[1]).2 && (((*value)).3).len() == ((Self::__zr_data_0_table()[1]).3).len() && (((*value)).3).iter().zip(((Self::__zr_data_0_table()[1]).3).iter()).all(|(a, b)| (*a) == (*b)) { return (Some(Self::B), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Entry"))))
    }
}
impl ::std::fmt::Display for Entry {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::A => "A",
            Self::B => "B",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Labels {
    First,
    Second,
}
impl Labels {
    fn __zr_data_6_table() -> &'static [(&'static str,); 2] {
        static DATA: [(&'static str,); 2] = [
            ("x",),
            ("y",),
        ];
        &DATA
    }
    fn __zr_data_6(self) -> __zr_Labels_data {
        __zr_Labels_data { label: ((Self::__zr_data_6_table()[self as usize]).0).to_owned() }
    }
    fn __zr_values_7() -> &'static [Self; 2] {
        &[Self::First, Self::Second]
    }
    fn __zr_from_key_8(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "First" => (Some(Self::First), None),
            "Second" => (Some(Self::Second), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Labels")))),
        }
    }
    fn __zr_from_value_9(value: &__zr_Labels_data) -> (Option<Self>, Option<ZrError>) {
        if value.label == (Self::__zr_data_6_table()[0]).0 { return (Some(Self::First), None); }
        if value.label == (Self::__zr_data_6_table()[1]).0 { return (Some(Self::Second), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Labels"))))
    }
    fn __zr_from_value_9_static(value: &(&'static str,)) -> (Option<Self>, Option<ZrError>) {
        if ((*value)).0 == (Self::__zr_data_6_table()[0]).0 { return (Some(Self::First), None); }
        if ((*value)).0 == (Self::__zr_data_6_table()[1]).0 { return (Some(Self::Second), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Labels"))))
    }
}
impl ::std::fmt::Display for Labels {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::First => "First",
            Self::Second => "Second",
        })
    }
}

impl Picker {
    fn pick(&mut self) -> Entry {
        let __zr_call_origin_10 = crate::zr_rt::arrow_origin();
        let __zr_origin_11 = crate::zr_rt::Origin::enter(__zr_call_origin_10);
        self.n += 1;
        return Entry::A;
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_12 = crate::zr_rt::arrow_origin();
    let __zr_origin_13 = crate::zr_rt::Origin::enter(__zr_call_origin_12);
    println!("{} {} {} {}", ((Entry::__zr_data_0_table()[(Entry::A) as usize]).0).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), crate::__zr_text::Source::text((Entry::__zr_data_0_table()[(Entry::A) as usize]).1), crate::__zr_text::Source::text((Entry::__zr_data_0_table()[(Entry::A) as usize]).2), ((Entry::__zr_data_0_table()[(Entry::A) as usize]).3)[(1) as usize]);
    println!("{} {}", crate::__zr_text::Source::unit_at((Entry::__zr_data_0_table()[(Entry::A) as usize]).1, (1) as usize), crate::__zr_text::Source::unit_at((Entry::__zr_data_0_table()[(Entry::A) as usize]).2, (1) as usize));
    let (value, err) = Entry::__zr_from_value_3_static(&(Entry::__zr_data_0_table()[(Entry::A) as usize]));
    if !(err).is_some() {
        println!("{}", (value).unwrap());
    }
    let data: __zr_Entry_data = { let __zr_entry_14 = &(Entry::__zr_data_0_table()[(Entry::B) as usize]); __zr_Entry_data { label: ((__zr_entry_14).0).as_ref().map(|__zr_item_15| ((*__zr_item_15)).to_owned()), wide: crate::__zr_text::Utf16(((__zr_entry_14).1).to_vec()), runes: crate::__zr_text::Utf32(((__zr_entry_14).2).to_vec()), nums: ((__zr_entry_14).3).iter().map(|__zr_item_16| (*__zr_item_16)).collect() } };
    let (other, otherErr) = Entry::__zr_from_value_3(&data);
    if !(otherErr).is_some() {
        println!("{}", (other).unwrap());
    }
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_18: {
                let (_, indexErr) = (match {
                    let __zr_origin_19 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_21 = crate::zr_rt::Origin::enter(Some(__zr_origin_19));
                        '__zr_blk_22: {
                            break '__zr_blk_22 ((Entry::__zr_data_0_table()[(Entry::A) as usize]).3)[(99) as usize];
                        }
                    })) {
                        Ok(__zr_tmp_23) => {
                            ::std::result::Result::Ok(__zr_tmp_23)
                        },
                        Err(__zr_tmp_24) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_24.as_ref(), __zr_origin_19) { ::std::panic::resume_unwind(__zr_tmp_24); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_24))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_25) => (Some(__zr_value_25), None), ::std::result::Result::Err(__zr_error_26) => (None, Some(__zr_error_26)) });
            }
        })) {
            Ok(__zr_tmp_27) => {
                __zr_tmp_27
            },
            Err(__zr_tmp_28) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_28);
                '__zr_blk_18: {
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    let mut picker: Picker = Picker { n: 0 };
    let picked: __zr_Entry_data = { let __zr_entry_29 = &(Entry::__zr_data_0_table()[(picker.pick()) as usize]); __zr_Entry_data { label: ((__zr_entry_29).0).as_ref().map(|__zr_item_30| ((*__zr_item_30)).to_owned()), wide: crate::__zr_text::Utf16(((__zr_entry_29).1).to_vec()), runes: crate::__zr_text::Utf32(((__zr_entry_29).2).to_vec()), nums: ((__zr_entry_29).3).iter().map(|__zr_item_31| (*__zr_item_31)).collect() } };
    println!("{} {}", picker.n, (picked.label).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (pickedCase, pickedErr) = Entry::__zr_from_value_3_static(&(Entry::__zr_data_0_table()[(picker.pick()) as usize]));
    if !(pickedErr).is_some() {
        println!("{} {}", picker.n, (pickedCase).unwrap());
    }
    let (second, secondErr) = Labels::__zr_from_value_9_static(&(Labels::__zr_data_6_table()[(Labels::Second) as usize]));
    if !(secondErr).is_some() {
        println!("{}", (second).unwrap());
    }
}
