#![forbid(unsafe_code)]
// Generado por zer desde print_composites.zr. No editar.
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
        type Unit: Copy + std::fmt::Display + PartialEq + crate::ZrPrint;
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

fn __zr_quote(out: &mut ::std::string::String, chars: impl ::std::iter::Iterator<Item = char>, quote: char) {
    out.push(quote);
    for c in chars {
        match c {
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\0' => out.push_str("\\0"),
            '\\' => out.push_str("\\\\"),
            c if c == quote || quote == '"' && matches!(c, '{' | '}') => { out.push('\\'); out.push(c); }
            c if c.is_ascii_control() => ::std::fmt::Write::write_fmt(out, format_args!("\\x{:02x}", c as u32)).unwrap(),
            c => out.push(c),
        }
    }
    out.push(quote);
}

pub(crate) trait ZrPrint { fn render(&self, out: &mut ::std::string::String, nested: bool); }
impl crate::ZrPrint for ::std::boxed::Box<dyn crate::Rotulo> {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push_str(&((match &(crate::Rotulo::__zr_contract_protocol(self)) { Ok(__zr_view_0) => *__zr_view_0, Err(__zr_owned_1) => &**__zr_owned_1 })));
    }
}
impl crate::ZrPrint for String {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        let s: &str = self;
        if nested { crate::__zr_quote(out, s.chars(), '"'); } else { out.push_str(s); }
    }
}
impl crate::ZrPrint for char {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        if nested { crate::__zr_quote(out, ::std::iter::once(*self), '\''); } else { out.push(*self); }
    }
}
impl crate::ZrPrint for crate::__zr_text::Utf16 {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        let s: &str = &crate::__zr_text::Source::text(self);
        if nested { crate::__zr_quote(out, s.chars(), '"'); } else { out.push_str(s); }
    }
}
impl crate::ZrPrint for i32 {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        ::std::fmt::Write::write_fmt(out, format_args!("{}", self)).unwrap();
    }
}
impl crate::ZrPrint for str {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        let s: &str = self;
        if nested { crate::__zr_quote(out, s.chars(), '"'); } else { out.push_str(s); }
    }
}
impl crate::ZrPrint for u16 {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        ::std::fmt::Write::write_fmt(out, format_args!("{}", self)).unwrap();
    }
}
impl crate::ZrPrint for u8 {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        ::std::fmt::Write::write_fmt(out, format_args!("{}", self)).unwrap();
    }
}
impl<T0, T1> crate::ZrPrint for (T0, T1) where T0: crate::ZrPrint, T1: crate::ZrPrint {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push('(');
        crate::ZrPrint::render(&(self).0, out, true);
        out.push_str(", ");
        crate::ZrPrint::render(&(self).1, out, true);
        out.push(')');
    }
}
impl<T: crate::ZrPrint + ?Sized> crate::ZrPrint for &T {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        crate::ZrPrint::render(&**self, out, nested);
    }
}
impl<T: crate::ZrPrint + ?Sized> crate::ZrPrint for &mut T {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        crate::ZrPrint::render(&**self, out, nested);
    }
}
impl<T: crate::ZrPrint, const N: usize> crate::ZrPrint for [T; N] {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push('[');
        for (i, item) in (self).iter().enumerate() {
            if i != 0 { out.push_str(", "); }
            crate::ZrPrint::render(item, out, true);
        }
        out.push(']');
    }
}
impl<T: crate::ZrPrint> crate::ZrPrint for ::std::option::Option<T> {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        match self {
            ::std::option::Option::Some(value) => {
                crate::ZrPrint::render(value, out, nested);
            }
            ::std::option::Option::None => out.push_str("nil"),
        }
    }
}
impl<T: crate::ZrPrint> crate::ZrPrint for ::std::vec::Vec<T> {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push('[');
        for (i, item) in (self).iter().enumerate() {
            if i != 0 { out.push_str(", "); }
            crate::ZrPrint::render(item, out, true);
        }
        out.push(']');
    }
}
impl<T: crate::ZrPrint> crate::ZrPrint for [T] {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push('[');
        for (i, item) in (self).iter().enumerate() {
            if i != 0 { out.push_str(", "); }
            crate::ZrPrint::render(item, out, true);
        }
        out.push(']');
    }
}

