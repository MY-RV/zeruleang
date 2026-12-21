#![forbid(unsafe_code)]
// Generado por zer desde ref_box_exclusion.zr. No editar.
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
struct Cell {
    n: i32,
}

#[derive(Clone)]
struct State {
    left: Cell,
    right: Cell,
}

fn setBoth(left: &mut Cell, right: &mut Cell) {
    left.n += 1;
    right.n += 2;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r#box: ::zrrt::refs::Ref<State> = ::zrrt::refs::Ref::__zr_new(State { left: Cell { n: 0 }, right: Cell { n: 0 } });
    let other: ::zrrt::refs::Ref<State> = <::zrrt::refs::Ref<State> as ::std::clone::Clone>::clone(&(r#box));
    '__zr_acquire_0: {
        let __zr_port_2 = &(r#box);
        let __zr_port_2 = __zr_port_2.__zr_write();
        let __zr_permit_3 = match __zr_port_2.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 };
        let __zr_locked_1 = &mut *__zr_permit_3.__zr_get_mut();
        let __zr_permit_3_body = __zr_permit_3.__zr_body();
        {
            setBoth(&mut (*__zr_locked_1).left, &mut (*__zr_locked_1).right);
            let readErr: Option<ZrError> = ('__zr_acquire_4: {
                let __zr_port_7 = &(other);
                let __zr_port_7 = __zr_port_7.__zr_read();
                let __zr_permit_8 = match __zr_port_7.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_4 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                let __zr_locked_6 = &*__zr_permit_8.__zr_get();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_9: {
                        println!("{}", (*__zr_locked_6).left.n);
                    }
                })
            }).err();
            let writeErr: Option<ZrError> = ('__zr_acquire_10: {
                let __zr_port_12 = &(other);
                let __zr_port_12 = __zr_port_12.__zr_write();
                let __zr_permit_13 = match __zr_port_12.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_10 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                let __zr_locked_11 = &mut *__zr_permit_13.__zr_get_mut();
                let __zr_permit_13_body = __zr_permit_13.__zr_body();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_14: {
                        (*__zr_locked_11).right.n = 100;
                    }
                })
            }).err();
            println!("{}", (readErr).is_some() && (writeErr).is_some());
        }
    };
    '__zr_acquire_15: {
        let __zr_port_17 = &(other);
        let __zr_port_17 = __zr_port_17.__zr_read();
        let __zr_permit_18 = match __zr_port_17.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_15 };
        let __zr_locked_16 = &*__zr_permit_18.__zr_get();
        {
            println!("{}", (*__zr_locked_16).left.n + (*__zr_locked_16).right.n);
        }
    };
}
