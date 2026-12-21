#![forbid(unsafe_code)]
// Generado por zer desde portilla_clone.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static + Send {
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
    pub(super) fn raise(error: super::ZrError) -> ! { ::std::panic::panic_any(error) }
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        let payload = match payload.downcast::<super::ZrError>() { Ok(error) => return *error, Err(payload) => payload };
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
        if let Some(e) = payload.downcast_ref::<super::ZrError>() { return e.to_string(); }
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
struct Puertas<T: ::std::clone::Clone + 'static> {
    entrada: ::zrrt::refs::RefLock<T>,
    salida: ::zrrt::refs::WriteLock<T>,
}

fn leer(p: &::zrrt::refs::RefLock<i32>) -> i32 {
    let (n, err) = (match '__zr_acquire_0: {
        let __zr_port_2 = &(p);
        let __zr_permit_3 = match __zr_port_2.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_1 = &*__zr_permit_3.__zr_get();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_4: {
                break '__zr_blk_4 (*__zr_locked_1);
            }
        })
    } { ::std::result::Result::Ok(__zr_value_5) => (Some(__zr_value_5), None), ::std::result::Result::Err(__zr_error_6) => (None, Some(__zr_error_6)) });
    if (err).is_some() {
        crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
    }
    return (n).unwrap();
}

fn prestar<'zr, T: ::std::clone::Clone + 'static>(p: &'zr T) -> &'zr T {
    return p;
}

fn devolver<'zr>(p: &'zr ::zrrt::refs::RefLock<i32>) -> &'zr ::zrrt::refs::RefLock<i32> {
    return p;
}

fn aplicar(f: &impl for<'zr_cb> Fn(&'zr_cb ::zrrt::refs::RefLock<i32>) -> ::std::result::Result<&'zr_cb ::zrrt::refs::RefLock<i32>, ::zrrt::refs::RefLock<i32>>, p: &::zrrt::refs::RefLock<i32>) -> i32 {
    return leer((match &((f)(p)) { Ok(__zr_view_7) => *__zr_view_7, Err(__zr_owned_8) => __zr_owned_8 }));
}

fn crear() -> Puertas<i32> {
    let r: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(20);
    println!("{}", aplicar(&({ let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb ::zrrt::refs::RefLock<i32>) -> ::std::result::Result<&'zr_cb ::zrrt::refs::RefLock<i32>, ::zrrt::refs::RefLock<i32>>> = ::std::boxed::Box::new(|__zr_arg_9: &::zrrt::refs::RefLock<i32>| ::std::result::Result::Ok((devolver)(__zr_arg_9))); __zr_callback }), &prestar::<::zrrt::refs::RefLock<i32>>(&((*(r).__zr_read())))));
    return Puertas::<i32> { entrada: <::zrrt::refs::RefLock<i32> as ::std::clone::Clone>::clone(&((*(r).__zr_read()))), salida: <::zrrt::refs::WriteLock<i32> as ::std::clone::Clone>::clone(&((*(r).__zr_write()))) };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let puertas: Puertas<i32> = crear();
    let lectores: Vec<::zrrt::refs::RefLock<i32>> = vec![<::zrrt::refs::RefLock<i32> as ::std::clone::Clone>::clone(&(puertas.entrada))];
    let caja: ::zrrt::refs::IRef<::zrrt::refs::RefLock<i32>> = ::zrrt::refs::IRef::__zr_new(<::zrrt::refs::RefLock<i32> as ::std::clone::Clone>::clone(&((lectores)[(0) as usize])));
    '__zr_acquire_10: {
        let __zr_port_12 = &(puertas.salida);
        let __zr_permit_13 = match __zr_port_12.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_10 };
        let __zr_locked_11 = &mut *__zr_permit_13.__zr_get_mut();
        let __zr_permit_13_body = __zr_permit_13.__zr_body();
        {
            (*__zr_locked_11) += 2;
        }
    };
    println!("{}", leer(&(*(caja).__zr_get())));
    let congelada: ::zrrt::refs::IRef<i32> = ::zrrt::refs::IRef::__zr_new(7);
    let p: ::zrrt::refs::RefLock<i32> = <::zrrt::refs::RefLock<i32> as ::std::clone::Clone>::clone(&((*(congelada).__zr_read())));
    println!("{}", leer(&p));
}
