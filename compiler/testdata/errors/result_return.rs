#![forbid(unsafe_code)]
// Generado por zer desde result_return.zr. No editar.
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
struct SinSaldo {
    falta: i32,
}

#[derive(Clone, Copy)]
struct Cuenta {
    falta: i32,
}

impl SinSaldo {
    pub fn errmsg(&self) -> String {
        return format!("faltan {} centavos", self.falta);
    }
}

impl Cuenta {
    fn cobrar(&self) -> ::std::result::Result<i32, ZrError> {
        return ::std::result::Result::Err((::std::boxed::Box::new(SinSaldo { falta: self.falta }) as ZrError));
    }
}

impl crate::ZrErrorTrait for SinSaldo {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn crate::ZrErrorTrait> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_error_view(&self) -> &dyn crate::ZrErrorTrait { self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn crate::ZrErrorTrait { self }
    fn errmsg(&self) -> String { SinSaldo::errmsg(self) }
}

fn numero() -> ::std::result::Result<i64, ZrError> {
    return ::std::result::Result::Ok(41i64);
}

fn reenviar() -> ::std::result::Result<i64, ZrError> {
    return numero();
}

fn vacio() -> ::std::result::Result<Option<i32>, ZrError> {
    return ::std::result::Result::Ok(None);
}

fn hecho() -> ::std::result::Result<(), ZrError> {
    return ::std::result::Result::Ok(());
}

fn reenviarHecho() -> ::std::result::Result<(), ZrError> {
    return hecho();
}

fn fallar(err: ZrError) -> ::std::result::Result<(), ZrError> {
    return ::std::result::Result::Err(err);
}

fn pareja() -> ::std::result::Result<(i32, i32), ZrError> {
    return ::std::result::Result::Ok((2, 3));
}

fn dosCanales() -> (Option<i32>, Option<ZrError>) {
    return (Some(7), Some(ZrError::from(("ambos").to_string())));
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let (n, err) = (match reenviar() { ::std::result::Result::Ok(__zr_value_0) => (Some(__zr_value_0), None), ::std::result::Result::Err(__zr_error_1) => (None, Some(__zr_error_1)) });
    if !(err).is_some() {
        println!("{}", (n).unwrap() + 1i64);
    }
    let (opt, optErr) = (match vacio() { ::std::result::Result::Ok(__zr_value_2) => (Some(__zr_value_2), None), ::std::result::Result::Err(__zr_error_3) => (None, Some(__zr_error_3)) });
    if !(optErr).is_some() && !((opt).as_ref().unwrap()).is_some() {
        println!("éxito sin valor");
    }
    let (_, hechoErr) = (match reenviarHecho() { ::std::result::Result::Ok(__zr_value_4) => ((), None), ::std::result::Result::Err(__zr_error_5) => ((), Some(__zr_error_5)) });
    if !(hechoErr).is_some() {
        println!("hecho");
    }
    let (_, fallo) = (match fallar(ZrError::from(("falló").to_string())) { ::std::result::Result::Ok(__zr_value_6) => ((), None), ::std::result::Result::Err(__zr_error_7) => ((), Some(__zr_error_7)) });
    if (fallo).is_some() {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((fallo).as_ref().unwrap())));
    }
    let (a, b, parErr) = (match pareja() { ::std::result::Result::Ok(__zr_value_8) => (Some(__zr_value_8.0), Some(__zr_value_8.1), None), ::std::result::Result::Err(__zr_error_9) => (None, None, Some(__zr_error_9)) });
    if !(parErr).is_some() {
        println!("{}", (a).unwrap() + (b).unwrap());
    }
    let c: Cuenta = Cuenta { falta: 17 };
    let (_, sinSaldo) = (match c.cobrar() { ::std::result::Result::Ok(__zr_value_10) => (Some(__zr_value_10), None), ::std::result::Result::Err(__zr_error_11) => (None, Some(__zr_error_11)) });
    if (sinSaldo).is_some() {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((sinSaldo).as_ref().unwrap())));
    }
    let callback: ::std::boxed::Box<dyn Fn() -> ::std::result::Result<i32, ZrError> + '_> = ::std::boxed::Box::new(|| ::std::result::Result::Ok(9));
    let (y, callbackErr) = (match (callback)() { ::std::result::Result::Ok(__zr_value_12) => (Some(__zr_value_12), None), ::std::result::Result::Err(__zr_error_13) => (None, Some(__zr_error_13)) });
    if !(callbackErr).is_some() {
        println!("{}", (y).unwrap());
    }
    let (ambos, mensaje) = dosCanales();
    if (ambos).is_some() && (mensaje).is_some() {
        println!("{}", (ambos).unwrap());
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((mensaje).as_ref().unwrap())));
    }
}
