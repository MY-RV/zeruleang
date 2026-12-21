#![forbid(unsafe_code)]
// Generado por zer desde optional_ownership.zr. No editar.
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

fn echo(s: &str) {
    println!("{}", s);
}

fn show(s: &Option<String>) {
    println!("{}", (s).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

fn showError<__zr_tmp_0: crate::ZrErrorTrait + ?Sized>(e: &__zr_tmp_0) {
    println!("{}", crate::ZrErrorTrait::errmsg(e));
}

fn copyOptional<'zr>(s: &'zr Option<String>) -> &'zr Option<String> {
    return s;
}

fn copyError<'zr, __zr_tmp_1: crate::ZrErrorTrait + ?Sized>(e: &'zr __zr_tmp_1) -> &'zr dyn crate::ZrErrorTrait {
    return (e).__zr_error_view();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{}", owned());
    let s: Option<String> = Some(String::from("hola"));
    println!("{}", (s).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (s).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    show(&s);
    show(&Some(("literal").to_string()));
    show(&None);
    let content: String = String::from("prestado");
    show(&Some((&content).to_string()));
    println!("{}", content);
    let built: ZrError = ZrError::from((&content).to_string());
    println!("{} {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&built)), content);
    if (s).is_some() {
        echo((s).as_deref().unwrap());
        echo((s).as_deref().unwrap());
        println!("{} {}", (s).as_deref().unwrap(), (s).as_deref().unwrap());
        let t: String = ((s).as_deref().unwrap()).to_string();
        println!("{}", t);
        println!("{}", (s).as_deref().unwrap());
    }
    let cloned: Option<String> = (*(&s)).clone();
    println!("{}", (cloned).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (s).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (copyOptional(&s)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (s).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let e: Option<ZrError> = Some(ZrError::from(("falló").to_string()));
    println!("{}", (e).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (e).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    if (e).is_some() {
        showError(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((e).as_ref().unwrap()));
        let ec: ZrError = (*((e).as_ref().unwrap())).clone();
        showError(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&ec));
        println!("{}", crate::ZrErrorTrait::errmsg(copyError(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((e).as_ref().unwrap()))));
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((e).as_ref().unwrap())));
    }
}

fn owned() -> String {
    let s: Option<String> = Some(String::from("mío"));
    if !(s).is_some() {
        return String::from("vacío");
    }
    return (s).unwrap();
}
