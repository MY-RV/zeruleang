#![forbid(unsafe_code)]
// Generado por zer desde groups_switch.zr. No editar.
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
enum Mode {
    First,
    Second,
}
impl Mode {
    fn __zr_values_1() -> &'static [Self; 2] {
        &[Self::First, Self::Second]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "First" => (Some(Self::First), None),
            "Second" => (Some(Self::Second), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Mode")))),
        }
    }
}
impl ::std::fmt::Display for Mode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::First => "First",
            Self::Second => "Second",
        })
    }
}

fn grouped(n: i32) -> (i32, i32) {
    return (n, n + 1);
}

fn choose(mode: Mode) -> i32 {
    let choice: i32 = ('__zr_blk_4: {
    match mode {
        Mode::First => {
            let inner: i32 = {
                '__zr_blk_5: {
                    break '__zr_blk_5 4;
                }
            };
            break '__zr_blk_4 inner + 1;
        },
        Mode::Second => {
            break '__zr_blk_4 9;
        },
    }
});
    return choice * 2;
}

fn effectReturn(flag: bool) -> i32 {
    return {
        '__zr_blk_6: {
            match flag {
                true => {
                    break '__zr_blk_6 6;
                },
                false => {
                    break '__zr_blk_6 7;
                },
            }
        }
    };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let value: i32 = {
        '__zr_blk_7: {
            let selected: i32 = ('__zr_blk_8: {
    match Mode::First {
        Mode::First => {
            break '__zr_blk_8 ({
                '__zr_blk_9: {
                    let base: i32 = 4;
                    break '__zr_blk_9 base + 1;
                }
            });
        },
        Mode::Second => {
            break '__zr_blk_8 7;
        },
    }
});
            break '__zr_blk_7 selected * 2;
        }
    };
    println!("{}", value);
    println!("{} {}", choose(Mode::First), choose(Mode::Second));
    let nested: i32 = ('__zr_blk_10: {
    match true {
        true => {
            let first: i32 = {
                '__zr_blk_11: {
                    break '__zr_blk_11 ('__zr_blk_12: {
    match false {
        true => {
            break '__zr_blk_12 0;
        },
        false => {
            break '__zr_blk_12 3;
        },
    }
});
                }
            };
            break '__zr_blk_10 first + 1;
        },
        false => {
            break '__zr_blk_10 0;
        },
    }
});
    println!("{}", nested);
    let (a, b) = grouped(2);
    println!("{} {}", a, b);
    let optional: Option<i32> = {
        '__zr_blk_13: {
            break '__zr_blk_13 ('__zr_blk_14: {
    match false {
        true => {
            break '__zr_blk_14 Some(1);
        },
        false => {
            break '__zr_blk_14 None;
        },
    }
});
        }
    };
    println!("{}", (optional).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{} {}", effectReturn(true), effectReturn(false));
}
