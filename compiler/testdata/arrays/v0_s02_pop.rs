#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_pop.zr. No editar.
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

fn arrayPops() {
    let mut xs: Vec<i32> = vec![1, 2, 3, 4];
    let last: i32 = { let __zr_tmp_0 = &mut (xs); __zr_tmp_0.pop().expect("arreglo vacío: usa tryPop()") };
    let first: i32 = { let __zr_tmp_1 = &mut (xs); (if __zr_tmp_1.is_empty() { None } else { Some(__zr_tmp_1.remove(0)) }).expect("arreglo vacío: usa tryPopStart()") };
    println!("array pop {} {}", last, first);
    let result: ::std::result::Result<i32, ZrError> = { let __zr_tmp_2 = &mut (xs); __zr_tmp_2.pop().ok_or_else(|| ZrError::from(String::from("arreglo vacío: comprueba len()"))) };
    let (back, backErr) = (match result { ::std::result::Result::Ok(__zr_value_3) => (Some(__zr_value_3), None), ::std::result::Result::Err(__zr_error_4) => (None, Some(__zr_error_4)) });
    let (front, frontErr) = (match { let __zr_tmp_5 = &mut (xs); (if __zr_tmp_5.is_empty() { None } else { Some(__zr_tmp_5.remove(0)) }).ok_or_else(|| ZrError::from(String::from("arreglo vacío: comprueba len()"))) } { ::std::result::Result::Ok(__zr_value_6) => (Some(__zr_value_6), None), ::std::result::Result::Err(__zr_error_7) => (None, Some(__zr_error_7)) });
    if !(backErr).is_some() && !(frontErr).is_some() {
        println!("array try {} {}", (back).unwrap(), (front).unwrap());
    }
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_9: {
                println!("{}", { let __zr_tmp_10 = &mut (xs); __zr_tmp_10.pop().expect("arreglo vacío: usa tryPop()") });
            }
        })) {
            Ok(__zr_tmp_11) => {
                __zr_tmp_11
            },
            Err(__zr_tmp_12) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_12);
                '__zr_blk_9: {
                    println!("array pop rescued");
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_14: {
                println!("{}", { let __zr_tmp_15 = &mut (xs); (if __zr_tmp_15.is_empty() { None } else { Some(__zr_tmp_15.remove(0)) }).expect("arreglo vacío: usa tryPopStart()") });
            }
        })) {
            Ok(__zr_tmp_16) => {
                __zr_tmp_16
            },
            Err(__zr_tmp_17) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_17);
                '__zr_blk_14: {
                    println!("array popStart rescued");
                }
            },
        }
    };
    let (missingLast, lastErr) = (match { let __zr_tmp_18 = &mut (xs); __zr_tmp_18.pop().ok_or_else(|| ZrError::from(String::from("arreglo vacío: comprueba len()"))) } { ::std::result::Result::Ok(__zr_value_19) => (Some(__zr_value_19), None), ::std::result::Result::Err(__zr_error_20) => (None, Some(__zr_error_20)) });
    let (missingFirst, firstErr) = (match { let __zr_tmp_21 = &mut (xs); (if __zr_tmp_21.is_empty() { None } else { Some(__zr_tmp_21.remove(0)) }).ok_or_else(|| ZrError::from(String::from("arreglo vacío: comprueba len()"))) } { ::std::result::Result::Ok(__zr_value_22) => (Some(__zr_value_22), None), ::std::result::Result::Err(__zr_error_23) => (None, Some(__zr_error_23)) });
    println!("array empty {} {} {} {}", !(missingLast).is_some(), (lastErr).is_some(), !(missingFirst).is_some(), (firstErr).is_some());
    let mut optional: Vec<Option<i32>> = vec![None, None, None];
    let index: usize = ((optional).len());
    println!("valid nil {}", !((optional)[(0) as usize]).is_some());
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_25: {
                println!("{}", ((optional)[(index) as usize]).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
            }
        })) {
            Ok(__zr_tmp_26) => {
                __zr_tmp_26
            },
            Err(__zr_tmp_27) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_27);
                '__zr_blk_25: {
                    println!("index rescued");
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_29: {
                println!("{}", ({ let __zr_tmp_30 = index; let __zr_tmp_31 = &mut (optional); if __zr_tmp_30 >= __zr_tmp_31.len() { panic!("index out of bounds"); } __zr_tmp_31.remove(__zr_tmp_30) }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
            }
        })) {
            Ok(__zr_tmp_32) => {
                __zr_tmp_32
            },
            Err(__zr_tmp_33) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_33);
                '__zr_blk_29: {
                    println!("popAt rescued");
                }
            },
        }
    };
    println!("after bounds {}", ((optional).len()));
    println!("array pop nil {}", !({ let __zr_tmp_34 = &mut (optional); __zr_tmp_34.pop().expect("arreglo vacío: usa tryPop()") }).is_some());
    let (nilLast, nilLastErr) = (match { let __zr_tmp_35 = &mut (optional); __zr_tmp_35.pop().ok_or_else(|| ZrError::from(String::from("arreglo vacío: comprueba len()"))) } { ::std::result::Result::Ok(__zr_value_36) => (Some(__zr_value_36), None), ::std::result::Result::Err(__zr_error_37) => (None, Some(__zr_error_37)) });
    let (nilFirst, nilFirstErr) = (match { let __zr_tmp_38 = &mut (optional); (if __zr_tmp_38.is_empty() { None } else { Some(__zr_tmp_38.remove(0)) }).ok_or_else(|| ZrError::from(String::from("arreglo vacío: comprueba len()"))) } { ::std::result::Result::Ok(__zr_value_39) => (Some(__zr_value_39), None), ::std::result::Result::Err(__zr_error_40) => (None, Some(__zr_error_40)) });
    if !(nilLastErr).is_some() && !(nilFirstErr).is_some() {
        println!("array try nil {} {}", !((nilLast).as_ref().unwrap()).is_some(), !((nilFirst).as_ref().unwrap()).is_some());
    }
    let (none, noneErr) = (match { let __zr_tmp_41 = &mut (optional); __zr_tmp_41.pop().ok_or_else(|| ZrError::from(String::from("arreglo vacío: comprueba len()"))) } { ::std::result::Result::Ok(__zr_value_42) => (Some(__zr_value_42), None), ::std::result::Result::Err(__zr_error_43) => (None, Some(__zr_error_43)) });
    println!("array optional empty {} {}", !(none).is_some(), (noneErr).is_some());
    let mut maybe: Option<Vec<i32>> = Some(vec![5, 6]);
    let tried: Option<::std::result::Result<i32, ZrError>> = match (maybe).as_mut() { Some(__zr_optional_16) => Some({ let __zr_tmp_44 = &mut (*(__zr_optional_16)); (if __zr_tmp_44.is_empty() { None } else { Some(__zr_tmp_44.remove(0)) }).ok_or_else(|| ZrError::from(String::from("arreglo vacío: comprueba len()"))) }), None => None };
    if (tried).is_some() {
        let (value, err) = (match (tried).unwrap() { ::std::result::Result::Ok(__zr_value_45) => (Some(__zr_value_45), None), ::std::result::Result::Err(__zr_error_46) => (None, Some(__zr_error_46)) });
        if !(err).is_some() {
            println!("array optional call {}", (value).unwrap());
        }
    }
    if (maybe).is_some() {
        println!("array optional pop {}", { let __zr_tmp_47 = &mut (*((maybe).as_mut().unwrap())); __zr_tmp_47.pop().expect("arreglo vacío: usa tryPop()") });
    }
}

