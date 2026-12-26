#![forbid(unsafe_code)]
// Generado por zer desde batch4_utf.zr. No editar.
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

    #[derive(Clone, Debug)]
    pub(crate) enum UtfValue { U8(String), U16(Utf16), U32(Utf32) }

    #[derive(Clone, Copy)]
    pub(crate) enum UtfView<'a> { U8(&'a str), U16(&'a [[u8; 2]]), U32(&'a [[u8; 4]]) }

    impl UtfValue {
        pub(crate) fn as_utf(&self) -> UtfView<'_> {
            match self {
                Self::U8(s) => UtfView::U8(s),
                Self::U16(s) => UtfView::U16(s),
                Self::U32(s) => UtfView::U32(s),
            }
        }
    }

    impl<'a> UtfView<'a> {
        pub(crate) fn to_owned(self) -> UtfValue {
            match self {
                Self::U8(s) => UtfValue::U8(s.to_owned()),
                Self::U16(s) => UtfValue::U16(Utf16(s.to_vec())),
                Self::U32(s) => UtfValue::U32(Utf32(s.to_vec())),
            }
        }
        pub(crate) fn text(self) -> String {
            match self {
                Self::U8(s) => s.text(),
                Self::U16(s) => s.text(),
                Self::U32(s) => s.text(),
            }
        }
        pub(crate) fn runes(self) -> Runes<'a> {
            match self {
                Self::U8(s) => s.runes(),
                Self::U16(s) => s.runes(),
                Self::U32(s) => s.runes(),
            }
        }
        pub(crate) fn trim(self) -> Self {
            match self {
                Self::U8(s) => Self::U8(s.trim()),
                Self::U16(s) => Self::U16(s.text_trim(true, true)),
                Self::U32(s) => Self::U32(s.text_trim(true, true)),
            }
        }
        fn build(self, text: String) -> UtfValue {
            match self {
                Self::U8(_) => UtfValue::U8(text),
                Self::U16(_) => UtfValue::U16(Utf16::from_text(&text)),
                Self::U32(_) => UtfValue::U32(Utf32::from_text(&text)),
            }
        }
        pub(crate) fn map_text(self, f: impl FnOnce(String) -> String) -> UtfValue {
            self.build(f(self.text()))
        }
        pub(crate) fn split(self, sep: &str) -> Vec<UtfValue> {
            self.text().split(sep).map(|part| self.build(part.to_owned())).collect()
        }
    }

    pub(crate) trait ErasedSource {
        fn erased_utf(&self) -> UtfView<'_>;
    }
    impl ErasedSource for str {
        fn erased_utf(&self) -> UtfView<'_> { UtfView::U8(self) }
    }
    impl ErasedSource for String {
        fn erased_utf(&self) -> UtfView<'_> { UtfView::U8(self) }
    }
    impl ErasedSource for [[u8; 2]] {
        fn erased_utf(&self) -> UtfView<'_> { UtfView::U16(self) }
    }
    impl ErasedSource for Utf16 {
        fn erased_utf(&self) -> UtfView<'_> { UtfView::U16(self) }
    }
    impl ErasedSource for [[u8; 4]] {
        fn erased_utf(&self) -> UtfView<'_> { UtfView::U32(self) }
    }
    impl ErasedSource for Utf32 {
        fn erased_utf(&self) -> UtfView<'_> { UtfView::U32(self) }
    }
}

mod zr_rt {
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
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
}

