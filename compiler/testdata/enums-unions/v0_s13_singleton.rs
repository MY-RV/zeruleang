#![forbid(unsafe_code)]
// Generado por zer desde v0_s13_singleton.zr. No editar.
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Only {
    Zero,
}
impl Only {
    fn __zr_data_0_table() -> &'static [i32; 1] {
        static DATA: [i32; 1] = [
            0,
        ];
        &DATA
    }
    fn __zr_data_0(self) -> i32 {
        Self::__zr_data_0_table()[self as usize]
    }
    fn __zr_values_1() -> &'static [Self; 1] {
        &[Self::Zero]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Zero" => (Some(Self::Zero), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Only")))),
        }
    }
    fn __zr_from_value_3(value: i32) -> (Option<Self>, Option<ZrError>) {
        if value == Self::__zr_data_0_table()[0] { return (Some(Self::Zero), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Only"))))
    }
    fn __zr_from_value_3_static(value: &i32) -> (Option<Self>, Option<ZrError>) {
        if (*value) == Self::__zr_data_0_table()[0] { return (Some(Self::Zero), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Only"))))
    }
}
impl ::std::fmt::Display for Only {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::Zero => "Zero",
        })
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let cases: Vec<Only> = Only::__zr_values_1().to_vec();
    println!("{} {} {}", ((cases).len()), (cases)[(0) as usize], Only::__zr_data_0_table()[((cases)[(0) as usize]) as usize]);
    let mut visits: i32 = 0;
    for item in (Only::__zr_values_1()).iter() {
        visits += 1;
        println!("{}", (*item));
    }
    println!("{}", visits);
    let (good, goodErr) = Only::__zr_from_key_2("Zero");
    if !(goodErr).is_some() {
        println!("{} {}", (good).unwrap(), Only::__zr_data_0_table()[((good).unwrap()) as usize]);
    }
    let (empty, emptyErr) = Only::__zr_from_key_2("");
    let (wrongCase, caseErr) = Only::__zr_from_key_2("zero");
    println!("{} {} {} {}", !(empty).is_some(), (emptyErr).is_some(), !(wrongCase).is_some(), (caseErr).is_some());
    let (zero, zeroErr) = Only::__zr_from_value_3(0);
    if !(zeroErr).is_some() {
        println!("{}", (zero).unwrap());
    }
    let (negative, negativeErr) = Only::__zr_from_value_3(-1);
    let (positive, positiveErr) = Only::__zr_from_value_3(1);
    println!("{} {} {} {}", !(negative).is_some(), (negativeErr).is_some(), !(positive).is_some(), (positiveErr).is_some());
}
