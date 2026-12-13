#![forbid(unsafe_code)]
// Generado por zer desde v0_batch14_callbacks.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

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

pub(crate) trait Valor: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Valor>;
    fn __zr_tmp_1(&self) -> &dyn Valor;
    fn __zr_tmp_2(&mut self) -> &mut dyn Valor;
    fn leer(&self) -> i32;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Valor> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Valor for ::std::boxed::Box<dyn Valor> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Valor> { Valor::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> &dyn Valor { &**self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Valor { &mut **self }
    fn leer(&self) -> i32 { Valor::leer(&**self) }
}

struct Map<T: ::std::clone::Clone + 'static> {
    f: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb T) -> ::std::result::Result<&'zr_cb T, T>>,
}

struct PairMap<T: ::std::clone::Clone + 'static> {
    f: ::std::boxed::Box<dyn Fn(&str, &T) -> String>,
}

#[derive(Clone, Copy)]
struct Numero {
    n: i32,
}

impl Numero {
    fn leer(&self) -> i32 {
        return self.n;
    }
}

impl Valor for Numero {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Valor> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Valor { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Valor { self }
    fn leer(&self) -> i32 { Numero::leer(self) }
}

fn fromStatic(s: &str) -> &'static str {
    return ("fijo");
}

fn fromFirst<'zr>(s: &'zr str, n: i32) -> &'zr str {
    return s;
}

fn throughUtf<'zr, T: ::std::clone::Clone + 'static + crate::__zr_text::Utf<View: crate::__zr_text::ErasedSource> + crate::__zr_text::ErasedSource>(s: &'zr T) -> ::std::result::Result<&'zr <T as crate::__zr_text::Source>::View, T> {
    let mapper: Map<T> = Map::<T> { f: { let __zr_callback_3 = { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb T) -> ::std::result::Result<&'zr_cb <T as crate::__zr_text::Source>::View, T> + '_> = ::std::boxed::Box::new(move |x: &T| ::std::result::Result::Ok(crate::__zr_text::Source::text_slice(x, 0, None))); __zr_callback }; { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb T) -> ::std::result::Result<&'zr_cb T, T> + '_> = ::std::boxed::Box::new(move |__zr_arg_4: &T| { match (__zr_callback_3)(__zr_arg_4) { Ok(_) => Ok(__zr_arg_4), Err(__zr_owned_6) => Err(__zr_owned_6) } }); __zr_callback } } };
    return ((mapper.f)(s)).map(|__zr_view_7| crate::__zr_text::Source::text_slice(__zr_view_7, 0, None));
}

