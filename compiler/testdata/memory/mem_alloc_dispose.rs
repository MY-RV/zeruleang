#![forbid(unsafe_code)]
// Generado por zer desde mem_alloc_dispose.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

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
    pub(super) struct Failure { pub message: ::std::string::String }
    pub(super) fn fail(message: &str) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string() })
    }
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

#[derive(Clone)]
struct Ficha {
    id: usize,
}

impl Ficha {
    fn __zr_dispose(&self) {
        println!("suelta {}", self.id);
    }
}

impl ::std::ops::Drop for Ficha {
    fn drop(&mut self) { self.__zr_dispose(); }
}

fn hacer(i: usize) -> Ficha {
    if i == 2usize {
        crate::zr_rt::fail(&("falló map").to_string());
    }
    return Ficha { id: i };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    {
        '__zr_blk_0: {
            let mut fichas: Vec<Ficha> = { let __zr_tmp_1 = 3usize; let __zr_tmp_2 = &(::std::boxed::Box::new(|i: usize| Ficha { id: i + 10usize })); let mut __zr_tmp_3 = (::zrrt::System).alloc::<Ficha>(__zr_tmp_1); for __zr_tmp_4 in 0..__zr_tmp_1 { __zr_tmp_3.push((__zr_tmp_2)(__zr_tmp_4)); } __zr_tmp_3 };
            { let __zr_tmp_5 = Ficha { id: 13usize }; let __zr_tmp_6 = &mut (fichas); __zr_tmp_6.push(__zr_tmp_5);  };
            ::std::mem::drop(fichas);
            println!("cerrado");
        }
    };
    {
        '__zr_blk_7: {
            let mut pocas: Vec<Ficha> = (::zrrt::System).alloc::<Ficha>(8usize);
            { let __zr_tmp_8 = Ficha { id: 20usize }; let __zr_tmp_9 = Ficha { id: 21usize }; let __zr_tmp_10 = &mut (pocas); __zr_tmp_10.extend([__zr_tmp_8, __zr_tmp_9]);  };
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_12: {
                let parcial: Option<Vec<Ficha>> = { let __zr_tmp_13 = 5usize; let __zr_tmp_14 = &(::std::boxed::Box::new(hacer)); let mut __zr_tmp_15 = (::zrrt::System).try_alloc::<Ficha>(__zr_tmp_13); if let Some(__zr_tmp_16) = __zr_tmp_15.as_mut() { for __zr_tmp_17 in 0..__zr_tmp_13 { __zr_tmp_16.push((__zr_tmp_14)(__zr_tmp_17)); } } __zr_tmp_15 };
                println!("inesperado");
            }
        })) {
            Ok(__zr_tmp_18) => {
                __zr_tmp_18
            },
            Err(__zr_tmp_19) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_19);
                '__zr_blk_12: {
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    let relleno: Vec<Ficha> = { let __zr_tmp_20 = 2usize; let __zr_tmp_21 = Ficha { id: 30usize }; let mut __zr_tmp_22 = (::zrrt::System).alloc::<Ficha>(__zr_tmp_20); __zr_tmp_22.resize(__zr_tmp_20, __zr_tmp_21); __zr_tmp_22 };
}

mod zr_memory {
    pub(crate) use ::zrrt::owner::Memory;
    pub(crate) use ::zrrt::System as SystemMem;
    pub(crate) use ::zrrt::owner::Arena as ArenaMem;
}