fn textPops<T: ::std::clone::Clone + 'static + crate::__zr_text::Utf>(s: &mut T) {
    let last: char = { let __zr_tmp_48 = &mut (*(s)); crate::__zr_text::Utf::text_pop(__zr_tmp_48).expect("texto vacío: usa tryPop()") };
    println!("text pop {}", last);
    let (first, frontErr) = (match { let __zr_tmp_49 = &mut (*(s)); crate::__zr_text::Utf::text_pop(__zr_tmp_49).ok_or_else(|| ZrError::from(String::from("texto vacío: comprueba len()"))) } { ::std::result::Result::Ok(__zr_value_50) => (Some(__zr_value_50), None), ::std::result::Result::Err(__zr_error_51) => (None, Some(__zr_error_51)) });
    let (back, backErr) = (match { let __zr_tmp_52 = &mut (*(s)); crate::__zr_text::Utf::text_pop(__zr_tmp_52).ok_or_else(|| ZrError::from(String::from("texto vacío: comprueba len()"))) } { ::std::result::Result::Ok(__zr_value_53) => (Some(__zr_value_53), None), ::std::result::Result::Err(__zr_error_54) => (None, Some(__zr_error_54)) });
    if !(frontErr).is_some() && !(backErr).is_some() {
        println!("text try {} {}", (first).unwrap(), (back).unwrap());
    }
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_56: {
                println!("{}", { let __zr_tmp_57 = &mut (*(s)); crate::__zr_text::Utf::text_pop(__zr_tmp_57).expect("texto vacío: usa tryPop()") });
            }
        })) {
            Ok(__zr_tmp_58) => {
                __zr_tmp_58
            },
            Err(__zr_tmp_59) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_59);
                '__zr_blk_56: {
                    println!("text pop rescued");
                }
            },
        }
    };
    let (missingLast, lastErr) = (match { let __zr_tmp_60 = &mut (*(s)); crate::__zr_text::Utf::text_pop(__zr_tmp_60).ok_or_else(|| ZrError::from(String::from("texto vacío: comprueba len()"))) } { ::std::result::Result::Ok(__zr_value_61) => (Some(__zr_value_61), None), ::std::result::Result::Err(__zr_error_62) => (None, Some(__zr_error_62)) });
    let (missingFirst, firstErr) = (match { let __zr_tmp_63 = &mut (*(s)); crate::__zr_text::Utf::text_pop(__zr_tmp_63).ok_or_else(|| ZrError::from(String::from("texto vacío: comprueba len()"))) } { ::std::result::Result::Ok(__zr_value_64) => (Some(__zr_value_64), None), ::std::result::Result::Err(__zr_error_65) => (None, Some(__zr_error_65)) });
    println!("text empty {} {} {} {}", !(missingLast).is_some(), (lastErr).is_some(), !(missingFirst).is_some(), (firstErr).is_some());
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    arrayPops();
    let mut a: String = String::from("😀ñé");
    let mut b: crate::__zr_text::Utf16 = crate::__zr_text::Utf16((&[const { 55357u16.to_ne_bytes() }, const { 56832u16.to_ne_bytes() }, const { 241u16.to_ne_bytes() }, const { 233u16.to_ne_bytes() }]).to_vec());
    let mut c: crate::__zr_text::Utf32 = crate::__zr_text::Utf32((&[const { 128512u32.to_ne_bytes() }, const { 241u32.to_ne_bytes() }, const { 233u32.to_ne_bytes() }]).to_vec());
    textPops::<String>(&mut (a));
    textPops::<crate::__zr_text::Utf16>(&mut (b));
    textPops::<crate::__zr_text::Utf32>(&mut (c));
    let mut maybe: Option<String> = Some(String::from("ñé"));
    let tried: Option<::std::result::Result<char, ZrError>> = match (maybe).as_mut() { Some(__zr_optional_26) => Some({ let __zr_tmp_66 = &mut (*(__zr_optional_26)); crate::__zr_text::Utf::text_pop(__zr_tmp_66).ok_or_else(|| ZrError::from(String::from("texto vacío: comprueba len()"))) }), None => None };
    if (tried).is_some() {
        let (first, err) = (match (tried).unwrap() { ::std::result::Result::Ok(__zr_value_67) => (Some(__zr_value_67), None), ::std::result::Result::Err(__zr_error_68) => (None, Some(__zr_error_68)) });
        if !(err).is_some() {
            println!("text optional call {}", (first).unwrap());
        }
    }
    if (maybe).is_some() {
        println!("text optional pop {}", { let __zr_tmp_69 = &mut (*((maybe).as_mut().unwrap())); crate::__zr_text::Utf::text_pop(__zr_tmp_69).expect("texto vacío: usa tryPop()") });
    }
}