fn id<'zr, T: ::std::clone::Clone + 'static>(x: &'zr T) -> &'zr T {
    return x;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let source: String = String::from("hola");
    let identity: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb str) -> ::std::result::Result<&'zr_cb str, String> + '_> = { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb str) -> ::std::result::Result<&'zr_cb str, String>> = ::std::boxed::Box::new(|__zr_arg_8: &str| ::std::result::Result::Ok((__zr_concrete_6)(__zr_arg_8))); __zr_callback };
    let word = (identity)(&source);
    println!("{}", (match &(word) { Ok(__zr_view_9) => *__zr_view_9, Err(__zr_owned_10) => &**__zr_owned_10 }));
    let trim: Map<String> = Map::<String> { f: { let __zr_callback_11 = { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb str) -> ::std::result::Result<&'zr_cb str, String> + '_> = ::std::boxed::Box::new(move |s: &str| ::std::result::Result::Ok(crate::__zr_text::slice8(s, (1) as usize, Some((3) as usize)))); __zr_callback }; { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb String) -> ::std::result::Result<&'zr_cb String, String> + '_> = ::std::boxed::Box::new(move |__zr_arg_12: &String| { let __zr_origin_15 = __zr_arg_12.as_str() as *const _; match (__zr_callback_11)(__zr_arg_12.as_str()) { Ok(__zr_view_13) if ::std::ptr::eq(__zr_view_13, __zr_origin_15) => Ok(__zr_arg_12), Ok(__zr_view_13) => Err((__zr_view_13).to_owned()), Err(__zr_owned_14) => Err(__zr_owned_14) } }); __zr_callback } } };
    println!("{}", (match &(((trim.f)(&(source))).map(|__zr_view_16| __zr_view_16.as_str())) { Ok(__zr_view_17) => *__zr_view_17, Err(__zr_owned_18) => &**__zr_owned_18 }));
    let numbers: Vec<i32> = vec![1, 2, 3];
    let tail: Map<Vec<i32>> = Map::<Vec<i32>> { f: { let __zr_callback_19 = { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb [i32]) -> ::std::result::Result<&'zr_cb [i32], Vec<i32>> + '_> = ::std::boxed::Box::new(move |xs: &[i32]| ::std::result::Result::Ok(&(xs)[(1) as usize..(3) as usize])); __zr_callback }; { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb Vec<i32>) -> ::std::result::Result<&'zr_cb Vec<i32>, Vec<i32>> + '_> = ::std::boxed::Box::new(move |__zr_arg_20: &Vec<i32>| { let __zr_origin_23 = __zr_arg_20.as_slice() as *const _; match (__zr_callback_19)(__zr_arg_20) { Ok(__zr_view_21) if ::std::ptr::eq(__zr_view_21, __zr_origin_23) => Ok(__zr_arg_20), Ok(__zr_view_21) => Err((__zr_view_21).to_owned()), Err(__zr_owned_22) => Err(__zr_owned_22) } }); __zr_callback } } };
    println!("{}", ((match &(((tail.f)(&(numbers))).map(|__zr_view_24| __zr_view_24.as_slice())) { Ok(__zr_view_25) => *__zr_view_25, Err(__zr_owned_26) => &**__zr_owned_26 }))[(0) as usize]);
    let whole: Map<Vec<i32>> = Map::<Vec<i32>> { f: { let __zr_callback_27 = { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb [i32]) -> ::std::result::Result<&'zr_cb [i32], Vec<i32>> + '_> = ::std::boxed::Box::new(move |xs: &[i32]| ::std::result::Result::Ok(xs)); __zr_callback }; { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb Vec<i32>) -> ::std::result::Result<&'zr_cb Vec<i32>, Vec<i32>> + '_> = ::std::boxed::Box::new(move |__zr_arg_28: &Vec<i32>| { match (__zr_callback_27)(__zr_arg_28) { Ok(_) => Ok(__zr_arg_28), Err(__zr_owned_30) => Err(__zr_owned_30) } }); __zr_callback } } };
    println!("{}", ((match &(((whole.f)(&(numbers))).map(|__zr_view_31| __zr_view_31.as_slice())) { Ok(__zr_view_32) => *__zr_view_32, Err(__zr_owned_33) => &**__zr_owned_33 }))[(2) as usize]);
    let staticMap: Map<String> = Map::<String> { f: { let __zr_callback_34 = { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb str) -> ::std::result::Result<&'zr_cb str, String>> = ::std::boxed::Box::new(|__zr_arg_36: &str| ::std::result::Result::Ok((fromStatic)(__zr_arg_36))); __zr_callback }; { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb String) -> ::std::result::Result<&'zr_cb String, String> + '_> = ::std::boxed::Box::new(move |__zr_arg_35: &String| { let __zr_origin_39 = __zr_arg_35.as_str() as *const _; match (__zr_callback_34)(__zr_arg_35.as_str()) { Ok(__zr_view_37) if ::std::ptr::eq(__zr_view_37, __zr_origin_39) => Ok(__zr_arg_35), Ok(__zr_view_37) => Err((__zr_view_37).to_owned()), Err(__zr_owned_38) => Err(__zr_owned_38) } }); __zr_callback } } };
    println!("{}", (match &(((staticMap.f)(&(source))).map(|__zr_view_40| __zr_view_40.as_str())) { Ok(__zr_view_41) => *__zr_view_41, Err(__zr_owned_42) => &**__zr_owned_42 }));
    let pair: PairMap<i32> = PairMap::<i32> { f: ::std::boxed::Box::new(({ let __zr_callback_43 = { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb str, i32) -> ::std::result::Result<&'zr_cb str, String>> = ::std::boxed::Box::new(|__zr_arg_46: &str, __zr_arg_47: i32| ::std::result::Result::Ok((fromFirst)(__zr_arg_46, __zr_arg_47))); __zr_callback }; move |__zr_arg_44: &str, __zr_arg_45: &i32| (match (__zr_callback_43)(__zr_arg_44, (*__zr_arg_45)) { Ok(__zr_view_48) => (__zr_view_48).to_owned(), Err(__zr_owned_49) => __zr_owned_49 }) })) };
    println!("{}", (pair.f)(&source, &(1)));
    println!("{}", (match &(throughUtf::<String>(&(source))) { Ok(__zr_view_50) => *__zr_view_50, Err(__zr_owned_51) => &**__zr_owned_51 }));
    let unicode: crate::__zr_text::UtfValue = crate::__zr_text::UtfValue::U8(String::from(" texto "));
    let unicodeMap: Map<crate::__zr_text::UtfValue> = Map::<crate::__zr_text::UtfValue> { f: { let __zr_callback_52 = { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(crate::__zr_text::UtfView<'zr_cb>) -> ::std::result::Result<crate::__zr_text::UtfView<'zr_cb>, crate::__zr_text::UtfValue> + '_> = ::std::boxed::Box::new(move |s: crate::__zr_text::UtfView<'_>| ::std::result::Result::Ok((s).trim())); __zr_callback }; { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb crate::__zr_text::UtfValue) -> ::std::result::Result<&'zr_cb crate::__zr_text::UtfValue, crate::__zr_text::UtfValue> + '_> = ::std::boxed::Box::new(move |__zr_arg_53: &crate::__zr_text::UtfValue| { let __zr_origin_56 = (match __zr_arg_53.as_utf() { crate::__zr_text::UtfView::U8(s) => (8, s.as_ptr().cast::<u8>(), s.len()), crate::__zr_text::UtfView::U16(s) => (16, s.as_ptr().cast::<u8>(), s.len()), crate::__zr_text::UtfView::U32(s) => (32, s.as_ptr().cast::<u8>(), s.len()) }); match (__zr_callback_52)(__zr_arg_53.as_utf()) { Ok(__zr_view_54) if (match __zr_view_54 { crate::__zr_text::UtfView::U8(s) => (8, s.as_ptr().cast::<u8>(), s.len()), crate::__zr_text::UtfView::U16(s) => (16, s.as_ptr().cast::<u8>(), s.len()), crate::__zr_text::UtfView::U32(s) => (32, s.as_ptr().cast::<u8>(), s.len()) }) == __zr_origin_56 => Ok(__zr_arg_53), Ok(__zr_view_54) => Err((__zr_view_54).to_owned()), Err(__zr_owned_55) => Err(__zr_owned_55) } }); __zr_callback } } };
    println!("{}", ((match &(((unicodeMap.f)(&(unicode))).map(|__zr_view_57| __zr_view_57.as_utf())) { Ok(__zr_view_58) => *__zr_view_58, Err(__zr_owned_59) => __zr_owned_59.as_utf() })).text());
    let dato: ::std::boxed::Box<dyn Valor> = ::std::boxed::Box::new(Numero { n: 7 });
    let dinamico: Map<::std::boxed::Box<dyn Valor>> = Map::<::std::boxed::Box<dyn Valor>> { f: { let __zr_callback_60 = { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb dyn Valor) -> ::std::result::Result<&'zr_cb dyn Valor, ::std::boxed::Box<dyn Valor>> + '_> = ::std::boxed::Box::new(move |s: &dyn Valor| ::std::result::Result::Ok((s).__zr_tmp_1())); __zr_callback }; { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb ::std::boxed::Box<dyn Valor>) -> ::std::result::Result<&'zr_cb ::std::boxed::Box<dyn Valor>, ::std::boxed::Box<dyn Valor>> + '_> = ::std::boxed::Box::new(move |__zr_arg_61: &::std::boxed::Box<dyn Valor>| { match (__zr_callback_60)(__zr_arg_61.as_ref()) { Ok(_) => Ok(__zr_arg_61), Err(__zr_owned_63) => Err(__zr_owned_63) } }); __zr_callback } } };
    println!("{}", Valor::leer((match &(((dinamico.f)(&(dato))).map(|__zr_view_64| __zr_view_64.as_ref())) { Ok(__zr_view_65) => *__zr_view_65, Err(__zr_owned_66) => __zr_owned_66.as_ref() })));
}

pub(crate) fn __zr_concrete_6<'zr>(x: &'zr str) -> &'zr str {
    return x;
}
