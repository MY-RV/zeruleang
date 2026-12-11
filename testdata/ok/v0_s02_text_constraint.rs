#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_text_constraint.zr. No editar.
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
        fn text_pop_start(&mut self)->Option<char>;
        fn text_cap(&self)->usize;
        fn text_clear(&mut self);
        fn text_reserve(&mut self,n:usize);
        fn text_set(&mut self,i:usize,v:Self::Unit);
    }
    impl Utf for String {
        fn from_text(s:&str)->Self {s.to_string()}
        fn text_push(&mut self,s:&str){push8(self,s)}
        fn text_pop(&mut self)->Option<char>{pop8(self)}
        fn text_pop_start(&mut self)->Option<char>{let c=self.chars().next()?;drop(self.drain(..c.len_utf8()));Some(c)}
        fn text_cap(&self)->usize{self.capacity()}
        fn text_clear(&mut self){self.clear()}
        fn text_reserve(&mut self,n:usize){self.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set8(self,i,v)}
    }
    impl Utf for Utf16 {
        fn from_text(s:&str)->Self {Self(s.encode_utf16().map(u16::to_ne_bytes).collect())}
        fn text_push(&mut self,s:&str){push16(self,s)}
        fn text_pop(&mut self)->Option<char>{pop16(self)}
        fn text_pop_start(&mut self)->Option<char>{let c=self.runes().next()?;drop(self.0.drain(..c.len_utf16()));Some(c)}
        fn text_cap(&self)->usize{self.0.capacity()}
        fn text_clear(&mut self){self.0.clear()}
        fn text_reserve(&mut self,n:usize){self.0.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set16(self,i,v)}
    }
    impl Utf for Utf32 {
        fn from_text(s:&str)->Self {Self(s.chars().map(encode32).collect())}
        fn text_push(&mut self,s:&str){push32(self,s)}
        fn text_pop(&mut self)->Option<char>{pop32(self)}
        fn text_pop_start(&mut self)->Option<char>{if self.0.is_empty(){None}else{Some(decode32(&self.0.remove(0)))}}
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
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
}

fn size<T: ::std::clone::Clone + 'static + crate::__zr_text::Utf>(s: &T) -> usize {
    return crate::__zr_text::Source::unit_len(s);
}

fn upper<T: ::std::clone::Clone + 'static + crate::__zr_text::Utf>(s: &T) -> T {
    return <T as crate::__zr_text::Utf>::from_text(&((crate::__zr_text::Source::text(s)).to_uppercase()));
}

fn clean<'zr, T: ::std::clone::Clone + 'static + crate::__zr_text::Utf>(s: &'zr T) -> &'zr <T as crate::__zr_text::Source>::View {
    return crate::__zr_text::Source::text_trim(s, true, true);
}

fn forwardClean<'zr, T: ::std::clone::Clone + 'static + crate::__zr_text::Utf>(s: &'zr T) -> &'zr <T as crate::__zr_text::Source>::View {
    return clean::<T>(s);
}

fn slice<'zr, T: ::std::clone::Clone + 'static + crate::__zr_text::Utf>(s: &'zr T) -> &'zr <T as crate::__zr_text::Source>::View {
    return crate::__zr_text::Source::text_slice(s, (0) as usize, Some((crate::__zr_text::Source::unit_len(s)) as usize));
}

fn inspect<T: ::std::clone::Clone + 'static + crate::__zr_text::Utf>(s: &T) {
    let v = crate::__zr_text::Source::text_trim(s, true, true);
    println!("{} {}", size::<T>(&(<T as crate::__zr_text::Utf>::from_text(&crate::__zr_text::Source::text(v)))), crate::__zr_text::Source::text(v));
    println!("[{}]", crate::__zr_text::Source::unit_at(s, (0) as usize));
    for ref u in crate::__zr_text::units(s) {
        print!("{}", (*u));
    }
    println!();
}

fn converted<T: ::std::clone::Clone + 'static + crate::__zr_text::Utf>(s: &T) -> String {
    return crate::__zr_text::Source::text(s);
}

fn optionalText<T: ::std::clone::Clone + 'static + crate::__zr_text::Utf>(s: &T) {
    let present: Option<T> = Some(<T as crate::__zr_text::Utf>::from_text(&crate::__zr_text::Source::text(s)));
    let absent: Option<T> = None;
    println!("{} {}", (present).as_ref().map(|v| crate::__zr_text::Source::text(v)).unwrap_or_else(|| String::from("nil")), (absent).as_ref().map(|v| crate::__zr_text::Source::text(v)).unwrap_or_else(|| String::from("nil")));
}

