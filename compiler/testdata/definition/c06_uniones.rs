#![forbid(unsafe_code)]
// Generado por zer desde c06_uniones.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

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

#[derive(Clone, Copy)]
pub(crate) enum __zr_union_1 {
    Case0(Circulo),
    Case1(Cuadrado),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum __zr_union_2 {
    Case0,
    Case1,
}
impl ::std::fmt::Display for __zr_union_2 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Case0 => write!(f, "{}", "escribir"),
            Self::Case1 => write!(f, "{}", "leer"),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum __zr_union_3 {
    Case0,
    Case1(u32),
}

#[derive(Clone, Copy)]
struct Circulo {
    radio: f64,
}

#[derive(Clone, Copy)]
struct Cuadrado {
    lado: f64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Direccion {
    Arriba,
    Abajo,
}
impl Direccion {
    fn __zr_values_1() -> &'static [Self; 2] {
        &[Self::Arriba, Self::Abajo]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Arriba" => (Some(Self::Arriba), None),
            "Abajo" => (Some(Self::Abajo), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Direccion")))),
        }
    }
}
impl ::std::fmt::Display for Direccion {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::Arriba => "Arriba",
            Self::Abajo => "Abajo",
        })
    }
}

fn subir() {
    println!("subir");
}

fn bajar() {
    println!("bajar");
}

fn area(figura: __zr_union_1) -> f64 {
    return ('__zr_blk_4: {
    match &(figura) {
        __zr_union_1::Case0(figura) => {
            break '__zr_blk_4 3.1416 * figura.radio * figura.radio;
        },
        __zr_union_1::Case1(figura) => {
            break '__zr_blk_4 figura.lado * figura.lado;
        },
    }
});
}

fn mover(d: Direccion) {
    match d {
        Direccion::Arriba => {
            subir();
        },
        Direccion::Abajo => {
            bajar();
        },
    }
}

fn main() {
    println!("{}", area(__zr_union_1::Case0(Circulo { radio: 1.0 })));
    println!("{}", area(__zr_union_1::Case1(Cuadrado { lado: 3.0 })));
    mover(Direccion::Arriba);
    mover(Direccion::Abajo);
}
