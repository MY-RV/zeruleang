#![forbid(unsafe_code)]
// Generado por zer desde c06_enums.zr. No editar.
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
struct __zr_Nota_data {
    puntos: i32,
    aprueba: bool,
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Codigo {
    Ok,
    Ausente,
}
impl Codigo {
    fn __zr_data_4_table() -> &'static [i32; 2] {
        static DATA: [i32; 2] = [
            200,
            404,
        ];
        &DATA
    }
    fn __zr_data_4(self) -> i32 {
        Self::__zr_data_4_table()[self as usize]
    }
    fn __zr_values_5() -> &'static [Self; 2] {
        &[Self::Ok, Self::Ausente]
    }
    fn __zr_from_key_6(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Ok" => (Some(Self::Ok), None),
            "Ausente" => (Some(Self::Ausente), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Codigo")))),
        }
    }
    fn __zr_from_value_7(value: i32) -> (Option<Self>, Option<ZrError>) {
        if value == Self::__zr_data_4_table()[0] { return (Some(Self::Ok), None); }
        if value == Self::__zr_data_4_table()[1] { return (Some(Self::Ausente), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Codigo"))))
    }
    fn __zr_from_value_7_static(value: &i32) -> (Option<Self>, Option<ZrError>) {
        if (*value) == Self::__zr_data_4_table()[0] { return (Some(Self::Ok), None); }
        if (*value) == Self::__zr_data_4_table()[1] { return (Some(Self::Ausente), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Codigo"))))
    }
}
impl ::std::fmt::Display for Codigo {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::Ok => "Ok",
            Self::Ausente => "Ausente",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Nota {
    A,
    F,
}
impl Nota {
    fn __zr_data_8_table() -> &'static [(i32, bool); 2] {
        static DATA: [(i32, bool); 2] = [
            (4, true),
            (0, false),
        ];
        &DATA
    }
    fn __zr_data_8(self) -> __zr_Nota_data {
        __zr_Nota_data { puntos: (Self::__zr_data_8_table()[self as usize]).0, aprueba: (Self::__zr_data_8_table()[self as usize]).1 }
    }
    fn __zr_values_9() -> &'static [Self; 2] {
        &[Self::A, Self::F]
    }
    fn __zr_from_key_10(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            "F" => (Some(Self::F), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Nota")))),
        }
    }
    fn __zr_from_value_11(value: &__zr_Nota_data) -> (Option<Self>, Option<ZrError>) {
        if value.puntos == (Self::__zr_data_8_table()[0]).0 && value.aprueba == (Self::__zr_data_8_table()[0]).1 { return (Some(Self::A), None); }
        if value.puntos == (Self::__zr_data_8_table()[1]).0 && value.aprueba == (Self::__zr_data_8_table()[1]).1 { return (Some(Self::F), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Nota"))))
    }
    fn __zr_from_value_11_static(value: &(i32, bool)) -> (Option<Self>, Option<ZrError>) {
        if ((*value)).0 == (Self::__zr_data_8_table()[0]).0 && ((*value)).1 == (Self::__zr_data_8_table()[0]).1 { return (Some(Self::A), None); }
        if ((*value)).0 == (Self::__zr_data_8_table()[1]).0 && ((*value)).1 == (Self::__zr_data_8_table()[1]).1 { return (Some(Self::F), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Nota"))))
    }

    fn buena(self) -> bool {
        return (Nota::__zr_data_8_table()[(self) as usize]).0 > 3;
    }
}
impl ::std::fmt::Display for Nota {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::A => "A",
            Self::F => "F",
        })
    }
}

fn main() {
    let c: Codigo = Codigo::Ok;
    println!("{} {}", c, Codigo::__zr_data_4_table()[(c) as usize]);
    let puntos: i32 = (Nota::__zr_data_8_table()[(Nota::A) as usize]).0;
    let buena: bool = Nota::A.buena();
    for nota in (Nota::__zr_values_9()).iter() {
        println!("{}", (*nota));
    }
    let porClave: (Option<Codigo>, Option<ZrError>) = Codigo::__zr_from_key_6("Ok");
    let porValor: (Option<Codigo>, Option<ZrError>) = Codigo::__zr_from_value_7(404);
    println!("{} {}", puntos, buena);
    let (clave, errClave) = porClave;
    let (valor, errValor) = porValor;
    if !(errClave).is_some() && !(errValor).is_some() {
        println!("{} {}", (clave).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (valor).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    }
}