pub(crate) type __zr_union_1 = __zr_union_1_storage<Caja, Vec<i32>, String>;
#[derive(Clone)]
pub(crate) enum __zr_union_1_storage<T0, T1, T2> {
    Case0(T0),
    Case1(T1),
    Case2(T2),
}

pub(crate) trait Rotulo: 'static {
    fn __zr_tmp_2(&self) -> ::std::boxed::Box<dyn Rotulo>;
    fn __zr_tmp_3(&self) -> &dyn Rotulo;
    fn __zr_tmp_4(&mut self) -> &mut dyn Rotulo;
    fn __zr_contract_protocol<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Rotulo> {
    fn clone(&self) -> Self { self.__zr_tmp_2() }
}
impl Rotulo for ::std::boxed::Box<dyn Rotulo> {
    fn __zr_tmp_2(&self) -> ::std::boxed::Box<dyn Rotulo> { Rotulo::__zr_tmp_2(&**self) }
    fn __zr_tmp_3(&self) -> &dyn Rotulo { &**self }
    fn __zr_tmp_4(&mut self) -> &mut dyn Rotulo { &mut **self }
    fn __zr_contract_protocol<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { Rotulo::__zr_contract_protocol(&**self) }
}

#[derive(Clone)]
struct Mixto {
    nombre: String,
}

#[derive(Clone)]
struct Oculto {
    dato: ::zrrt::refs::Ref<i32>,
}

#[derive(Clone)]
struct Caja {
    n: i32,
    nombre: String,
}

#[derive(Clone, Copy)]
struct Vacio {
}

#[derive(Clone)]
struct Nodo {
    valor: i32,
    hijos: Vec<Nodo>,
}

#[derive(Clone, Copy)]
struct Par<T: ::std::clone::Clone + 'static> {
    a: T,
    b: T,
}

#[derive(Clone)]
struct Etiqueta {
    nombre: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Color {
    Rojo,
    Azul,
}
impl Color {
    fn __zr_data_5_table() -> &'static [i32; 2] {
        static DATA: [i32; 2] = [
            1,
            2,
        ];
        &DATA
    }
    fn __zr_data_5(self) -> i32 {
        Self::__zr_data_5_table()[self as usize]
    }
    fn __zr_values_6() -> &'static [Self; 2] {
        &[Self::Rojo, Self::Azul]
    }
    fn __zr_from_key_7(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Rojo" => (Some(Self::Rojo), None),
            "Azul" => (Some(Self::Azul), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Color")))),
        }
    }
    fn __zr_from_value_8(value: i32) -> (Option<Self>, Option<ZrError>) {
        if value == Self::__zr_data_5_table()[0] { return (Some(Self::Rojo), None); }
        if value == Self::__zr_data_5_table()[1] { return (Some(Self::Azul), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Color"))))
    }
    fn __zr_from_value_8_static(value: &i32) -> (Option<Self>, Option<ZrError>) {
        if (*value) == Self::__zr_data_5_table()[0] { return (Some(Self::Rojo), None); }
        if (*value) == Self::__zr_data_5_table()[1] { return (Some(Self::Azul), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Color"))))
    }
}
impl ::std::fmt::Display for Color {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::Rojo => "Rojo",
            Self::Azul => "Azul",
        })
    }
}

impl Mixto {
    fn __zr_string<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> {
        if ((&self.nombre).to_string() == ("").to_string()) {
            return ::std::result::Result::Err(String::from("vacio"));
        }
        return ::std::result::Result::Ok(crate::__zr_text::slice8(&self.nombre, 0usize, None));
    }
}

impl Oculto {
    fn __zr_string2(&self) -> String {
        return String::from("privado");
    }
}

impl Etiqueta {
    fn __zr_string3(&self) -> String {
        return format!("<{}>", self.nombre);
    }
}

