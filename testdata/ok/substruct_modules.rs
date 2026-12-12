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
use crate::model::Usuario as U;
use crate::model::make;

pub(crate) trait Named: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named>;
    fn __zr_tmp_1(&self) -> &dyn Named;
    fn __zr_tmp_2(&mut self) -> &mut dyn Named;
    fn full<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Named> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Named for ::std::boxed::Box<dyn Named> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { Named::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> &dyn Named { &**self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Named { &mut **self }
    fn full<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { Named::full(&**self) }
}

#[derive(Clone, Copy)]
struct Usuario_direccion {
    x: i32,
}

fn show<'zr, T: ::std::clone::Clone + 'static + Named>(x: &'zr T) -> ::std::result::Result<&'zr str, String> {
    return Named::full(x);
}

fn accept(d: &crate::model::Usuario_direccion2) -> String {
    return d.full();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut u: U = U::new();
    println!("{}", accept(&u.direccion));
    let d: crate::model::Usuario_direccion2 = crate::model::Usuario_direccion2 { calle: String::from("Sol"), numero: 1, detalle: Some(crate::model::Usuario_direccion_detalle { mensaje: String::from("detalle") }) };
    println!("{}", (match &(show::<crate::model::Usuario_direccion2>(&(d))) { Ok(__zr_view_3) => *__zr_view_3, Err(__zr_owned_4) => &**__zr_owned_4 }));
    println!("{}", make("return"));
    println!("{}", crate::model::Usuario_direccion2::new("factory"));
    let typed: crate::model::Usuario_direccion2 = crate::model::Usuario_direccion2 { calle: String::from("typed"), numero: 5, detalle: None };
    println!("{}", typed);
    let xs: Vec<crate::model::Usuario_direccion2> = vec![crate::model::Usuario_direccion2 { calle: String::from("array"), numero: 6, detalle: None }];
    println!("{}", (xs)[(0) as usize]);
    let optional: Option<crate::model::Usuario_direccion2> = Some(crate::model::Usuario_direccion2 { calle: String::from("optional"), numero: 7, detalle: None });
    if (optional).is_some() {
        println!("{}", (optional).as_ref().unwrap());
    }
    let secret: crate::model::Usuario_secreto = crate::model::Usuario_secreto { codigo: 9 };
    println!("{}", secret.codigo);
    let empty: crate::model::Usuario_vacio = crate::model::Usuario_vacio {  };
    u.direccion = crate::model::Usuario_direccion2 { calle: String::from("assigned"), numero: 8, detalle: None };
    println!("{}", u.direccion);
}

mod model {

    #[derive(Clone)]
    pub(crate) struct Usuario {
        nombre: String,
        secreto: Usuario_secreto,
        pub(crate) direccion: Usuario_direccion2,
        vacio: Usuario_vacio,
        nullable: Option<Usuario_nullable>,
    }

    #[derive(Clone, Copy)]
    pub(crate) struct Usuario_secreto {
        pub(crate) codigo: i32,
    }

    #[derive(Clone)]
    pub(crate) struct Usuario_direccion2 {
        pub(crate) calle: String,
        pub(crate) numero: i32,
        pub(crate) detalle: Option<Usuario_direccion_detalle>,
    }

    #[derive(Clone)]
    pub(crate) struct Usuario_direccion_detalle {
        pub(crate) mensaje: String,
    }

    #[derive(Clone, Copy)]
    pub(crate) struct Usuario_vacio {
    }

    #[derive(Clone, Copy)]
    pub(crate) struct Usuario_nullable {
        valor: i32,
    }

    impl Usuario {
        pub(crate) fn new() -> Usuario {
            return Usuario { nombre: String::from("Ada"), secreto: Usuario_secreto { codigo: 1 }, direccion: Usuario_direccion2 { calle: String::from("Luna"), numero: 3, detalle: None }, vacio: Usuario_vacio {  }, nullable: None };
        }
    }

    impl Usuario_direccion2 {
        pub(crate) fn full(&self) -> String {
            return format!("{}:{}", self.calle, self.numero);
        }

        pub(crate) fn __zr_string(&self) -> String {
            return self.full();
        }

        pub(crate) fn new(calle: &str) -> Usuario_direccion2 {
            return Usuario_direccion2 { calle: calle.to_string(), numero: 2, detalle: None };
        }
    }

    impl crate::Named for Usuario_direccion2 {
        fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn crate::Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
        fn __zr_tmp_1(&self) -> &dyn crate::Named { self }
        fn __zr_tmp_2(&mut self) -> &mut dyn crate::Named { self }
        fn full<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Err(Usuario_direccion2::full(self)) }
    }

    impl ::std::fmt::Display for Usuario_direccion2 {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { write!(f, "{}", self.__zr_string()) }
    }

    pub(crate) fn make(calle: &str) -> Usuario_direccion2 {
        return Usuario_direccion2 { calle: calle.to_string(), numero: 4, detalle: None };
    }
}
