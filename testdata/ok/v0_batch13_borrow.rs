#![forbid(unsafe_code)]
// Generado por zer desde v0_batch13_borrow.zr. No editar.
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

pub(crate) trait Titulo: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Titulo>;
    fn __zr_tmp_1(&self) -> &dyn Titulo;
    fn __zr_tmp_2(&mut self) -> &mut dyn Titulo;
    fn elegir<'zr>(&'zr self, otro: &str) -> ::std::result::Result<&'zr str, String>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Titulo> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Titulo for ::std::boxed::Box<dyn Titulo> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Titulo> { Titulo::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> &dyn Titulo { &**self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Titulo { &mut **self }
    fn elegir<'zr>(&'zr self, otro: &str) -> ::std::result::Result<&'zr str, String> { Titulo::elegir(&**self, otro) }
}

pub(crate) trait Entrega: 'static {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Entrega>;
    fn __zr_tmp_4(&self) -> &dyn Entrega;
    fn __zr_tmp_5(&mut self) -> &mut dyn Entrega;
    fn entregar(self: ::std::boxed::Box<Self>) -> String;
    fn partes(self: ::std::boxed::Box<Self>) -> (String, i32);
    fn combinar(self: ::std::boxed::Box<Self>, a: &str, b: &str) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Entrega> {
    fn clone(&self) -> Self { self.__zr_tmp_3() }
}
impl Entrega for ::std::boxed::Box<dyn Entrega> {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Entrega> { Entrega::__zr_tmp_3(&**self) }
    fn __zr_tmp_4(&self) -> &dyn Entrega { &**self }
    fn __zr_tmp_5(&mut self) -> &mut dyn Entrega { &mut **self }
    fn entregar(self: ::std::boxed::Box<Self>) -> String { Entrega::entregar(*self) }
    fn partes(self: ::std::boxed::Box<Self>) -> (String, i32) { Entrega::partes(*self) }
    fn combinar(self: ::std::boxed::Box<Self>, a: &str, b: &str) -> String { Entrega::combinar(*self, a, b) }
}

#[derive(Clone)]
struct Registro {
    nombre: String,
}

impl Registro {
    fn elegir<'zr>(&'zr self, otro: &str) -> &'zr str {
        return crate::__zr_text::slice8(&self.nombre, 0usize, None);
    }

    fn entregar(self) -> String {
        return self.nombre;
    }

    fn partes(self) -> (String, i32) {
        return (self.nombre, 1);
    }

    fn combinar(self, a: &str, b: &str) -> String {
        return format!("{}{}", (a).to_string(), (b).to_string());
    }
}

impl Titulo for Registro {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Titulo> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Titulo { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Titulo { self }
    fn elegir<'zr>(&'zr self, otro: &str) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Ok(Registro::elegir(self, otro)) }
}

impl Entrega for Registro {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Entrega> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_4(&self) -> &dyn Entrega { self }
    fn __zr_tmp_5(&mut self) -> &mut dyn Entrega { self }
    fn entregar(self: ::std::boxed::Box<Self>) -> String { Registro::entregar(*self) }
    fn partes(self: ::std::boxed::Box<Self>) -> (String, i32) { Registro::partes(*self) }
    fn combinar(self: ::std::boxed::Box<Self>, a: &str, b: &str) -> String { Registro::combinar(*self, a, b) }
}

fn masLargo<'zr>(a: &'zr str, b: &'zr str) -> &'zr str {
    if (a).len() >= (b).len() {
        return a;
    }
    return b;
}

fn guardar(x: String) {
    let renombrado: String = x;
    println!("{}", renombrado);
}

fn tomar(xs: Vec<i32>) {
    println!("{}", ((xs).len()));
}

fn ceder(xs: &[i32]) {
    tomar((xs).to_vec());
    println!("{}", ((xs).len()));
}

fn identidad<'zr>(r: &'zr Registro) -> &'zr Registro {
    return r;
}

fn mostrar<__zr_tmp_6: Titulo + ?Sized>(r: &__zr_tmp_6, otro: &str) {
    let titulo = Titulo::elegir(r, otro);
    println!("{}", (match &(titulo) { Ok(__zr_view_7) => *__zr_view_7, Err(__zr_owned_8) => &**__zr_owned_8 }));
}

fn aplicar<'zr>(f: &impl for<'zr_cb> Fn(&'zr_cb str) -> ::std::result::Result<&'zr_cb str, String>, s: &'zr str) -> ::std::result::Result<&'zr str, String> {
    return (f)(s);
}

fn elegir(f: &impl Fn(&str, &str) -> String, a: &str, b: &str) -> String {
    return (f)(a, b);
}

fn entregaPropia(f: &impl Fn(String, i32) -> String) -> String {
    return (f)(String::from("propio"), 1);
}

fn entregar(r: ::std::boxed::Box<dyn Entrega>) -> String {
    return Entrega::entregar(r);
}

fn partes(r: ::std::boxed::Box<dyn Entrega>) -> String {
    let (__zr_group_35, __zr_group_36) = Entrega::partes(r);
    return __zr_group_35;
}

fn combinar(r: ::std::boxed::Box<dyn Entrega>, a: &str, b: &str) -> String {
    return Entrega::combinar(r, a, b);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let a: String = String::from("corto");
    let b: String = String::from("más largo");
    let v = masLargo(&a, &b);
    println!("{}", v);
    let mut resultado: String = String::from("");
    {
        '__zr_blk_9: {
            let local: String = String::from("local largo");
            resultado = (masLargo(&a, &local)).to_owned();
        }
    };
    println!("{}", resultado);
    ceder(&(vec![1, 2]));
    guardar(String::from("ana"));
    let registro: Registro = Registro { nombre: String::from("registro") };
    let copia = identidad(&registro);
    println!("{}", copia.nombre);
    mostrar(&registro, &a);
    println!("{}", (match &(aplicar(&({ let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb str) -> ::std::result::Result<&'zr_cb str, String> + '_> = ::std::boxed::Box::new(|s: &str| ::std::result::Result::Ok(s)); __zr_callback }), &a)) { Ok(__zr_view_10) => *__zr_view_10, Err(__zr_owned_11) => &**__zr_owned_11 }));
    println!("{}", elegir(&(::std::boxed::Box::new(|__zr_arg_12: &str, __zr_arg_13: &str| ((masLargo)(__zr_arg_12, __zr_arg_13)).to_owned())), &a, &b));
    println!("{}", entregaPropia(&(::std::boxed::Box::new(|s: String, n: i32| s))));
    println!("{}", entregar(::std::boxed::Box::new(Registro { nombre: String::from("entero") })));
    println!("{}", partes(::std::boxed::Box::new(Registro { nombre: String::from("campo") })));
    println!("{}", combinar(::std::boxed::Box::new(Registro { nombre: String::from("") }), &a, &b));
}
