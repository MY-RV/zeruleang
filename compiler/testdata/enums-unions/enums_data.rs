#![forbid(unsafe_code)]
// Generado por zer desde enums_data.zr. No editar.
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
struct Point {
    x: i32,
    y: i32,
}

#[derive(Clone, Copy)]
struct __zr_Info_data {
    x: i32,
}

#[derive(Clone, Copy)]
struct Holder {
    mode: Later,
}

#[derive(Clone)]
struct ___zr_Info_data {
    point: Point,
    nums: Vec<i32>,
    maybe: Option<String>,
    mode: Later,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Info {
    A,
    B,
}
impl Info {
    fn __zr_data_0_table() -> &'static [((i32, i32), &'static [i32], Option<&'static str>, Later); 2] {
        static DATA: [((i32, i32), &'static [i32], Option<&'static str>, Later); 2] = [
            ((1, 2), &[3, 4], Some("yes"), Later::B),
            ((5, 6), &[], None, Later::C),
        ];
        &DATA
    }
    fn __zr_data_0(self) -> ___zr_Info_data {
        ___zr_Info_data { point: Point { x: ((Self::__zr_data_0_table()[self as usize]).0).0, y: ((Self::__zr_data_0_table()[self as usize]).0).1 }, nums: ((Self::__zr_data_0_table()[self as usize]).1).iter().map(|__zr_item_4| (*__zr_item_4)).collect(), maybe: ((Self::__zr_data_0_table()[self as usize]).2).as_ref().map(|__zr_item_5| ((*__zr_item_5)).to_owned()), mode: (Self::__zr_data_0_table()[self as usize]).3 }
    }
    fn __zr_values_1() -> &'static [Self; 2] {
        &[Self::A, Self::B]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            "B" => (Some(Self::B), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Info")))),
        }
    }
    fn __zr_from_value_3(value: &___zr_Info_data) -> (Option<Self>, Option<ZrError>) {
        if value.point.x == ((Self::__zr_data_0_table()[0]).0).0 && value.point.y == ((Self::__zr_data_0_table()[0]).0).1 && value.nums.len() == ((Self::__zr_data_0_table()[0]).1).len() && value.nums.iter().zip(((Self::__zr_data_0_table()[0]).1).iter()).all(|(a, b)| (*a) == (*b)) && match ((value.maybe).as_ref(), (Self::__zr_data_0_table()[0]).2) { (Some(a), Some(b)) => (*a) == b, (None, None) => true, _ => false } && value.mode == (Self::__zr_data_0_table()[0]).3 { return (Some(Self::A), None); }
        if value.point.x == ((Self::__zr_data_0_table()[1]).0).0 && value.point.y == ((Self::__zr_data_0_table()[1]).0).1 && value.nums.len() == ((Self::__zr_data_0_table()[1]).1).len() && value.nums.iter().zip(((Self::__zr_data_0_table()[1]).1).iter()).all(|(a, b)| (*a) == (*b)) && match ((value.maybe).as_ref(), (Self::__zr_data_0_table()[1]).2) { (Some(a), Some(b)) => (*a) == b, (None, None) => true, _ => false } && value.mode == (Self::__zr_data_0_table()[1]).3 { return (Some(Self::B), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Info"))))
    }
    fn __zr_from_value_3_static(value: &((i32, i32), &'static [i32], Option<&'static str>, Later)) -> (Option<Self>, Option<ZrError>) {
        if (((*value)).0).0 == ((Self::__zr_data_0_table()[0]).0).0 && (((*value)).0).1 == ((Self::__zr_data_0_table()[0]).0).1 && (((*value)).1).len() == ((Self::__zr_data_0_table()[0]).1).len() && (((*value)).1).iter().zip(((Self::__zr_data_0_table()[0]).1).iter()).all(|(a, b)| (*a) == (*b)) && (match (((*value)).2, (Self::__zr_data_0_table()[0]).2) { (Some(a), Some(b)) => a == b, (None, None) => true, _ => false }) && ((*value)).3 == (Self::__zr_data_0_table()[0]).3 { return (Some(Self::A), None); }
        if (((*value)).0).0 == ((Self::__zr_data_0_table()[1]).0).0 && (((*value)).0).1 == ((Self::__zr_data_0_table()[1]).0).1 && (((*value)).1).len() == ((Self::__zr_data_0_table()[1]).1).len() && (((*value)).1).iter().zip(((Self::__zr_data_0_table()[1]).1).iter()).all(|(a, b)| (*a) == (*b)) && (match (((*value)).2, (Self::__zr_data_0_table()[1]).2) { (Some(a), Some(b)) => a == b, (None, None) => true, _ => false }) && ((*value)).3 == (Self::__zr_data_0_table()[1]).3 { return (Some(Self::B), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Info"))))
    }
}
impl ::std::fmt::Display for Info {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::A => "A",
            Self::B => "B",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Later {
    B,
    C,
}
impl Later {
    fn __zr_values_7() -> &'static [Self; 2] {
        &[Self::B, Self::C]
    }
    fn __zr_from_key_8(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "B" => (Some(Self::B), None),
            "C" => (Some(Self::C), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Later")))),
        }
    }
}
impl ::std::fmt::Display for Later {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::B => "B",
            Self::C => "C",
        })
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let a: Info = Info::A;
    let copy: Info = a;
    let mut d: ___zr_Info_data = { let __zr_entry_10 = &(Info::__zr_data_0_table()[(a) as usize]); ___zr_Info_data { point: Point { x: ((__zr_entry_10).0).0, y: ((__zr_entry_10).0).1 }, nums: ((__zr_entry_10).1).iter().map(|__zr_item_11| (*__zr_item_11)).collect(), maybe: ((__zr_entry_10).2).as_ref().map(|__zr_item_12| ((*__zr_item_12)).to_owned()), mode: (__zr_entry_10).3 } };
    println!("{} {} {} {} {} {}", a, copy, d.point.x, ((d.nums).len()), (d.maybe).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), d.mode);
    d.point.x = 8;
    { let __zr_tmp_13 = 9; let __zr_tmp_14 = &mut (d.nums); __zr_tmp_14.push(__zr_tmp_13);  };
    println!("{} {} {} {}", ((Info::__zr_data_0_table()[(a) as usize]).0).0, d.point.x, (((Info::__zr_data_0_table()[(a) as usize]).1).len()), ((d.nums).len()));
    let (k, err) = Info::__zr_from_value_3_static(&(Info::__zr_data_0_table()[(Info::A) as usize]));
    if !(err).is_some() {
        println!("{}", (k).unwrap());
    }
    let (b, err2) = Info::__zr_from_value_3_static(&(Info::__zr_data_0_table()[(Info::B) as usize]));
    if !(err2).is_some() {
        println!("{}", (b).unwrap());
    }
    let holder: Holder = Holder { mode: Later::B };
    println!("{}", holder.mode);
    let narrow: i64 = ('__zr_blk_15: {
    match true {
        true => {
            break '__zr_blk_15 1i64;
        },
        false => {
            break '__zr_blk_15 2i64;
        },
    }
});
    println!("{}", narrow);
    let data: ___zr_Info_data = ('__zr_blk_16: {
    match true {
        true => {
            break '__zr_blk_16 ({ let __zr_entry_17 = &(Info::__zr_data_0_table()[(Info::A) as usize]); ___zr_Info_data { point: Point { x: ((__zr_entry_17).0).0, y: ((__zr_entry_17).0).1 }, nums: ((__zr_entry_17).1).iter().map(|__zr_item_18| (*__zr_item_18)).collect(), maybe: ((__zr_entry_17).2).as_ref().map(|__zr_item_19| ((*__zr_item_19)).to_owned()), mode: (__zr_entry_17).3 } });
        },
        false => {
            break '__zr_blk_16 ({ let __zr_entry_20 = &(Info::__zr_data_0_table()[(Info::B) as usize]); ___zr_Info_data { point: Point { x: ((__zr_entry_20).0).0, y: ((__zr_entry_20).0).1 }, nums: ((__zr_entry_20).1).iter().map(|__zr_item_21| (*__zr_item_21)).collect(), maybe: ((__zr_entry_20).2).as_ref().map(|__zr_item_22| ((*__zr_item_22)).to_owned()), mode: (__zr_entry_20).3 } });
        },
    }
});
    println!("{}", data.point.y);
}