impl Rotulo for Mixto {
    fn __zr_tmp_2(&self) -> ::std::boxed::Box<dyn Rotulo> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_3(&self) -> &dyn Rotulo { self }
    fn __zr_tmp_4(&mut self) -> &mut dyn Rotulo { self }
    fn __zr_contract_protocol<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { Mixto::__zr_string(self) }
}

impl ::std::fmt::Display for Mixto {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { write!(f, "{}", (match &(self.__zr_string()) { Ok(__zr_view_9) => *__zr_view_9, Err(__zr_owned_10) => &**__zr_owned_10 })) }
}

impl ::std::fmt::Display for Oculto {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { write!(f, "{}", self.__zr_string2()) }
}

impl ::std::fmt::Display for Etiqueta {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { write!(f, "{}", self.__zr_string3()) }
}

fn mostrar<T: ::std::clone::Clone + 'static + crate::ZrPrint>(x: &T) -> String {
    return format!("{}", { let mut __zr_out_11 = String::new(); crate::ZrPrint::render(&(x), &mut __zr_out_11, false); __zr_out_11 });
}

fn unidad<T: ::std::clone::Clone + 'static + crate::__zr_text::Utf>(s: &T) {
    println!("{}", { let mut __zr_out_12 = String::new(); crate::ZrPrint::render(&(vec![crate::__zr_text::Source::unit_at(s, (0) as usize)]), &mut __zr_out_12, false); __zr_out_12 });
}

fn lista<T: ::std::clone::Clone + 'static + crate::ZrPrint>(xs: &[T]) {
    println!("{}", { let mut __zr_out_13 = String::new(); crate::ZrPrint::render(&(xs), &mut __zr_out_13, false); __zr_out_13 });
}

fn otra<U: ::std::clone::Clone + 'static + crate::ZrPrint>(x: &U) {
    println!("{}", mostrar::<U>(x));
}

