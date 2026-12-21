#![forbid(unsafe_code)]
// Generado por zer desde c15_interfaces.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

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

pub(crate) trait Cerrable: 'static {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Cerrable>;
    fn __zr_tmp_4(&self) -> &dyn Cerrable;
    fn __zr_tmp_5(&mut self) -> &mut dyn Cerrable;
    fn cerrar(&mut self);
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Cerrable> {
    fn clone(&self) -> Self { self.__zr_tmp_3() }
}
impl Cerrable for ::std::boxed::Box<dyn Cerrable> {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Cerrable> { Cerrable::__zr_tmp_3(&**self) }
    fn __zr_tmp_4(&self) -> &dyn Cerrable { &**self }
    fn __zr_tmp_5(&mut self) -> &mut dyn Cerrable { &mut **self }
    fn cerrar(&mut self) { Cerrable::cerrar(&mut **self) }
}

#[derive(Clone)]
struct Archivo {
    ruta: String,
    abierto: bool,
}

impl Archivo {
    fn nombre(&self) -> String {
        return format!("archivo {}", self.ruta);
    }

    fn cerrar(&mut self) {
        self.abierto = false;
    }
}

impl Nombrado for Archivo {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Nombrado> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Nombrado { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Nombrado { self }
    fn nombre<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Err(Archivo::nombre(self)) }
}

impl Cerrable for Archivo {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Cerrable> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_4(&self) -> &dyn Cerrable { self }
    fn __zr_tmp_5(&mut self) -> &mut dyn Cerrable { self }
    fn cerrar(&mut self) { Archivo::cerrar(self) }
}

fn describir<'zr, __zr_tmp_6: Nombrado + ?Sized>(a: &'zr __zr_tmp_6) -> ::std::result::Result<&'zr str, String> {
    return Nombrado::nombre(a);
}

fn cerrar<__zr_tmp_7: Cerrable + ?Sized>(a: &mut __zr_tmp_7) {
    Cerrable::cerrar(&mut *a);
}

fn main() {
    let mut a: Archivo = Archivo { ruta: String::from("nota"), abierto: true };
    println!("{}", (match &(describir(&a)) { Ok(__zr_view_8) => *__zr_view_8, Err(__zr_owned_9) => &**__zr_owned_9 }));
    cerrar(&mut a);
    println!("{}", a.abierto);
}
