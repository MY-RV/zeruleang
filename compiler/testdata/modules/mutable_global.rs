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
use crate::values::sumar;
use crate::values::leer;

pub(crate) trait Lectura: 'static + Send + Sync {
    fn __zr_tmp_7(&self) -> ::std::boxed::Box<dyn Lectura>;
    fn __zr_tmp_8(&self) -> &dyn Lectura;
    fn __zr_tmp_9(&mut self) -> &mut dyn Lectura;
    fn leerX(&self) -> i32;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Lectura> {
    fn clone(&self) -> Self { self.__zr_tmp_7() }
}
impl Lectura for ::std::boxed::Box<dyn Lectura> {
    fn __zr_tmp_7(&self) -> ::std::boxed::Box<dyn Lectura> { Lectura::__zr_tmp_7(&**self) }
    fn __zr_tmp_8(&self) -> &dyn Lectura { &**self }
    fn __zr_tmp_9(&mut self) -> &mut dyn Lectura { &mut **self }
    fn leerX(&self) -> i32 { Lectura::leerX(&**self) }
}
#[allow(non_upper_case_globals)]
static __zr_global_0: ::zrrt::global::Global<Recurso> = ::zrrt::global::Global::__zr_new(|| Recurso { valor: 10 });
#[allow(non_upper_case_globals)]
static __zr_global_1: ::zrrt::global::Global<i32> = ::zrrt::global::Global::__zr_new(|| 10);
#[allow(non_upper_case_globals)]
static __zr_global_2: ::zrrt::global::Global<Vec<i32>> = ::zrrt::global::Global::__zr_new(|| vec![2, 3]);
#[allow(non_upper_case_globals)]
static __zr_global_3: ::zrrt::global::Global<Punto> = ::zrrt::global::Global::__zr_new(|| Punto { x: 1 });
#[allow(non_upper_case_globals)]
static __zr_global_4: ::zrrt::global::Global<::std::boxed::Box<dyn Lectura>> = ::zrrt::global::Global::__zr_new(|| ::std::boxed::Box::new(Punto { x: 9 }));

#[derive(Clone)]
struct Recurso {
    valor: i32,
}

#[derive(Clone, Copy)]
struct Punto {
    x: i32,
}

impl Recurso {
    fn __zr_dispose(&self) {
        println!("soltado");
    }
}

impl Punto {
    fn leerX(&self) -> i32 {
        return self.x;
    }
}

impl Lectura for Punto {
    fn __zr_tmp_7(&self) -> ::std::boxed::Box<dyn Lectura> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_8(&self) -> &dyn Lectura { self }
    fn __zr_tmp_9(&mut self) -> &mut dyn Lectura { self }
    fn leerX(&self) -> i32 { Punto::leerX(self) }
}

impl ::std::ops::Drop for Recurso {
    fn drop(&mut self) { self.__zr_dispose(); }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{}", Lectura::leerX(::std::convert::AsRef::<dyn Lectura>::as_ref(&(*crate::__zr_global_4.__zr_read()))));
    println!("{}", (*crate::__zr_global_0.__zr_read()).valor);
    println!("{}", crate::values::__zr_global_5.__zr_copy());
    {
        let __zr_tmp_10 = crate::values::__zr_global_5.__zr_copy() + crate::__zr_global_1.__zr_copy();
        (*crate::values::__zr_global_5.__zr_write()) = __zr_tmp_10;
    }
    sumar();
    println!("{}", leer());
    {
        let __zr_tmp_11 = crate::values::__zr_global_5.__zr_copy();
        let __zr_tmp_12 = (0) as usize;
        { let _ = &(((*crate::__zr_global_2.__zr_write()))[__zr_tmp_12]); }
        ((*crate::__zr_global_2.__zr_write()))[__zr_tmp_12] = __zr_tmp_11;
    }
    {
        let __zr_tmp_13 = ((*crate::__zr_global_2.__zr_read()))[(0) as usize];
        (*crate::__zr_global_3.__zr_write()).x += __zr_tmp_13;
    }
    println!("{}", (*crate::__zr_global_3.__zr_read()).x);
    let anterior: String = (*crate::values::__zr_global_6.__zr_read()).clone();
    {
        let __zr_tmp_14 = String::from("fin");
        (*crate::values::__zr_global_6.__zr_write()) = __zr_tmp_14;
    }
    println!("{} {}", anterior, (*crate::values::__zr_global_6.__zr_read()));
}

mod values {
    #[allow(non_upper_case_globals)]
    pub static __zr_global_5: ::zrrt::global::Global<i32> = ::zrrt::global::Global::__zr_new(|| 6);
    #[allow(non_upper_case_globals)]
    pub(crate) static __zr_global_6: ::zrrt::global::Global<String> = ::zrrt::global::Global::__zr_new(|| String::from("inicio"));

    pub fn sumar() {
        {
            let __zr_tmp_15 = 1;
            (*crate::values::__zr_global_5.__zr_write()) += __zr_tmp_15;
        }
    }

    pub fn leer() -> i32 {
        return crate::values::__zr_global_5.__zr_copy();
    }
}
