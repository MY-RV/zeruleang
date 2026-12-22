#![forbid(unsafe_code)]
// Generado por zer desde v0_returned_views.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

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
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        if let Some(chain) = payload.downcast_ref::<FailureChain>() { return format!("{}\nfallo anterior: {}", message(chain.latest.as_ref()), message(chain.previous.as_ref())); }
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
    struct FailureChain { latest: CleanupFailure, previous: CleanupFailure }
    pub(super) fn cleanup_failed<T>(result: &mut Result<T, CleanupFailure>, error: CleanupFailure) {
        match result {
            Ok(_) => *result = Err(error),
            Err(current) => {
                let previous = ::std::mem::replace(current, Box::new(()));
                *current = Box::new(FailureChain { latest: error, previous });
            }
        }
    }
    pub(super) struct Once;
    type CleanupFailure = Box<dyn ::std::any::Any + Send>;
    // The future borrows state through this owner. Dropping a suspended future runs
    // its registered actions before destroying the locals, without self references.
    pub(super) struct Scope<S, F: FnMut(&mut S, bool) -> Option<CleanupFailure>> {
        pub state: S,
        action: Option<F>,
    }
    impl<S, F: FnMut(&mut S, bool) -> Option<CleanupFailure>> Scope<S, F> {
        pub(super) fn new(state: S, action: F) -> Self { Self { state, action: Some(action) } }
        pub(super) fn finish(&mut self, original_failure: bool) -> Option<CleanupFailure> {
            self.action.take().and_then(|mut action| action(&mut self.state, original_failure))
        }
    }
    impl<S, F: FnMut(&mut S, bool) -> Option<CleanupFailure>> Drop for Scope<S, F> {
        fn drop(&mut self) {
            let unwinding = ::std::thread::panicking();
            if let Some(error) = self.finish(unwinding) { if !unwinding { ::std::panic::resume_unwind(error); } }
        }
    }
    // Locals outlive the protected body so cleanup observes their final values.
    pub(super) struct Live<T>(pub Option<T>);
    impl<T> ::std::ops::Deref for Live<T> {
        type Target = T;
        fn deref(&self) -> &T { self.0.as_ref().unwrap() }
    }
    impl<T> ::std::ops::DerefMut for Live<T> {
        fn deref_mut(&mut self) -> &mut T { self.0.as_mut().unwrap() }
    }
    pub(super) fn cleanup<T>(result: &mut Result<T, Box<dyn ::std::any::Any + Send>>, original_failure: bool, action: impl FnOnce()) {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
            Err(error) => cleanup_failed(result, error),
            _ => {}
        }
    }
}

#[derive(Clone, Copy)]
struct Point {
    x: i32,
}

#[derive(Clone)]
struct Holder {
    name: String,
}

impl Holder {
    fn view<'zr>(&self, a: &'zr str) -> &'zr str {
        return crate::__zr_text::slice8(a, 0usize, Some((1) as usize));
    }
}

fn head<'zr>(a: &'zr str, b: &str) -> &'zr str {
    return crate::__zr_text::slice8(a, 0usize, Some((1) as usize));
}

fn array<'zr>(a: &'zr [i32], b: &[i32]) -> &'zr [i32] {
    return &(a)[..(1) as usize];
}

fn small<'zr>(p: &Point, a: &'zr str) -> &'zr str {
    return crate::__zr_text::slice8(a, 0usize, Some((1) as usize));
}

fn choose<'zr>(a: &'zr str, borrowed: bool) -> ::std::result::Result<&'zr str, String> {
    if borrowed {
        return ::std::result::Result::Ok(crate::__zr_text::slice8(a, 0usize, Some((1) as usize)));
    }
    return ::std::result::Result::Err(format!("{}{}", (a).to_string(), ("x").to_string()));
}

fn chooseBlock<'zr>(a: &'zr str, borrowed: bool) -> ::std::result::Result<&'zr str, String> {
    return {
        '__zr_blk_0: {
            if borrowed {
                break '__zr_blk_0 ::std::result::Result::Ok(crate::__zr_text::slice8(a, 0usize, Some((1) as usize)));
            } else {
                break '__zr_blk_0 ::std::result::Result::Err(format!("{}{}", (a).to_string(), ("y").to_string()));
            }
        }
    };
}

fn withDefer(a: &str) {
    let mut __zr_live_1: crate::zr_rt::Live<::std::result::Result<&'_ str, String>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_4: ::std::option::Option<()> = ::std::option::Option::None;
    let __zr_once_8 = crate::zr_rt::Once;
    let mut __zr_result_9 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        ::std::mem::drop(__zr_once_8);
        __zr_live_1.0 = ::std::option::Option::Some(choose(a, true));
        __zr_pending_4 = ::std::option::Option::Some(());
    }));
    let __zr_failed_10 = __zr_result_9.is_err();
    let mut __zr_cleanup_result_11: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some(()) = __zr_pending_4.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_11, __zr_failed_10, || {
            println!("{}", (match &((*__zr_live_1)) { Ok(__zr_view_12) => *__zr_view_12, Err(__zr_owned_13) => &**__zr_owned_13 }));
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_14) = __zr_cleanup_result_11 { crate::zr_rt::cleanup_failed(&mut __zr_result_9, __zr_cleanup_failure_14); }
    match __zr_result_9 {
        Ok(__zr_tmp_6) => {
            __zr_tmp_6
        },
        Err(__zr_tmp_7) => {
            ::std::panic::resume_unwind(__zr_tmp_7)
        },
    }
}

