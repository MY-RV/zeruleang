#![forbid(unsafe_code)]
// Generado por zer desde batch3_data.zr. No editar.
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
pub(crate) enum __zr_union_2 {
    Case0(Circle),
    Case1(i32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum __zr_union_3 {
    Case0,
    Case1,
}
impl ::std::fmt::Display for __zr_union_3 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Case0 => write!(f, "{}", '\u{61}'),
            Self::Case1 => write!(f, "{}", '\u{62}'),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum __zr_union_4 {
    Case0,
    Case1,
}
impl ::std::fmt::Display for __zr_union_4 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Case0 => write!(f, "{}", 1.5),
            Self::Case1 => write!(f, "{}", 2.5),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum __zr_union_5 {
    Case0,
    Case1,
}
impl ::std::fmt::Display for __zr_union_5 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Case0 => write!(f, "{}", 1.5f32),
            Self::Case1 => write!(f, "{}", 2.5f32),
        }
    }
}

#[derive(Clone, Copy)]
struct Circle {
    radius: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum ByteCode {
    A,
    B,
}
impl ByteCode {
    fn __zr_data_0_table() -> &'static [u8; 2] {
        static DATA: [u8; 2] = [
            1u8,
            2u8,
        ];
        &DATA
    }
    fn __zr_data_0(self) -> u8 {
        Self::__zr_data_0_table()[self as usize]
    }
    fn __zr_values_1() -> &'static [Self; 2] {
        &[Self::A, Self::B]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            "B" => (Some(Self::B), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para ByteCode")))),
        }
    }
    fn __zr_from_value_3(value: u8) -> (Option<Self>, Option<ZrError>) {
        if value == Self::__zr_data_0_table()[0] { return (Some(Self::A), None); }
        if value == Self::__zr_data_0_table()[1] { return (Some(Self::B), None); }
        (None, Some(ZrError::from(String::from("valor inválido para ByteCode"))))
    }
    fn __zr_from_value_3_static(value: &u8) -> (Option<Self>, Option<ZrError>) {
        if (*value) == Self::__zr_data_0_table()[0] { return (Some(Self::A), None); }
        if (*value) == Self::__zr_data_0_table()[1] { return (Some(Self::B), None); }
        (None, Some(ZrError::from(String::from("valor inválido para ByteCode"))))
    }
}
impl ::std::fmt::Display for ByteCode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::A => "A",
            Self::B => "B",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Data {
    A,
    B,
}
impl Data {
    fn __zr_data_4_table() -> &'static [&'static [i32]; 2] {
        static DATA: [&'static [i32]; 2] = [
            &[1],
            &[2, 3],
        ];
        &DATA
    }
    fn __zr_data_4(self) -> Vec<i32> {
        (Self::__zr_data_4_table()[self as usize]).iter().map(|__zr_item_8| (*__zr_item_8)).collect()
    }
    fn __zr_values_5() -> &'static [Self; 2] {
        &[Self::A, Self::B]
    }
    fn __zr_from_key_6(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            "B" => (Some(Self::B), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Data")))),
        }
    }
    fn __zr_from_value_7(value: &[i32]) -> (Option<Self>, Option<ZrError>) {
        if value.len() == (Self::__zr_data_4_table()[0]).len() && value.iter().zip((Self::__zr_data_4_table()[0]).iter()).all(|(a, b)| (*a) == (*b)) { return (Some(Self::A), None); }
        if value.len() == (Self::__zr_data_4_table()[1]).len() && value.iter().zip((Self::__zr_data_4_table()[1]).iter()).all(|(a, b)| (*a) == (*b)) { return (Some(Self::B), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Data"))))
    }
    fn __zr_from_value_7_static(value: &&'static [i32]) -> (Option<Self>, Option<ZrError>) {
        if ((*value)).len() == (Self::__zr_data_4_table()[0]).len() && ((*value)).iter().zip((Self::__zr_data_4_table()[0]).iter()).all(|(a, b)| (*a) == (*b)) { return (Some(Self::A), None); }
        if ((*value)).len() == (Self::__zr_data_4_table()[1]).len() && ((*value)).iter().zip((Self::__zr_data_4_table()[1]).iter()).all(|(a, b)| (*a) == (*b)) { return (Some(Self::B), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Data"))))
    }
}
impl ::std::fmt::Display for Data {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::A => "A",
            Self::B => "B",
        })
    }
}