#[derive(Clone)]
struct __zr_Snippet_data {
    body: crate::__zr_text::UtfValue,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Snippet {
    Sample,
}
impl Snippet {
    fn __zr_data_0_table() -> &'static [(crate::__zr_text::UtfView<'static>,); 1] {
        static DATA: [(crate::__zr_text::UtfView<'static>,); 1] = [
            (crate::__zr_text::UtfView::U8(" title "),),
        ];
        &DATA
    }
    fn __zr_data_0(self) -> __zr_Snippet_data {
        __zr_Snippet_data { body: ((Self::__zr_data_0_table()[self as usize]).0).to_owned() }
    }
    fn __zr_values_1() -> &'static [Self; 1] {
        &[Self::Sample]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Sample" => (Some(Self::Sample), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Snippet")))),
        }
    }
    fn __zr_from_value_3(value: &__zr_Snippet_data) -> (Option<Self>, Option<ZrError>) {
        if (value.body).as_utf().text() == ((Self::__zr_data_0_table()[0]).0).text() { return (Some(Self::Sample), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Snippet"))))
    }
    fn __zr_from_value_3_static(value: &(crate::__zr_text::UtfView<'static>,)) -> (Option<Self>, Option<ZrError>) {
        if (((*value)).0).text() == ((Self::__zr_data_0_table()[0]).0).text() { return (Some(Self::Sample), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Snippet"))))
    }
}
impl ::std::fmt::Display for Snippet {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::Sample => "Sample",
        })
    }
}

fn trimmed<'zr>(s: crate::__zr_text::UtfView<'zr>) -> crate::__zr_text::UtfView<'zr> {
    return (s).trim();
}

fn show(s: crate::__zr_text::UtfView<'_>) {
    println!("{}", (trimmed(s)).text());
    for r in ((s).trim()).runes() {
        print!("{}", r);
    }
    println!();
}

fn generic<T: ::std::clone::Clone + 'static + crate::__zr_text::Utf<View: crate::__zr_text::ErasedSource> + crate::__zr_text::ErasedSource>(s: &T) {
    println!("{}", crate::__zr_text::Source::text(crate::__zr_text::Source::text_trim(s, true, true)));
    show(crate::__zr_text::ErasedSource::erased_utf(s));
}

fn forward(s: crate::__zr_text::UtfView<'_>) -> crate::__zr_text::UtfValue {
    return (((s).map_text(|value| value.to_uppercase())).as_utf()).map_text(|value| value.replace(((crate::__zr_text::UtfView::U8("O")).text()).as_str(), ((crate::__zr_text::UtfView::U8("!")).text()).as_str()));
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let a: String = String::from(" x ");
    let b: crate::__zr_text::Utf16 = crate::__zr_text::Utf16((&[const { 32u16.to_ne_bytes() }, const { 241u16.to_ne_bytes() }, const { 55357u16.to_ne_bytes() }, const { 56832u16.to_ne_bytes() }, const { 32u16.to_ne_bytes() }]).to_vec());
    let c: crate::__zr_text::Utf32 = crate::__zr_text::Utf32((&[const { 32u32.to_ne_bytes() }, const { 97u32.to_ne_bytes() }, const { 241u32.to_ne_bytes() }, const { 111u32.to_ne_bytes() }, const { 32u32.to_ne_bytes() }]).to_vec());
    show(crate::__zr_text::UtfView::U8(&a));
    show(crate::__zr_text::UtfView::U16(&b[..]));
    generic::<crate::__zr_text::Utf32>(&(c));
    println!("[{}]", ((forward(crate::__zr_text::UtfView::U32(&c[..]))).as_utf()).text());
    let s: crate::__zr_text::UtfValue = crate::__zr_text::UtfValue::U8(String::from(" año "));
    println!("{}", (((s).as_utf()).trim()).text());
    for r in (((s).as_utf()).trim()).runes() {
        print!("{}", r);
    }
    println!();
    let words: Vec<crate::__zr_text::UtfValue> = (((s).as_utf()).trim()).split(&((crate::__zr_text::UtfView::U8("ñ")).text()));
    println!("{} {}", (((words)[(0) as usize]).as_utf()).text(), (((words)[(1) as usize]).as_utf()).text());
    println!("{}", (((Snippet::__zr_data_0_table()[(Snippet::Sample) as usize]).0).trim()).text());
    let card: __zr_Snippet_data = { let __zr_entry_4 = &(Snippet::__zr_data_0_table()[(Snippet::Sample) as usize]); __zr_Snippet_data { body: ((__zr_entry_4).0).to_owned() } };
    println!("{}", (((card.body).as_utf()).trim()).text());
}