fn una() -> Caja {
    println!("una vez");
    return Caja { nombre: String::from("uno"), n: 1 };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let xs: Vec<i32> = vec![1, 2];
    println!("{}", { let mut __zr_out_14 = String::new(); crate::ZrPrint::render(&(xs), &mut __zr_out_14, false); __zr_out_14 });
    println!("{}", { let mut __zr_out_15 = String::new(); crate::ZrPrint::render(&(xs), &mut __zr_out_15, false); __zr_out_15 });
    println!("{}", { let mut __zr_out_16 = String::new(); crate::ZrPrint::render(&(&(&(xs))[(1) as usize..]), &mut __zr_out_16, false); __zr_out_16 });
    println!("{}", mostrar::<Vec<i32>>(&(xs)));
    println!("{}", __zr_concrete_8(&(&(xs))[..(1) as usize]));
    lista::<String>(&(vec![String::from("s"), String::from("t")]));
    println!("{}", { let mut __zr_out_17 = String::new(); crate::ZrPrint::render(&(vec![Oculto { dato: ::zrrt::refs::Ref::__zr_new(8) }]), &mut __zr_out_17, false); __zr_out_17 });
    let fijo: [i32; 2] = [3, 4];
    println!("{}", { let mut __zr_out_18 = String::new(); crate::ZrPrint::render(&(fijo), &mut __zr_out_18, false); __zr_out_18 });
    let vacio: Vec<i32> = vec![];
    println!("{}", { let mut __zr_out_19 = String::new(); crate::ZrPrint::render(&(vacio), &mut __zr_out_19, false); __zr_out_19 });
    println!("{}", { let mut __zr_out_20 = String::new(); crate::ZrPrint::render(&(Vacio {  }), &mut __zr_out_20, false); __zr_out_20 });
    println!("{}", { let mut __zr_out_21 = String::new(); crate::ZrPrint::render(&(una()), &mut __zr_out_21, false); __zr_out_21 });
    let c: Caja = Caja { nombre: String::from("uno"), n: 1 };
    println!("{} {}", { let mut __zr_out_22 = String::new(); crate::ZrPrint::render(&(c), &mut __zr_out_22, false); __zr_out_22 }, c.nombre);
    otra::<Caja>(&(c));
    let par: (i32, String) = (1, String::from("a"));
    println!("{}", { let mut __zr_out_23 = String::new(); crate::ZrPrint::render(&(par), &mut __zr_out_23, false); __zr_out_23 });
    println!("{}", mostrar::<(i32, String)>(&(par)));
    println!("{}", { let mut __zr_out_24 = String::new(); crate::ZrPrint::render(&(vec![(String::from("x\n\t\0\\\"{}"), '\u{27}'), (String::from("á"), '\u{a}')]), &mut __zr_out_24, false); __zr_out_24 });
    println!("{}", { let mut __zr_out_25 = String::new(); crate::ZrPrint::render(&(Par::<String> { a: String::from("a"), b: String::from("b") }), &mut __zr_out_25, false); __zr_out_25 });
    println!("{}", { let mut __zr_out_26 = String::new(); crate::ZrPrint::render(&(Nodo { valor: 1, hijos: vec![Nodo { valor: 2, hijos: vec![] }] }), &mut __zr_out_26, false); __zr_out_26 });
    println!("{}", { let mut __zr_out_27 = String::new(); crate::ZrPrint::render(&(vec![Etiqueta { nombre: String::from("uno") }, Etiqueta { nombre: String::from("dos") }]), &mut __zr_out_27, false); __zr_out_27 });
    println!("{}", { let mut __zr_out_28 = String::new(); crate::ZrPrint::render(&(vec![Color::Rojo, Color::Azul]), &mut __zr_out_28, false); __zr_out_28 });
    let mut opc: Option<Caja> = Some(Caja { n: 2, nombre: String::from("dos") });
    println!("{}", { let mut __zr_out_29 = String::new(); crate::ZrPrint::render(&(opc), &mut __zr_out_29, false); __zr_out_29 });
    opc = None;
    println!("{}", mostrar::<Option<Caja>>(&(opc)));
    let mut dato: __zr_union_1 = __zr_union_1::Case0(Caja { n: 3, nombre: String::from("tres") });
    println!("{}", { let mut __zr_out_30 = String::new(); crate::ZrPrint::render(&(dato), &mut __zr_out_30, false); __zr_out_30 });
    dato = __zr_union_1::Case2(String::from("suelto"));
    println!("{}", { let mut __zr_out_31 = String::new(); crate::ZrPrint::render(&(dato), &mut __zr_out_31, false); __zr_out_31 });
    dato = __zr_union_1::Case1(vec![4, 5]);
    println!("{}", mostrar::<__zr_union_1>(&(dato)));
    let s: String = String::from("hola");
    let vistas: Vec<(&str, &[i32])> = vec![(crate::__zr_text::slice8(&s, 0usize, Some((2) as usize)), &(&(xs))[..(1) as usize]), (crate::__zr_text::slice8(&s, (2) as usize, None), &(&(xs))[(1) as usize..])];
    println!("{}", { let mut __zr_out_32 = String::new(); crate::ZrPrint::render(&(vistas), &mut __zr_out_32, false); __zr_out_32 });
    let vista: __zr_union_1_storage<Caja, &[i32], String> = __zr_union_1_storage::Case1(&(&(xs))[..(1) as usize]);
    println!("{}", { let mut __zr_out_33 = String::new(); crate::ZrPrint::render(&(vista), &mut __zr_out_33, false); __zr_out_33 });
    let parte: Option<String> = Some(String::from("dos"));
    println!("{}", { let mut __zr_out_34 = String::new(); crate::ZrPrint::render(&((parte, Color::Azul)), &mut __zr_out_34, false); __zr_out_34 });
    println!("{}", mostrar::<[i32; 2]>(&(fijo)));
    let ancho: crate::__zr_text::Utf16 = crate::__zr_text::Utf16((&[const { 104u16.to_ne_bytes() }, const { 111u16.to_ne_bytes() }, const { 108u16.to_ne_bytes() }, const { 97u16.to_ne_bytes() }]).to_vec());
    let piezas: Vec<&[[u8; 2]]> = vec![crate::__zr_text::slice16(&ancho[..], 0usize, Some((2) as usize)), crate::__zr_text::slice16(&ancho[..], (2) as usize, None)];
    println!("{}", {
        let value = &(piezas);
        let mut __zr_out_35 = String::new();
        let out = &mut __zr_out_35;
        out.push('[');
        for (i, item) in (value).iter().enumerate() {
            if i != 0 { out.push_str(", "); }
            crate::__zr_quote(out, crate::__zr_text::Source::runes(*(item)), '"');
        }
        out.push(']');
        __zr_out_35
    });
    unidad::<String>(&(("a").to_string()));
    println!("{}", { let mut __zr_out_36 = String::new(); crate::ZrPrint::render(&((&(&(xs))[..(1) as usize], &(&(xs))[(1) as usize..])), &mut __zr_out_36, false); __zr_out_36 });
    println!("{}", { let mut __zr_out_37 = String::new(); crate::ZrPrint::render(&(vec![&(&(xs))[..(1) as usize], &(&(xs))[(1) as usize..]]), &mut __zr_out_37, false); __zr_out_37 });
    let rotulos: Vec<::std::boxed::Box<dyn Rotulo>> = vec![::std::boxed::Box::new(Mixto { nombre: String::from("uno") }), ::std::boxed::Box::new(Mixto { nombre: String::from("") })];
    println!("{}", { let mut __zr_out_38 = String::new(); crate::ZrPrint::render(&(rotulos), &mut __zr_out_38, false); __zr_out_38 });
    println!("{}", { let mut __zr_out_39 = String::new(); crate::ZrPrint::render(&(vec![Mixto { nombre: String::from("vista") }]), &mut __zr_out_39, false); __zr_out_39 });
}

