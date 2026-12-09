#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_text_encodings.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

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

fn view16<'zr>(s: &'zr [u16]) -> &'zr [u16] {
    return crate::__zr_text::slice16(s, (0) as usize, Some((2) as usize));
}

fn keep16(s: crate::__zr_text::Utf16) -> crate::__zr_text::Utf16 {
    return s;
}

fn literal16() -> crate::__zr_text::Utf16 {
    return crate::__zr_text::Utf16((&[104u16, 111u16, 108u16, 97u16]).to_vec());
}

fn mut16(s: &mut crate::__zr_text::Utf16) {
    { let __zr_tmp_0 = crate::__zr_text::Source::text(&[33u16][..]); let __zr_tmp_1 = &mut (*(s)); crate::__zr_text::push16(__zr_tmp_1, &__zr_tmp_0);  };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let a: String = String::from("añ😀");
    let b: crate::__zr_text::Utf16 = crate::__zr_text::Utf16((&[97u16, 241u16, 55357u16, 56832u16]).to_vec());
    let c: crate::__zr_text::Utf32 = crate::__zr_text::Utf32((&['\u{61}', '\u{f1}', '\u{1f600}']).to_vec());
    println!("{} {} {}", (&a).len(), (&b[..]).len(), (&c[..]).len());
    println!("{} {} {} {} {}", ((&a).as_bytes())[(1) as usize], (&b[..])[(1) as usize], (&b[..])[(2) as usize], (&b[..])[(3) as usize], (&c[..])[(2) as usize]);
    for (i, x) in ((&a).as_bytes()).iter().enumerate() {
        println!("8:{}:{}", i, (*x));
    }
    for (i, x) in (&b[..]).iter().enumerate() {
        println!("16:{}:{}", i, (*x));
    }
    for (i, x) in (&c[..]).iter().enumerate() {
        println!("32:{}:{}", i, (*x));
    }
    println!("{} {} {}", crate::__zr_text::slice8(&a, (1) as usize, Some((3) as usize)), crate::__zr_text::Source::text(crate::__zr_text::slice16(&b[..], (2) as usize, Some((4) as usize))), crate::__zr_text::Source::text(crate::__zr_text::slice32(&c[..], (1) as usize, Some((3) as usize))));
    println!("{} {} {} {}", crate::__zr_text::Source::text(&b[..]), crate::__zr_text::Source::text(&(crate::__zr_text::Utf16((crate::__zr_text::Source::text(&c[..])).encode_utf16().collect()))), crate::__zr_text::Source::text(&(crate::__zr_text::Utf32(((&a).to_string()).chars().collect()))), crate::__zr_text::Source::text(&c[..]));
    println!("{} {} {} {} {}", ((&a).to_string() == crate::__zr_text::Source::text(&b[..])), (crate::__zr_text::Source::text(&b[..]) == crate::__zr_text::Source::text(&c[..])), (crate::__zr_text::Source::text(&c[..]) == (&a).to_string()), (crate::__zr_text::Source::text(&b[..]) != crate::__zr_text::Source::text(&[111u16, 116u16, 114u16, 111u16][..])), (crate::__zr_text::Source::text(&(crate::__zr_text::Utf16((("é").to_string()).encode_utf16().collect()))) == crate::__zr_text::Source::text(&[101u16, 769u16][..])));
    let contextual: Vec<crate::__zr_text::Utf16> = vec![crate::__zr_text::Utf16((&[97u16]).to_vec()), crate::__zr_text::Utf16((&[241u16]).to_vec())];
    let interpolated: crate::__zr_text::Utf32 = crate::__zr_text::Utf32((format!("x{}", 3)).chars().collect());
    println!("{} {} {}", crate::__zr_text::Source::text(&literal16()), crate::__zr_text::Source::text(&((contextual)[(1) as usize])), crate::__zr_text::Source::text(&interpolated[..]));
    let mut base: crate::__zr_text::Utf16 = crate::__zr_text::Utf16((&[97u16, 241u16, 55357u16, 56832u16]).to_vec());
    {
        '__zr_blk_2: {
            let looked = view16(&base[..]);
            let copied: crate::__zr_text::Utf16 = crate::__zr_text::Utf16((looked).to_vec());
            println!("{} {}", crate::__zr_text::Source::text(looked), crate::__zr_text::Source::text(&keep16(copied)));
        }
    };
    mut16(&mut base);
    println!("{}", crate::__zr_text::Source::text(&base[..]));
    let left: crate::__zr_text::Utf16 = crate::__zr_text::Utf16((format!("{}{}", crate::__zr_text::Source::text(&[120u16][..]), crate::__zr_text::Source::text(&b[..]))).encode_utf16().collect());
    let right: crate::__zr_text::Utf16 = crate::__zr_text::Utf16((format!("{}{}", crate::__zr_text::Source::text(&b[..]), crate::__zr_text::Source::text(&[120u16][..]))).encode_utf16().collect());
    let inferred: Vec<crate::__zr_text::Utf16> = vec![crate::__zr_text::Utf16((&[241u16]).to_vec()), crate::__zr_text::Utf16((&b[..]).to_vec())];
    let mut contextualPush: crate::__zr_text::Utf16 = crate::__zr_text::Utf16((&[]).to_vec());
    { let __zr_tmp_3 = (&(vec![])).iter().map(|v: &crate::__zr_text::Utf16| crate::__zr_text::Source::text(v)).collect::<Vec<String>>(); let __zr_tmp_4 = (&(vec![crate::__zr_text::Utf16((&[241u16]).to_vec()), crate::__zr_text::Utf16((&[55357u16, 56832u16]).to_vec())])).iter().map(|v: &crate::__zr_text::Utf16| crate::__zr_text::Source::text(v)).collect::<Vec<String>>(); let __zr_tmp_5 = &mut (contextualPush); for __zr_tmp_6 in __zr_tmp_3 { crate::__zr_text::push16(__zr_tmp_5, &__zr_tmp_6); } for __zr_tmp_7 in __zr_tmp_4 { crate::__zr_text::push16(__zr_tmp_5, &__zr_tmp_7); }  };
    println!("{} {} {} {} {}", (&left[..]).len(), (&right[..]).len(), crate::__zr_text::Source::text(&((inferred)[(0) as usize])), crate::__zr_text::Source::text(&contextualPush[..]), (&contextualPush[..]).len());
    let contextualJoin: crate::__zr_text::Utf16 = crate::__zr_text::Utf16((format!("{}{}", crate::__zr_text::Source::text(&[120u16][..]), crate::__zr_text::Source::text(&c[..]))).encode_utf16().collect());
    let selected: crate::__zr_text::Utf16 = if true { crate::__zr_text::Utf16((&[241u16]).to_vec()) } else { b };
    println!("{} {}", (&contextualJoin[..]).len(), (&selected[..]).len());
}