fn ownedFirst<'zr>(a: &'zr [i32], own: bool) -> ::std::result::Result<&'zr [i32], Vec<i32>> {
    if own {
        return ::std::result::Result::Err(vec![5, 6]);
    }
    return ::std::result::Result::Ok(&(a)[(1) as usize..]);
}

fn parts<'zr_1, 'zr_2>(a: &'zr_1 str, b: &'zr_2 str, borrowed: bool) -> (::std::result::Result<&'zr_1 str, String>, &'zr_2 str, usize) {
    let left = crate::__zr_text::slice8(a, 0usize, Some((1) as usize));
    let right = crate::__zr_text::slice8(b, 0usize, Some((1) as usize));
    if borrowed {
        return (::std::result::Result::Ok(left), right, (a).len());
    }
    return (::std::result::Result::Err(format!("{}{}", (a).to_string(), ("!").to_string())), right, (b).len());
}

fn forward<'zr_1, 'zr_2>(a: &'zr_1 str, b: &'zr_2 str) -> (::std::result::Result<&'zr_1 str, String>, &'zr_2 str, usize) {
    return parts(a, b, true);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let a: String = String::from("abc");
    let mut b: String = String::from("def");
    let first = head(&a, &b);
    { let __zr_tmp_15 = ("!").to_string(); let __zr_tmp_16 = &mut (b); crate::__zr_text::push8(__zr_tmp_16, &__zr_tmp_15);  };
    println!("{}", first);
    println!("{}", (match &(choose(&a, true)) { Ok(__zr_view_17) => *__zr_view_17, Err(__zr_owned_18) => &**__zr_owned_18 }));
    println!("{}", (match &(choose(&a, false)) { Ok(__zr_view_19) => *__zr_view_19, Err(__zr_owned_20) => &**__zr_owned_20 }));
    println!("{}", (match &(chooseBlock(&a, true)) { Ok(__zr_view_21) => *__zr_view_21, Err(__zr_owned_22) => &**__zr_owned_22 }));
    println!("{}", (match &(chooseBlock(&a, false)) { Ok(__zr_view_23) => *__zr_view_23, Err(__zr_owned_24) => &**__zr_owned_24 }));
    let mut mixed = choose(&a, false);
    println!("{}", (match &(mixed) { Ok(__zr_view_25) => *__zr_view_25, Err(__zr_owned_26) => &**__zr_owned_26 }));
    mixed = ::std::result::Result::Err(format!("{}{}", (&a).to_string(), ("z").to_string()));
    println!("{}", (match &(mixed) { Ok(__zr_view_27) => *__zr_view_27, Err(__zr_owned_28) => &**__zr_owned_28 }));
    withDefer(&a);
    let numbers: Vec<i32> = vec![1, 2, 3];
    let mut other: Vec<i32> = vec![4];
    let part = array(&(numbers), &(other));
    { let __zr_tmp_29 = 5; let __zr_tmp_30 = &mut (other); __zr_tmp_30.push(__zr_tmp_29);  };
    println!("{}", (part)[(0) as usize]);
    let p: Point = Point { x: 1 };
    println!("{}", small(&p, &a));
    let h: Holder = Holder { name: String::from("holder") };
    println!("{}", h.view(&b));
    println!("{}", (((match &(ownedFirst(&(numbers), true)) { Ok(__zr_view_31) => *__zr_view_31, Err(__zr_owned_32) => &**__zr_owned_32 })).len()));
    let borrowedNumbers = ownedFirst(&(numbers), false);
    println!("{}", ((match &(borrowedNumbers) { Ok(__zr_view_33) => *__zr_view_33, Err(__zr_owned_34) => &**__zr_owned_34 }))[(0) as usize]);
    let (left, right, count) = forward(&a, &b);
    println!("{}", (match &(left) { Ok(__zr_view_35) => *__zr_view_35, Err(__zr_owned_36) => &**__zr_owned_36 }));
    println!("{}", right);
    println!("{}", count);
    let (__zr_group_46, __zr_group_47, __zr_group_48) = parts(&a, &b, false);
    println!("{}", (match &(__zr_group_46) { Ok(__zr_view_37) => *__zr_view_37, Err(__zr_owned_38) => &**__zr_owned_38 }));
    println!("{}", __zr_group_47);
    let mut leftSource: String = String::from("abc");
    let rightSource: String = String::from("xyz");
    let (__zr_group_49, __zr_group_50, __zr_group_51) = parts(&leftSource, &rightSource, true);
    println!("{}", (match &(__zr_group_49) { Ok(__zr_view_39) => *__zr_view_39, Err(__zr_owned_40) => &**__zr_owned_40 }));
    { let __zr_tmp_41 = ("!").to_string(); let __zr_tmp_42 = &mut (leftSource); crate::__zr_text::push8(__zr_tmp_42, &__zr_tmp_41);  };
    println!("{}", __zr_group_50);
    println!("{}", leftSource);
}