fn forward<T: ::std::clone::Clone + 'static + crate::__zr_text::Utf>(s: &T) -> String {
    for r in crate::__zr_text::Source::runes(s) {
        print!("{}", r);
    }
    println!();
    return converted::<T>(s);
}

fn change<T: ::std::clone::Clone + 'static + crate::__zr_text::Utf>(s: &mut T) {
    { let __zr_tmp_0 = crate::__zr_text::Source::text(&(<T as crate::__zr_text::Utf>::from_text(&("!".to_string())))); let __zr_tmp_1 = &mut (*(s)); crate::__zr_text::Utf::text_push(__zr_tmp_1, &__zr_tmp_0);  };
    println!("{}", { let __zr_tmp_2 = &mut (*(s)); crate::__zr_text::Utf::text_pop(__zr_tmp_2).expect("texto vacío: usa tryPop()") });
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut a: String = String::from(" año ");
    let mut b: crate::__zr_text::Utf16 = crate::__zr_text::Utf16((&[const { 32u16.to_ne_bytes() }, const { 97u16.to_ne_bytes() }, const { 241u16.to_ne_bytes() }, const { 111u16.to_ne_bytes() }, const { 32u16.to_ne_bytes() }]).to_vec());
    let mut c: crate::__zr_text::Utf32 = crate::__zr_text::Utf32((&[const { 32u32.to_ne_bytes() }, const { 97u32.to_ne_bytes() }, const { 241u32.to_ne_bytes() }, const { 111u32.to_ne_bytes() }, const { 32u32.to_ne_bytes() }]).to_vec());
    change::<String>(&mut (a));
    change::<crate::__zr_text::Utf16>(&mut (b));
    change::<crate::__zr_text::Utf32>(&mut (c));
    println!("{} {} {}", size::<String>(&(a)), size::<crate::__zr_text::Utf16>(&(b)), size::<crate::__zr_text::Utf32>(&(c)));
    println!("{} {} {}", upper::<String>(&(a)), crate::__zr_text::Source::text(&upper::<crate::__zr_text::Utf16>(&(b))), crate::__zr_text::Source::text(&upper::<crate::__zr_text::Utf32>(&(c))));
    println!("[{}] [{}] [{}]", clean::<String>(&(a)), crate::__zr_text::Source::text(clean::<crate::__zr_text::Utf16>(&(b))), crate::__zr_text::Source::text(clean::<crate::__zr_text::Utf32>(&(c))));
    println!("[{}] [{}] [{}]", forwardClean::<String>(&(a)), crate::__zr_text::Source::text(forwardClean::<crate::__zr_text::Utf16>(&(b))), crate::__zr_text::Source::text(forwardClean::<crate::__zr_text::Utf32>(&(c))));
    println!("{} {} {}", slice::<String>(&(a)), crate::__zr_text::Source::text(slice::<crate::__zr_text::Utf16>(&(b))), crate::__zr_text::Source::text(slice::<crate::__zr_text::Utf32>(&(c))));
    inspect::<String>(&(a));
    inspect::<crate::__zr_text::Utf16>(&(b));
    inspect::<crate::__zr_text::Utf32>(&(c));
    println!("{} {} {}", forward::<String>(&(a)), forward::<crate::__zr_text::Utf16>(&(b)), forward::<crate::__zr_text::Utf32>(&(c)));
    optionalText::<String>(&(a));
    optionalText::<crate::__zr_text::Utf16>(&(b));
    optionalText::<crate::__zr_text::Utf32>(&(c));
}
