#![forbid(unsafe_code)]
// Generado por zer desde v0_s12_data_errors.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum __zr_union_1 {
    Case0,
    Case1,
}
impl ::std::fmt::Display for __zr_union_1 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Case0 => write!(f, "{}", "no"),
            Self::Case1 => write!(f, "{}", "yes"),
        }
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut rescued: bool = false;
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_1: {
                let (value, err) = (match { match "invalid" { "no" => ::std::result::Result::Ok(__zr_union_1::Case0), "yes" => ::std::result::Result::Ok(__zr_union_1::Case1), _ => ::std::result::Result::Err(ZrError { msg: String::from("valor inválido para unión") }) } } { ::std::result::Result::Ok(__zr_value_2) => (Some(__zr_value_2), None), ::std::result::Result::Err(__zr_error_3) => (None, Some(__zr_error_3)) });
                println!("{} {}", !(value).is_some(), (err).is_some());
            }
        })) {
            Ok(__zr_tmp_4) => {
                __zr_tmp_4
            },
            Err(__zr_tmp_5) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_5.as_ref()) };
                '__zr_blk_1: {
                    rescued = true;
                }
            },
        }
    };
    println!("{}", rescued);
}
