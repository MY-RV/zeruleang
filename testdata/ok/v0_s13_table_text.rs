#![forbid(unsafe_code)]
// Generado por zer desde v0_s13_table_text.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

mod __zr_text {

    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub(crate) struct Utf16(pub(crate) Vec<u16>);
    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub(crate) struct Utf32(pub(crate) Vec<char>);
    impl std::ops::Deref for Utf16 { type Target = [u16]; fn deref(&self) -> &[u16] { &self.0 } }
    impl std::ops::Deref for Utf32 { type Target = [char]; fn deref(&self) -> &[char] { &self.0 } }
    pub(crate) trait Source {
        type Unit: Copy + std::fmt::Display + PartialEq;
        type View: Source<Unit=Self::Unit> + ?Sized;
        fn text(&self) -> String;
        fn units(&self) -> &[Self::Unit];
        fn unit_len(&self)->usize {self.units().len()}
        fn runes(&self)->Runes<'_>;
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View;
        fn text_trim(&self,start:bool,end:bool)->&Self::View;
        fn text_find(&self,needle:&str)->Option<usize>;
    }
    impl Source for str {
        type Unit=u8;type View=str;
        fn text(&self)->String {self.to_string()}
        fn units(&self)->&[Self::Unit] {(self).as_bytes()}
        fn runes(&self)->Runes<'_> {Runes::from8(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice8(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {match(start,end){(true,true)=>(self).trim(),(true,false)=>(self).trim_start(),_=>(self).trim_end()}}
        fn text_find(&self,needle:&str)->Option<usize> {(self).find(needle)}
    }
    impl Source for String {
        type Unit=u8;type View=str;
        fn text(&self)->String {self.clone()}
        fn units(&self)->&[Self::Unit] {(self.as_str()).as_bytes()}
        fn runes(&self)->Runes<'_> {Runes::from8(self.as_str())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice8(self.as_str(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {match(start,end){(true,true)=>(self.as_str()).trim(),(true,false)=>(self.as_str()).trim_start(),_=>(self.as_str()).trim_end()}}
        fn text_find(&self,needle:&str)->Option<usize> {(self.as_str()).find(needle)}
    }
    impl Source for [u16] {
        type Unit=u16;type View=[u16];
        fn text(&self)->String {String::from_utf16(self).expect("invalid UTF-16")}
        fn units(&self)->&[Self::Unit] {self}
        fn runes(&self)->Runes<'_> {Runes::from16(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice16(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim16(self,start,end)}
        fn text_find(&self,needle:&str)->Option<usize> {find16(self,needle)}
    }
    impl Source for [char] {
        type Unit=char;type View=[char];
        fn text(&self)->String {self.iter().collect()}
        fn units(&self)->&[Self::Unit] {self}
        fn runes(&self)->Runes<'_> {Runes::from32(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice32(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim32(self,start,end)}
        fn text_find(&self,needle:&str)->Option<usize> {find32(self,needle)}
    }
    impl Source for Utf16 {
        type Unit=u16;type View=[u16];
        fn text(&self)->String {self.0.as_slice().text()}
        fn units(&self)->&[Self::Unit] {self.0.as_slice()}
        fn runes(&self)->Runes<'_> {Runes::from16(self.0.as_slice())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice16(self.0.as_slice(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim16(self.0.as_slice(),start,end)}
        fn text_find(&self,needle:&str)->Option<usize> {find16(self.0.as_slice(),needle)}
    }
    impl Source for Utf32 {
        type Unit=char;type View=[char];
        fn text(&self)->String {self.0.as_slice().text()}
        fn units(&self)->&[Self::Unit] {self.0.as_slice()}
        fn runes(&self)->Runes<'_> {Runes::from32(self.0.as_slice())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice32(self.0.as_slice(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim32(self.0.as_slice(),start,end)}
        fn text_find(&self,needle:&str)->Option<usize> {find32(self.0.as_slice(),needle)}
    }
    pub(crate) trait Utf: Source + Clone {
        fn from_text(s:&str)->Self;
        fn text_push(&mut self,s:&str);
        fn text_pop(&mut self)->Option<char>;
        fn text_pop_start(&mut self)->Option<char>;
        fn text_pop_at(&mut self,i:usize)->char;
        fn text_cap(&self)->usize;
        fn text_clear(&mut self);
        fn text_reserve(&mut self,n:usize);
        fn text_set(&mut self,i:usize,v:Self::Unit);
    }
    impl Utf for String {
        fn from_text(s:&str)->Self {s.to_string()}
        fn text_push(&mut self,s:&str){push8(self,s)}
        fn text_pop(&mut self)->Option<char>{pop8(self)}
        fn text_pop_start(&mut self)->Option<char>{popStart8(self)}
        fn text_pop_at(&mut self,i:usize)->char{popAt8(self,i)}
        fn text_cap(&self)->usize{self.capacity()}
        fn text_clear(&mut self){self.clear()}
        fn text_reserve(&mut self,n:usize){self.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set8(self,i,v)}
    }
    impl Utf for Utf16 {
        fn from_text(s:&str)->Self {Self(s.encode_utf16().collect())}
        fn text_push(&mut self,s:&str){push16(self,s)}
        fn text_pop(&mut self)->Option<char>{pop16(self)}
        fn text_pop_start(&mut self)->Option<char>{popStart16(self)}
        fn text_pop_at(&mut self,i:usize)->char{popAt16(self,i)}
        fn text_cap(&self)->usize{self.0.capacity()}
        fn text_clear(&mut self){self.0.clear()}
        fn text_reserve(&mut self,n:usize){self.0.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set16(self,i,v)}
    }
    impl Utf for Utf32 {
        fn from_text(s:&str)->Self {Self(s.chars().collect())}
        fn text_push(&mut self,s:&str){push32(self,s)}
        fn text_pop(&mut self)->Option<char>{pop32(self)}
        fn text_pop_start(&mut self)->Option<char>{popStart32(self)}
        fn text_pop_at(&mut self,i:usize)->char{popAt32(self,i)}
        fn text_cap(&self)->usize{self.0.capacity()}
        fn text_clear(&mut self){self.0.clear()}
        fn text_reserve(&mut self,n:usize){self.0.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set32(self,i,v)}
    }
    impl std::fmt::Display for Utf16 { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"{}",self.text()) } }
    impl std::fmt::Display for Utf32 { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"{}",self.text()) } }
    fn boundary16(s:&[u16],i:usize)->bool { i<=s.len() && (i==0 || i==s.len() || !(0xDC00..=0xDFFF).contains(&s[i])) }
    pub(crate) fn slice8(s:&str,lo:usize,hi:Option<usize>)->&str { &s[lo..hi.unwrap_or(s.len())] }
    pub(crate) fn slice16(s:&[u16],lo:usize,hi:Option<usize>)->&[u16] { let hi=hi.unwrap_or(s.len()); assert!(boundary16(s,lo)&&boundary16(s,hi),"character boundary"); &s[lo..hi] }
    pub(crate) fn slice32(s:&[char],lo:usize,hi:Option<usize>)->&[char] { &s[lo..hi.unwrap_or(s.len())] }
    pub(crate) fn trim16(s:&[u16],start:bool,end:bool)->&[u16] { let text=s.text(); let trimmed=match(start,end){(true,true)=>text.trim(),(true,false)=>text.trim_start(),_=>text.trim_end()}; let lo=text[..text.len()-text.trim_start().len()].encode_utf16().count(); let lo=if start{lo}else{0}; &s[lo..lo+trimmed.encode_utf16().count()] }
    pub(crate) fn trim32(s:&[char],start:bool,end:bool)->&[char] { let mut lo=0;let mut hi=s.len();if start{while lo<hi&&s[lo].is_whitespace(){lo+=1}}if end{while hi>lo&&s[hi-1].is_whitespace(){hi-=1}} &s[lo..hi] }
    pub(crate) fn find16(s:&[u16],needle:&str)->Option<usize> {let text=s.text();text.find(needle).map(|i|text[..i].encode_utf16().count())}
    pub(crate) fn find32(s:&[char],needle:&str)->Option<usize> {let text=s.text();text.find(needle).map(|i|text[..i].chars().count())}
    pub(crate) fn push8(s:&mut String,t:&str){s.push_str(t)}
    pub(crate) fn push16(s:&mut Utf16,t:&str){s.0.extend(t.encode_utf16())}
    pub(crate) fn push32(s:&mut Utf32,t:&str){s.0.extend(t.chars())}
    pub(crate) fn pop8(s:&mut String)->Option<char>{s.pop()}
    pub(crate) fn pop16(s:&mut Utf16)->Option<char>{let c=std::char::decode_utf16(s.0.iter().copied()).last()?.expect("invalid UTF-16");s.0.truncate(s.0.len()-c.len_utf16());Some(c)}
    pub(crate) fn pop32(s:&mut Utf32)->Option<char>{s.0.pop()}
    pub(crate) fn popStart8(s:&mut String)->Option<char>{if s.is_empty(){None}else{Some(s.remove(0))}}
    pub(crate) fn popStart16(s:&mut Utf16)->Option<char>{if s.0.is_empty(){None}else{Some(popAt16(s,0))}}
    pub(crate) fn popStart32(s:&mut Utf32)->Option<char>{if s.0.is_empty(){None}else{Some(s.0.remove(0))}}
    pub(crate) fn popAt8(s:&mut String,i:usize)->char{s.remove(i)}
    pub(crate) fn popAt16(s:&mut Utf16,i:usize)->char{assert!(i<s.len()&&boundary16(s,i),"character boundary");let c=std::char::decode_utf16(s.0[i..].iter().copied()).next().unwrap().expect("invalid UTF-16");s.0.drain(i..i+c.len_utf16());c}
    pub(crate) fn popAt32(s:&mut Utf32,i:usize)->char{s.0.remove(i)}
    pub(crate) fn set8(s:&mut String,i:usize,v:u8){assert!(s.is_char_boundary(i)&&s.is_char_boundary(i+1)&&v.is_ascii(),"character boundary");s.replace_range(i..i+1,std::str::from_utf8(&[v]).unwrap())}
    pub(crate) fn set16(s:&mut Utf16,i:usize,v:u16){assert!(i<s.len()&&boundary16(s,i)&&boundary16(s,i+1)&&!(0xD800..=0xDFFF).contains(&v),"character boundary");s.0[i]=v}
    pub(crate) fn set32(s:&mut Utf32,i:usize,v:char){s.0[i]=v}
    #[derive(Clone)]
    pub(crate) enum Runes<'a>{U8(std::str::Chars<'a>),U16(std::char::DecodeUtf16<std::iter::Copied<std::slice::Iter<'a,u16>>>),U32(std::iter::Copied<std::slice::Iter<'a,char>>)}
    impl<'a> Runes<'a>{pub(crate) fn from8(s:&'a str)->Self{Self::U8(s.chars())}pub(crate) fn from16(s:&'a [u16])->Self{Self::U16(std::char::decode_utf16(s.iter().copied()))}pub(crate) fn from32(s:&'a [char])->Self{Self::U32(s.iter().copied())}}
    impl Iterator for Runes<'_>{type Item=char;fn next(&mut self)->Option<char>{match self{Self::U8(i)=>i.next(),Self::U16(i)=>i.next().map(|c|c.expect("invalid UTF-16")),Self::U32(i)=>i.next()}}}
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
    pub(super) fn is_origin(payload: &(dyn ::std::any::Any + Send), origin: u64) -> bool {
        PANIC_ORIGIN.with(|p| p.get()) == Some(origin)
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
struct __zr_Duplicate_data {
    label: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Entry {
    A,
    B,
}
impl Entry {
    fn __zr_data_0_table() -> &'static [(Option<&'static str>, &'static [u16], &'static [char], &'static [i32]); 2] {
        static DATA: [(Option<&'static str>, &'static [u16], &'static [char], &'static [i32]); 2] = [
            (Some("yes"), &[97u16, 241u16, 111u16], &['\u{f1}', '\u{1f600}'], &[3, 4]),
            (None, &[], &[], &[]),
        ];
        &DATA
    }
    fn __zr_data_0(self) -> __zr_Entry_data {
        __zr_Entry_data { label: ((Self::__zr_data_0_table()[self as usize]).0).map(|__zr_item_4| (__zr_item_4).to_owned()), wide: crate::__zr_text::Utf16(((Self::__zr_data_0_table()[self as usize]).1).to_vec()), runes: crate::__zr_text::Utf32(((Self::__zr_data_0_table()[self as usize]).2).to_vec()), nums: ((Self::__zr_data_0_table()[self as usize]).3).iter().map(|__zr_item_5| (*__zr_item_5)).collect() }
    }
    fn __zr_values_1() -> &'static [Self; 2] {
        &[Self::A, Self::B]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            "B" => (Some(Self::B), None),
            _ => (None, Some(ZrError { msg: String::from("key inválida para Entry") })),
        }
    }
    fn __zr_from_value_3(value: &__zr_Entry_data) -> (Option<Self>, Option<ZrError>) {
        if match ((value.label).as_ref(), (Self::__zr_data_0_table()[0]).0) { (Some(a), Some(b)) => (*a) == b, (None, None) => true, _ => false } && &(value.wide).0[..] == (Self::__zr_data_0_table()[0]).1 && &(value.runes).0[..] == (Self::__zr_data_0_table()[0]).2 && value.nums.len() == ((Self::__zr_data_0_table()[0]).3).len() && value.nums.iter().zip(((Self::__zr_data_0_table()[0]).3).iter()).all(|(a, b)| (*a) == (*b)) { return (Some(Self::A), None); }
        if match ((value.label).as_ref(), (Self::__zr_data_0_table()[1]).0) { (Some(a), Some(b)) => (*a) == b, (None, None) => true, _ => false } && &(value.wide).0[..] == (Self::__zr_data_0_table()[1]).1 && &(value.runes).0[..] == (Self::__zr_data_0_table()[1]).2 && value.nums.len() == ((Self::__zr_data_0_table()[1]).3).len() && value.nums.iter().zip(((Self::__zr_data_0_table()[1]).3).iter()).all(|(a, b)| (*a) == (*b)) { return (Some(Self::B), None); }
        (None, Some(ZrError { msg: String::from("valor inválido para Entry") }))
    }
    fn __zr_from_value_3_static(value: &(Option<&'static str>, &'static [u16], &'static [char], &'static [i32])) -> (Option<Self>, Option<ZrError>) {
        if (match (((*value)).0, (Self::__zr_data_0_table()[0]).0) { (Some(a), Some(b)) => a == b, (None, None) => true, _ => false }) && ((*value)).1 == (Self::__zr_data_0_table()[0]).1 && ((*value)).2 == (Self::__zr_data_0_table()[0]).2 && (((*value)).3).len() == ((Self::__zr_data_0_table()[0]).3).len() && (((*value)).3).iter().zip(((Self::__zr_data_0_table()[0]).3).iter()).all(|(a, b)| (*a) == (*b)) { return (Some(Self::A), None); }
        if (match (((*value)).0, (Self::__zr_data_0_table()[1]).0) { (Some(a), Some(b)) => a == b, (None, None) => true, _ => false }) && ((*value)).1 == (Self::__zr_data_0_table()[1]).1 && ((*value)).2 == (Self::__zr_data_0_table()[1]).2 && (((*value)).3).len() == ((Self::__zr_data_0_table()[1]).3).len() && (((*value)).3).iter().zip(((Self::__zr_data_0_table()[1]).3).iter()).all(|(a, b)| (*a) == (*b)) { return (Some(Self::B), None); }
        (None, Some(ZrError { msg: String::from("valor inválido para Entry") }))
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
enum Duplicate {
    First,
    Second,
}
impl Duplicate {
    fn __zr_data_6_table() -> &'static [(&'static str,); 2] {
        static DATA: [(&'static str,); 2] = [
            ("x",),
            ("x",),
        ];
        &DATA
    }
    fn __zr_data_6(self) -> __zr_Duplicate_data {
        __zr_Duplicate_data { label: ((Self::__zr_data_6_table()[self as usize]).0).to_owned() }
    }
    fn __zr_values_7() -> &'static [Self; 2] {
        &[Self::First, Self::Second]
    }
    fn __zr_from_key_8(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "First" => (Some(Self::First), None),
            "Second" => (Some(Self::Second), None),
            _ => (None, Some(ZrError { msg: String::from("key inválida para Duplicate") })),
        }
    }
    fn __zr_from_value_9(value: &__zr_Duplicate_data) -> (Option<Self>, Option<ZrError>) {
        if value.label == (Self::__zr_data_6_table()[0]).0 { return (Some(Self::First), None); }
        if value.label == (Self::__zr_data_6_table()[1]).0 { return (Some(Self::Second), None); }
        (None, Some(ZrError { msg: String::from("valor inválido para Duplicate") }))
    }
    fn __zr_from_value_9_static(value: &(&'static str,)) -> (Option<Self>, Option<ZrError>) {
        if ((*value)).0 == (Self::__zr_data_6_table()[0]).0 { return (Some(Self::First), None); }
        if ((*value)).0 == (Self::__zr_data_6_table()[1]).0 { return (Some(Self::Second), None); }
        (None, Some(ZrError { msg: String::from("valor inválido para Duplicate") }))
    }
}
impl ::std::fmt::Display for Duplicate {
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
    let (value, err) = Entry::__zr_from_value_3_static(&(Entry::__zr_data_0_table()[(Entry::A) as usize]));
    if !(err).is_some() {
        println!("{}", (value).unwrap());
    }
    let data: __zr_Entry_data = { let __zr_entry_14 = Entry::__zr_data_0_table()[(Entry::B) as usize]; __zr_Entry_data { label: ((__zr_entry_14).0).map(|__zr_item_15| (__zr_item_15).to_owned()), wide: crate::__zr_text::Utf16(((__zr_entry_14).1).to_vec()), runes: crate::__zr_text::Utf32(((__zr_entry_14).2).to_vec()), nums: ((__zr_entry_14).3).iter().map(|__zr_item_16| (*__zr_item_16)).collect() } };
    let (other, otherErr) = Entry::__zr_from_value_3(&data);
    if !(otherErr).is_some() {
        println!("{}", (other).unwrap());
    }
    let (_, indexErr) = {
        let __zr_origin_17 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_19 = crate::zr_rt::Origin::enter(Some(__zr_origin_17));
            '__zr_blk_20: {
                break '__zr_blk_20 ((Entry::__zr_data_0_table()[(Entry::A) as usize]).3)[(99) as usize];
            }
        })) {
            Ok(__zr_tmp_21) => {
                (Some(__zr_tmp_21), None)
            },
            Err(__zr_tmp_22) => {
                if !crate::zr_rt::is_origin(__zr_tmp_22.as_ref(), __zr_origin_17) { ::std::panic::resume_unwind(__zr_tmp_22); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_22.as_ref()) }))
            },
        }
    };
    println!("{}", (indexErr).is_some());
    let mut picker: Picker = Picker { n: 0 };
    let picked: __zr_Entry_data = { let __zr_entry_23 = Entry::__zr_data_0_table()[(picker.pick()) as usize]; __zr_Entry_data { label: ((__zr_entry_23).0).map(|__zr_item_24| (__zr_item_24).to_owned()), wide: crate::__zr_text::Utf16(((__zr_entry_23).1).to_vec()), runes: crate::__zr_text::Utf32(((__zr_entry_23).2).to_vec()), nums: ((__zr_entry_23).3).iter().map(|__zr_item_25| (*__zr_item_25)).collect() } };
    println!("{} {}", picker.n, (picked.label).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (pickedCase, pickedErr) = Entry::__zr_from_value_3_static(&(Entry::__zr_data_0_table()[(picker.pick()) as usize]));
    if !(pickedErr).is_some() {
        println!("{} {}", picker.n, (pickedCase).unwrap());
    }
    let (first, firstErr) = Duplicate::__zr_from_value_9_static(&(Duplicate::__zr_data_6_table()[(Duplicate::Second) as usize]));
    if !(firstErr).is_some() {
        println!("{}", (first).unwrap());
    }
}