fn nested(__zr_group_1: &(i32,)) -> i32 {
    return __zr_group_1.0;
}

fn space() -> ((i32,),) {
    return ((1,),);
}

fn tuples() -> (i32, (i32, i32)) {
    return (3, (4, 5));
}

fn spaceTuple() -> ((i32,), i32) {
    return ((6,), 7);
}

fn radius(u: __zr_union_2) -> i32 {
    return ('__zr_blk_9: {
    match &(u) {
        __zr_union_2::Case0(u) => {
            break '__zr_blk_9 u.radius;
        },
        __zr_union_2::Case1(u) => {
            break '__zr_blk_9 (*u);
        },
    }
});
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    match 1.5 {
        __zr_tmp_10 if __zr_tmp_10 == 1.4 || __zr_tmp_10 == 1.5 => {
            println!("decimal");
        },
        _ => {},
    }
    match 1.0 {
        _ => {
            println!("else");
        },
    }
    let (__zr_group_21,) = space();
    println!("{}", __zr_group_21.0);
    println!("{}", nested(&(2,)));
    let (a, b) = tuples();
    println!("{} {} {}", a, b.0, b.1);
    let (opts, n) = spaceTuple();
    println!("{} {}", opts.0, n);
    println!("{}", radius(__zr_union_2::Case0(Circle { radius: 8 })));
    println!("{}", radius(__zr_union_2::Case1(9)));
    let l: __zr_union_3 = __zr_union_3::Case0;
    match &(l) {
        __zr_union_3::Case0 => {
            println!("a");
        },
        __zr_union_3::Case1 => {
            println!("b");
        },
    }
    let f: __zr_union_4 = __zr_union_4::Case0;
    match &(f) {
        __zr_union_4::Case0 => {
            println!("uno");
        },
        __zr_union_4::Case1 => {
            println!("dos");
        },
    }
    let x: f32 = 2.5f32;
    let small: __zr_union_5 = __zr_union_5::Case0;
    let (found, _) = (match { match x { __zr_tmp_11 if __zr_tmp_11 == 1.5f32 => ::std::result::Result::Ok(__zr_union_5::Case0), __zr_tmp_12 if __zr_tmp_12 == 2.5f32 => ::std::result::Result::Ok(__zr_union_5::Case1), _ => ::std::result::Result::Err(ZrError::from(String::from("valor inválido para unión"))) } } { ::std::result::Result::Ok(__zr_value_13) => (Some(__zr_value_13), None), ::std::result::Result::Err(__zr_error_14) => (None, Some(__zr_error_14)) });
    println!("{} {}", small, (match found { Some(__zr_tmp_15) => __zr_tmp_15, None => small }));
    println!("{}", ByteCode::__zr_data_0_table()[(ByteCode::B) as usize]);
    let mut values: Vec<i32> = (Data::__zr_data_4_table()[(Data::B) as usize]).iter().map(|__zr_item_16| (*__zr_item_16)).collect();
    { let __zr_tmp_17 = 4; let __zr_tmp_18 = &mut (values); __zr_tmp_18.push(__zr_tmp_17);  };
    println!("{} {} {}", (Data::__zr_data_4_table()[(Data::B) as usize])[(0) as usize], ((Data::__zr_data_4_table()[(Data::B) as usize]).len()), ((values).len()));
    let (data, _) = Data::__zr_from_value_7(&(vec![2, 3]));
    println!("{}", (match data { Some(__zr_tmp_19) => __zr_tmp_19, None => Data::A }));
}
