#![forbid(unsafe_code)]
// Generado por zer desde rescue_pair.zr. No editar.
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
    pub(super) struct Failure { pub message: ::std::string::String, pub origin: Option<u64> }
    pub(super) fn fail(message: &str, origin: Option<u64>) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string(), origin })
    }
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        if let Some(e) = payload.downcast_ref::<Failure>() { return e.message.clone(); }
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
struct Report {
    code: i32,
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    '__zr_blk_0: for n in 0..4 {
        let (report, err) = {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_2: {
                    break '__zr_blk_2 runJob(n);
                }
            })) {
                Ok(__zr_tmp_3) => {
                    __zr_tmp_3
                },
                Err(__zr_tmp_4) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_4.as_ref()) };
                    '__zr_blk_2: {
                        break '__zr_blk_2 (None, Some(e));
                    }
                },
            }
        };
        if (err).is_some() {
            println!("{}", (err).as_ref().unwrap());
            continue '__zr_blk_0;
        }
        println!("{}", (report).as_ref().unwrap().code);
    }
}

fn runJob(n: i32) -> (Option<Report>, Option<ZrError>) {
    if n == 1 {
        return (None, Some(ZrError { msg: ("falló").to_string() }));
    }
    if n == 2 {
        crate::zr_rt::fail(&("se detuvo").to_string(), None);
    }
    return (Some(Report { code: n }), None);
}
