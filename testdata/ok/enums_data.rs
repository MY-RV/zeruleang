#![forbid(unsafe_code)]
// Generado por zer desde enums_data.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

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
enum Info {
    A,
    B,
}
impl Info {
    fn __zr_data_0(self) -> ___zr_Info_data {
        match self {
            Self::A => ___zr_Info_data { point: Point { x: 1, y: 2 }, nums: vec![3, 4], maybe: Some(String::from("yes")), mode: Later::B },
            Self::B => ___zr_Info_data { point: Point { x: 5, y: 6 }, nums: vec![], maybe: None, mode: Later::C },
        }
    }
    fn __zr_values_1() -> &'static [Self; 2] {
        &[Self::A, Self::B]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            "B" => (Some(Self::B), None),
            _ => (None, Some(ZrError { msg: String::from("key inválida para Info") })),
        }
    }
    fn __zr_from_value_3(value: &___zr_Info_data) -> (Option<Self>, Option<ZrError>) {
        if value.point.x == 1 && value.point.y == 2 && value.nums.len() == 2 && value.nums[0] == 3 && value.nums[1] == 4 && value.maybe.as_ref().is_some_and(|v| (*v) == "yes") && value.mode == Later::B { return (Some(Self::A), None); }
        if value.point.x == 5 && value.point.y == 6 && value.nums.len() == 0 && value.maybe.is_none() && value.mode == Later::C { return (Some(Self::B), None); }
        (None, Some(ZrError { msg: String::from("valor inválido para Info") }))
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
enum Later {
    B,
    C,
}
impl Later {
    fn __zr_values_5() -> &'static [Self; 2] {
        &[Self::B, Self::C]
    }
    fn __zr_from_key_6(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "B" => (Some(Self::B), None),
            "C" => (Some(Self::C), None),
            _ => (None, Some(ZrError { msg: String::from("key inválida para Later") })),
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
    let mut d: ___zr_Info_data = a.__zr_data_0();
    println!("{} {} {} {} {} {}", a, copy, d.point.x, ((d.nums).len()), (d.maybe).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), d.mode);
    d.point.x = 8;
    { let __zr_tmp_8 = 9; let __zr_tmp_9 = &mut (d.nums); __zr_tmp_9.push(__zr_tmp_8);  };
    println!("{} {} {} {}", a.__zr_data_0().point.x, d.point.x, ((a.__zr_data_0().nums).len()), ((d.nums).len()));
    let (k, err) = Info::__zr_from_value_3(&Info::A.__zr_data_0());
    if !(err).is_some() {
        println!("{}", (k).unwrap());
    }
    let (b, err2) = Info::__zr_from_value_3(&Info::B.__zr_data_0());
    if !(err2).is_some() {
        println!("{}", (b).unwrap());
    }
    let holder: Holder = Holder { mode: Later::B };
    println!("{}", holder.mode);
    let narrow: i64 = ('__zr_blk_10: {
    match true {
        true => {
            break '__zr_blk_10 1i64;
        },
        false => {
            break '__zr_blk_10 2i64;
        },
    }
});
    println!("{}", narrow);
    let data: ___zr_Info_data = ('__zr_blk_11: {
    match true {
        true => {
            break '__zr_blk_11 Info::A.__zr_data_0();
        },
        false => {
            break '__zr_blk_11 Info::B.__zr_data_0();
        },
    }
});
    println!("{}", data.point.y);
}