pub(crate) fn __zr_concrete_8(x: &[i32]) -> String {
    return format!("{}", { let mut __zr_out_40 = String::new(); crate::ZrPrint::render(&(x), &mut __zr_out_40, false); __zr_out_40 });
}
impl crate::ZrPrint for Caja {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push_str("Caja { ");
        out.push_str("n: ");
        crate::ZrPrint::render(&self.n, out, true);
        out.push_str(", nombre: ");
        crate::ZrPrint::render(&self.nombre, out, true);
        out.push_str(" }");
    }
}
impl crate::ZrPrint for Color {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        ::std::fmt::Write::write_fmt(out, format_args!("{}", self)).unwrap();
    }
}
impl crate::ZrPrint for Etiqueta {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push_str(&(self.__zr_string3()));
    }
}
impl crate::ZrPrint for Mixto {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push_str(&((match &(self.__zr_string()) { Ok(__zr_view_41) => *__zr_view_41, Err(__zr_owned_42) => &**__zr_owned_42 })));
    }
}
impl crate::ZrPrint for Nodo {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push_str("Nodo { ");
        out.push_str("valor: ");
        crate::ZrPrint::render(&self.valor, out, true);
        out.push_str(", hijos: ");
        crate::ZrPrint::render(&self.hijos, out, true);
        out.push_str(" }");
    }
}
impl crate::ZrPrint for Oculto {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push_str(&(self.__zr_string2()));
    }
}
impl crate::ZrPrint for Vacio {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push_str("Vacio {}");
    }
}
impl<T0, T1, T2> crate::ZrPrint for __zr_union_1_storage<T0, T1, T2> where T0: crate::ZrPrint, T1: crate::ZrPrint, T2: crate::ZrPrint {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        match self {
            Self::Case0(value) => {
                crate::ZrPrint::render(value, out, nested);
            }
            Self::Case1(value) => {
                crate::ZrPrint::render(value, out, nested);
            }
            Self::Case2(value) => {
                crate::ZrPrint::render(value, out, nested);
            }
        }
    }
}
impl<T: ::std::clone::Clone + 'static> crate::ZrPrint for Par<T> where T: crate::ZrPrint {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push_str("Par { ");
        out.push_str("a: ");
        crate::ZrPrint::render(&self.a, out, true);
        out.push_str(", b: ");
        crate::ZrPrint::render(&self.b, out, true);
        out.push_str(" }");
    }
}
