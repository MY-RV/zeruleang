#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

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
use crate::utiles_ext::probarExtensiones;

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let xs: Vec<i32> = vec![];
    if crate::utiles_ext::ZrExtensionVacio::vacio(&(xs)) {
        println!("no hay nada");
    }
    probarExtensiones();
}

mod utiles_ext {

    pub(crate) trait Nombrado: 'static {
        fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Nombrado>;
        fn __zr_tmp_1(&self) -> &dyn Nombrado;
        fn __zr_tmp_2(&mut self) -> &mut dyn Nombrado;
        fn nombre<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String>;
    }
    impl ::std::clone::Clone for ::std::boxed::Box<dyn Nombrado> {
        fn clone(&self) -> Self { self.__zr_tmp_0() }
    }
    impl Nombrado for ::std::boxed::Box<dyn Nombrado> {
        fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Nombrado> { Nombrado::__zr_tmp_0(&**self) }
        fn __zr_tmp_1(&self) -> &dyn Nombrado { &**self }
        fn __zr_tmp_2(&mut self) -> &mut dyn Nombrado { &mut **self }
        fn nombre<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { Nombrado::nombre(&**self) }
    }

    #[derive(Clone, Copy)]
    struct Persona {
    }

    impl Persona {
        fn nombre(&self) -> String {
            return String::from("Ana");
        }
    }

    impl Nombrado for Persona {
        fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Nombrado> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
        fn __zr_tmp_1(&self) -> &dyn Nombrado { self }
        fn __zr_tmp_2(&mut self) -> &mut dyn Nombrado { self }
        fn nombre<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Err(Persona::nombre(self)) }
    }

    pub(crate) trait ZrExtensionSaludar {
        fn saludar(&self) -> String;
    }
    impl<__zr_tmp_3: Nombrado + ?Sized> ZrExtensionSaludar for __zr_tmp_3 {
        fn saludar(&self) -> String {
            return format!("Hola, {}", (match &(Nombrado::nombre(self)) { Ok(__zr_view_4) => *__zr_view_4, Err(__zr_owned_5) => &**__zr_owned_5 }));
        }
    }

    pub(crate) trait ZrExtensionEsCero {
        fn esCero(&self) -> bool;
    }
    impl ZrExtensionEsCero for i32 {
        fn esCero(&self) -> bool {
            return (*self) == 0;
        }
    }

    pub(crate) trait ZrExtensionAgregarCero {
        fn agregarCero(&mut self);
    }
    impl ZrExtensionAgregarCero for Vec<i32> {
        fn agregarCero(&mut self) {
            { let __zr_tmp_6 = 0; let __zr_tmp_7 = &mut (*(self)); __zr_tmp_7.push(__zr_tmp_6);  };
        }
    }

    pub(crate) trait ZrExtensionVacio<T: ::std::clone::Clone + 'static> {
        fn vacio(&self) -> bool;
    }
    impl<T: ::std::clone::Clone + 'static> ZrExtensionVacio<T> for Vec<T> {
        fn vacio(&self) -> bool {
            return ((self).len()) == 0usize;
        }
    }

    pub(crate) fn probarExtensiones() {
        let p: Persona = Persona {  };
        println!("{}", ZrExtensionSaludar::saludar(&(p)));
        println!("{}", ZrExtensionEsCero::esCero(&(0)));
        let mut xs: Vec<i32> = vec![];
        ZrExtensionAgregarCero::agregarCero(&mut (xs));
        println!("{}", (xs)[(0) as usize]);
        let ys: Vec<String> = vec![];
        println!("{}", ZrExtensionVacio::vacio(&(ys)));
    }
}
