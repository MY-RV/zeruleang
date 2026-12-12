#![forbid(unsafe_code)]
// Generado por zer desde v0_audit_rescue_branch.zr. No editar.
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
    pub(super) struct Failure { pub message: ::std::string::String }
    pub(super) fn fail(message: &str) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string() })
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

fn primera() -> i32 {
    crate::zr_rt::fail(&("primera").to_string());
}

fn segunda() -> i32 {
    crate::zr_rt::fail(&("segunda").to_string());
}

fn elegir(listo: bool) -> i32 {
    let a: i32 = {
        '__zr_blk_0: {
            if listo {
                enum __zr_flow_1<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_1<(), i32> {
                    __zr_flow_1::Value({
                        return __zr_flow_1::Exit0(primera());
                    })
                })) {
                    Ok(__zr_flow_1::Value(__zr_tmp_2)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_1::Exit0(__zr_tmp_2)) => {
                        break '__zr_blk_0 __zr_tmp_2;
                    },
                    Err(__zr_tmp_3) => {
                        let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_3.as_ref()) };
                        break '__zr_blk_0 0;
                    },
                }
            } else {
                break '__zr_blk_0 segunda();
            }
        }
    };
    return a;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{}", elegir(true));
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_5: {
                println!("{}", elegir(false));
            }
        })) {
            Ok(__zr_tmp_6) => {
                __zr_tmp_6
            },
            Err(__zr_tmp_7) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_7.as_ref()) };
                '__zr_blk_5: {
                    println!("{}", e);
                }
            },
        }
    };
}
