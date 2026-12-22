#![forbid(unsafe_code)]
// Generado por zer desde enum_distinct_values.zr. No editar.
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

#[derive(Clone, Copy)]
struct __zr_Nota_data {
    puntos: i32,
    aprueba: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Nota {
    A,
    F,
}
impl Nota {
    fn __zr_data_0_table() -> &'static [(i32, bool); 2] {
        static DATA: [(i32, bool); 2] = [
            (4, true),
            (4, false),
        ];
        &DATA
    }
    fn __zr_data_0(self) -> __zr_Nota_data {
        __zr_Nota_data { puntos: (Self::__zr_data_0_table()[self as usize]).0, aprueba: (Self::__zr_data_0_table()[self as usize]).1 }
    }
    fn __zr_values_1() -> &'static [Self; 2] {
        &[Self::A, Self::F]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            "F" => (Some(Self::F), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Nota")))),
        }
    }
    fn __zr_from_value_3(value: &__zr_Nota_data) -> (Option<Self>, Option<ZrError>) {
        if value.puntos == (Self::__zr_data_0_table()[0]).0 && value.aprueba == (Self::__zr_data_0_table()[0]).1 { return (Some(Self::A), None); }
        if value.puntos == (Self::__zr_data_0_table()[1]).0 && value.aprueba == (Self::__zr_data_0_table()[1]).1 { return (Some(Self::F), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Nota"))))
    }
    fn __zr_from_value_3_static(value: &(i32, bool)) -> (Option<Self>, Option<ZrError>) {
        if ((*value)).0 == (Self::__zr_data_0_table()[0]).0 && ((*value)).1 == (Self::__zr_data_0_table()[0]).1 { return (Some(Self::A), None); }
        if ((*value)).0 == (Self::__zr_data_0_table()[1]).0 && ((*value)).1 == (Self::__zr_data_0_table()[1]).1 { return (Some(Self::F), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Nota"))))
    }
}
impl ::std::fmt::Display for Nota {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::A => "A",
            Self::F => "F",
        })
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let (caso, err) = Nota::__zr_from_value_3_static(&(Nota::__zr_data_0_table()[(Nota::F) as usize]));
    if !(err).is_some() {
        println!("{}", (caso).unwrap());
    }
}
