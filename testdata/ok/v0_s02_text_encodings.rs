#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_text_encodings.zr. No editar.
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

fn view16<'zr>(s: &'zr [[u8; 2]]) -> &'zr [[u8; 2]] {
    return crate::__zr_text::slice16(s, (0) as usize, Some((2) as usize));
}

fn keep16(s: crate::__zr_text::Utf16) -> crate::__zr_text::Utf16 {
    return s;
}

fn literal16() -> crate::__zr_text::Utf16 {
    return crate::__zr_text::Utf16((&[const { 104u16.to_ne_bytes() }, const { 111u16.to_ne_bytes() }, const { 108u16.to_ne_bytes() }, const { 97u16.to_ne_bytes() }]).to_vec());
}

fn mut16(s: &mut crate::__zr_text::Utf16) {
    { let __zr_tmp_0 = crate::__zr_text::Source::text(&[const { 33u16.to_ne_bytes() }][..]); let __zr_tmp_1 = &mut (*(s)); crate::__zr_text::push16(__zr_tmp_1, &__zr_tmp_0);  };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let a: String = String::from("añ😀");
    let b: crate::__zr_text::Utf16 = crate::__zr_text::Utf16((&[const { 97u16.to_ne_bytes() }, const { 241u16.to_ne_bytes() }, const { 55357u16.to_ne_bytes() }, const { 56832u16.to_ne_bytes() }]).to_vec());
    let c: crate::__zr_text::Utf32 = crate::__zr_text::Utf32((&[const { 97u32.to_ne_bytes() }, const { 241u32.to_ne_bytes() }, const { 128512u32.to_ne_bytes() }]).to_vec());
    println!("{} {} {}", (&a).len(), (&b[..]).len(), (&c[..]).len());
    println!("{} {} {} {} {}", (&a).as_bytes()[(1) as usize], crate::__zr_text::Source::unit_at(&b[..], (1) as usize), crate::__zr_text::Source::unit_at(&b[..], (2) as usize), crate::__zr_text::Source::unit_at(&b[..], (3) as usize), crate::__zr_text::Source::unit_at(&c[..], (2) as usize));
    for (i, x) in ((&a).as_bytes()).iter().enumerate() {
        println!("8:{}:{}", i, (*x));
    }
    for (i, ref x) in crate::__zr_text::units(&b[..]).enumerate() {
        println!("16:{}:{}", i, (*x));
    }
    for (i, ref x) in crate::__zr_text::units(&c[..]).enumerate() {
        println!("32:{}:{}", i, (*x));
    }
    println!("{} {} {}", crate::__zr_text::slice8(&a, (1) as usize, Some((3) as usize)), crate::__zr_text::Source::text(crate::__zr_text::slice16(&b[..], (2) as usize, Some((4) as usize))), crate::__zr_text::Source::text(crate::__zr_text::slice32(&c[..], (1) as usize, Some((3) as usize))));
    println!("{} {} {} {}", crate::__zr_text::Source::text(&b[..]), crate::__zr_text::Source::text(&(<crate::__zr_text::Utf16 as crate::__zr_text::Utf>::from_text(&(crate::__zr_text::Source::text(&c[..]))))), crate::__zr_text::Source::text(&(<crate::__zr_text::Utf32 as crate::__zr_text::Utf>::from_text(&((&a).to_string())))), crate::__zr_text::Source::text(&c[..]));
    println!("{} {} {} {} {}", ((&a).to_string() == crate::__zr_text::Source::text(&b[..])), (crate::__zr_text::Source::text(&b[..]) == crate::__zr_text::Source::text(&c[..])), (crate::__zr_text::Source::text(&c[..]) == (&a).to_string()), (crate::__zr_text::Source::text(&b[..]) != crate::__zr_text::Source::text(&[const { 111u16.to_ne_bytes() }, const { 116u16.to_ne_bytes() }, const { 114u16.to_ne_bytes() }, const { 111u16.to_ne_bytes() }][..])), (crate::__zr_text::Source::text(&(<crate::__zr_text::Utf16 as crate::__zr_text::Utf>::from_text(&(("é").to_string())))) == crate::__zr_text::Source::text(&[const { 101u16.to_ne_bytes() }, const { 769u16.to_ne_bytes() }][..])));
    let contextual: Vec<crate::__zr_text::Utf16> = vec![crate::__zr_text::Utf16((&[const { 97u16.to_ne_bytes() }]).to_vec()), crate::__zr_text::Utf16((&[const { 241u16.to_ne_bytes() }]).to_vec())];
    let interpolated: crate::__zr_text::Utf32 = <crate::__zr_text::Utf32 as crate::__zr_text::Utf>::from_text(&(format!("x{}", 3)));
    println!("{} {} {}", crate::__zr_text::Source::text(&literal16()), crate::__zr_text::Source::text(&((contextual)[(1) as usize])), crate::__zr_text::Source::text(&interpolated[..]));
    let mut base: crate::__zr_text::Utf16 = crate::__zr_text::Utf16((&[const { 97u16.to_ne_bytes() }, const { 241u16.to_ne_bytes() }, const { 55357u16.to_ne_bytes() }, const { 56832u16.to_ne_bytes() }]).to_vec());
    {
        '__zr_blk_2: {
            let looked = view16(&base[..]);
            let copied: crate::__zr_text::Utf16 = crate::__zr_text::Utf16((looked).to_vec());
            println!("{} {}", crate::__zr_text::Source::text(looked), crate::__zr_text::Source::text(&keep16(copied)));
        }
    };
    mut16(&mut base);
    println!("{}", crate::__zr_text::Source::text(&base[..]));
    let left: crate::__zr_text::Utf16 = <crate::__zr_text::Utf16 as crate::__zr_text::Utf>::from_text(&(format!("{}{}", crate::__zr_text::Source::text(&[const { 120u16.to_ne_bytes() }][..]), crate::__zr_text::Source::text(&b[..]))));
    let right: crate::__zr_text::Utf16 = <crate::__zr_text::Utf16 as crate::__zr_text::Utf>::from_text(&(format!("{}{}", crate::__zr_text::Source::text(&b[..]), crate::__zr_text::Source::text(&[const { 120u16.to_ne_bytes() }][..]))));
    let inferred: Vec<crate::__zr_text::Utf16> = vec![crate::__zr_text::Utf16((&[const { 241u16.to_ne_bytes() }]).to_vec()), crate::__zr_text::Utf16((&b[..]).to_vec())];
    let mut contextualPush: crate::__zr_text::Utf16 = crate::__zr_text::Utf16((&[]).to_vec());
    { let __zr_tmp_3 = (&(vec![])).iter().map(|v: &crate::__zr_text::Utf16| crate::__zr_text::Source::text(v)).collect::<Vec<String>>(); let __zr_tmp_4 = (&(vec![crate::__zr_text::Utf16((&[const { 241u16.to_ne_bytes() }]).to_vec()), crate::__zr_text::Utf16((&[const { 55357u16.to_ne_bytes() }, const { 56832u16.to_ne_bytes() }]).to_vec())])).iter().map(|v: &crate::__zr_text::Utf16| crate::__zr_text::Source::text(v)).collect::<Vec<String>>(); let __zr_tmp_5 = &mut (contextualPush); for __zr_tmp_6 in __zr_tmp_3 { crate::__zr_text::push16(__zr_tmp_5, &__zr_tmp_6); } for __zr_tmp_7 in __zr_tmp_4 { crate::__zr_text::push16(__zr_tmp_5, &__zr_tmp_7); }  };
    println!("{} {} {} {} {}", (&left[..]).len(), (&right[..]).len(), crate::__zr_text::Source::text(&((inferred)[(0) as usize])), crate::__zr_text::Source::text(&contextualPush[..]), (&contextualPush[..]).len());
    let contextualJoin: crate::__zr_text::Utf16 = <crate::__zr_text::Utf16 as crate::__zr_text::Utf>::from_text(&(format!("{}{}", crate::__zr_text::Source::text(&[const { 120u16.to_ne_bytes() }][..]), crate::__zr_text::Source::text(&c[..]))));
    let selected: crate::__zr_text::Utf16 = if true { crate::__zr_text::Utf16((&[const { 241u16.to_ne_bytes() }]).to_vec()) } else { b };
    println!("{} {}", (&contextualJoin[..]).len(), (&selected[..]).len());
}
