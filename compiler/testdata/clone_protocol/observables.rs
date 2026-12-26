#![forbid(unsafe_code)]
// Generado por zer desde observables.zr. No editar.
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

pub(crate) trait ZrPrint { fn render(&self, out: &mut ::std::string::String, nested: bool); }
impl crate::ZrPrint for i32 {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        ::std::fmt::Write::write_fmt(out, format_args!("{}", self)).unwrap();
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

struct Marca {
    n: i32,
}

#[derive(Clone)]
struct Caja {
    marca: Marca,
}

#[derive(PartialEq, Eq, Debug)]
#[repr(u8)]
enum Turno {
    Uno,
    Dos,
}
impl Turno {
    fn __zr_values_1() -> &'static [Self; 2] {
        static VALUES: [Turno; 2] = [Turno::Uno, Turno::Dos];
        &VALUES
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Uno" => (Some(Self::Uno), None),
            "Dos" => (Some(Self::Dos), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Turno")))),
        }
    }

    fn __zr_clone2(&self) -> Turno {
        return Turno::Dos;
    }
}
impl ::std::fmt::Display for Turno {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::Uno => "Uno",
            Self::Dos => "Dos",
        })
    }
}

impl Marca {
    fn __zr_clone(&self) -> Marca {
        println!("clone {}", self.n);
        return Marca { n: self.n + 10 };
    }

    fn __zr_eq(&self, otra: &Marca) -> bool {
        return self.n == otra.n;
    }
}

impl ::std::clone::Clone for Marca {
    fn clone(&self) -> Self { self.__zr_clone() }
}

impl ::std::cmp::PartialEq for Marca {
    fn eq(&self, other: &Self) -> bool { self.__zr_eq(other) }
}

impl ::std::clone::Clone for Turno {
    fn clone(&self) -> Self { self.__zr_clone2() }
}

fn ver(t: &Turno) {
    println!("{}", t);
}

fn recibir(t: Turno) {
    println!("{}", t);
}

fn leer(xs: &[String]) {
    println!("{}", ((xs).len()));
}

fn lista(xs: &[&str]) {
    leer(&(xs.iter().map(|__zr_tmp_4| (*__zr_tmp_4).to_string()).collect::<::std::vec::Vec<_>>()));
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let xs: Vec<Marca> = vec![Marca { n: 1 }, Marca { n: 2 }];
    println!("{}", { let mut __zr_out_5 = String::new(); crate::ZrPrint::render(&({ let __zr_tmp_8 = &(xs); let mut __zr_tmp_6 = __zr_tmp_8.iter(); let __zr_tmp_9 = 1usize; let mut __zr_tmp_10 = None; let mut __zr_tmp_11: usize = 0; while let Some(__zr_tmp_7) = ::std::iter::Iterator::next(&mut __zr_tmp_6) { if __zr_tmp_11 == __zr_tmp_9 { __zr_tmp_10 = Some((*__zr_tmp_7).clone()); break; } __zr_tmp_11 += 1; } __zr_tmp_10 }), &mut __zr_out_5, false); __zr_out_5 });
    println!("{}", { let mut __zr_out_12 = String::new(); crate::ZrPrint::render(&({ let __zr_tmp_15 = &(xs); let mut __zr_tmp_13 = __zr_tmp_15.iter(); let __zr_tmp_16 = &(::std::boxed::Box::new(|x: &Marca| x.n)); let mut __zr_tmp_17 = ::std::vec::Vec::new(); while let Some(__zr_tmp_14) = ::std::iter::Iterator::next(&mut __zr_tmp_13) { __zr_tmp_17.push((__zr_tmp_16)(__zr_tmp_14)); } __zr_tmp_17 }), &mut __zr_out_12, false); __zr_out_12 });
    println!("{}", { let __zr_tmp_21 = &(xs); let mut __zr_tmp_19 = __zr_tmp_21.iter(); let __zr_tmp_22 = &(Marca { n: 2 }); let mut __zr_tmp_23 = false; while let Some(__zr_tmp_20) = ::std::iter::Iterator::next(&mut __zr_tmp_19) { if { let __zr_tmp_25 = &__zr_tmp_20; let __zr_tmp_26 = &__zr_tmp_22; __zr_tmp_25.__zr_eq(__zr_tmp_26) } { __zr_tmp_23 = true; break; } } __zr_tmp_23 });
    println!("{}", { let mut __zr_out_27 = String::new(); crate::ZrPrint::render(&({ let __zr_tmp_30 = &(xs); let mut __zr_tmp_28 = __zr_tmp_30.iter(); let __zr_tmp_31 = &(::std::boxed::Box::new(|x: &Marca| x.n == 1)); let mut __zr_tmp_32 = ::std::vec::Vec::new(); while let Some(__zr_tmp_29) = ::std::iter::Iterator::next(&mut __zr_tmp_28) { if (__zr_tmp_31)(__zr_tmp_29) { __zr_tmp_32.push((*__zr_tmp_29).clone()); } } __zr_tmp_32 }), &mut __zr_out_27, false); __zr_out_27 });
    let mut ys: Vec<Marca> = vec![Marca { n: 3 }];
    { let __zr_tmp_34 = xs; let __zr_tmp_35 = &mut (ys); __zr_tmp_35.extend(__zr_tmp_34);  };
    println!("{}", { let mut __zr_out_36 = String::new(); crate::ZrPrint::render(&(ys), &mut __zr_out_36, false); __zr_out_36 });
    let caja: Option<Caja> = Some(Caja { marca: Marca { n: 4 } });
    let v = (caja).as_ref().map(|__zr_tmp_37| &(__zr_tmp_37.marca));
    if (v).is_some() {
        println!("{}", (v).unwrap().n);
    }
    let copia: Option<Marca> = ((caja).as_ref().map(|__zr_tmp_38| &(__zr_tmp_38.marca))).cloned();
    if (copia).is_some() {
        println!("{}", (copia).as_ref().unwrap().n);
    }
    let t: Turno = Turno::Uno;
    recibir((match &(t) { Turno::Uno => Turno::Uno, Turno::Dos => Turno::Dos }));
    ver(&t);
    ver(&t.__zr_clone2());
    { let __zr_variadic_8: &str = "hola"; let __zr_variadic_9: &str = "mundo"; let __zr_tmp_39: &[&str] = &[__zr_variadic_8, __zr_variadic_9]; lista(__zr_tmp_39) };
    println!("{}", 4);
    println!("{}", true);
    println!("{}", '\u{61}');
    println!("{}", String::from("hola"));
    println!("{}", format!("{}{}", ("a").to_string(), ("b").to_string()));
    println!("{}", format!("valor {}", 4));
}
impl crate::ZrPrint for Marca {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push_str("Marca { ");
        out.push_str("n: ");
        crate::ZrPrint::render(&self.n, out, true);
        out.push_str(" }");
    }
}
