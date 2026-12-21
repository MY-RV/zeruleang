#![forbid(unsafe_code)]
// Generado por zer desde switch.zr. No editar.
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
struct __zr_Grade_data {
    points: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Grade {
    A,
    F,
}
impl Grade {
    fn __zr_data_0_table() -> &'static [(i32,); 2] {
        static DATA: [(i32,); 2] = [
            (4,),
            (0,),
        ];
        &DATA
    }
    fn __zr_data_0(self) -> __zr_Grade_data {
        __zr_Grade_data { points: (Self::__zr_data_0_table()[self as usize]).0 }
    }
    fn __zr_values_1() -> &'static [Self; 2] {
        &[Self::A, Self::F]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            "F" => (Some(Self::F), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Grade")))),
        }
    }
    fn __zr_from_value_3(value: &__zr_Grade_data) -> (Option<Self>, Option<ZrError>) {
        if value.points == (Self::__zr_data_0_table()[0]).0 { return (Some(Self::A), None); }
        if value.points == (Self::__zr_data_0_table()[1]).0 { return (Some(Self::F), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Grade"))))
    }
    fn __zr_from_value_3_static(value: &(i32,)) -> (Option<Self>, Option<ZrError>) {
        if ((*value)).0 == (Self::__zr_data_0_table()[0]).0 { return (Some(Self::A), None); }
        if ((*value)).0 == (Self::__zr_data_0_table()[1]).0 { return (Some(Self::F), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Grade"))))
    }
}
impl ::std::fmt::Display for Grade {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::A => "A",
            Self::F => "F",
        })
    }
}

fn label(g: Grade) -> String {
    return ('__zr_blk_4: {
    match g {
        Grade::A => {
            break '__zr_blk_4 String::from("top");
        },
        Grade::F => {
            let t: String = String::from("low");
            break '__zr_blk_4 t;
        },
    }
});
}

fn guard(n: i32) -> i32 {
    match n {
        1 | 2 => {
            return 10;
        },
        _ => {
            return 20;
        },
    }
}

fn choose(b: bool) -> i32 {
    return ('__zr_blk_5: {
    match b {
        true => {
            '__zr_blk_6: loop {
                if b {
                    break '__zr_blk_5 3;
                }
                break '__zr_blk_6;
            }
            break '__zr_blk_5 4;
        },
        false => {
            break '__zr_blk_5 5;
        },
    }
});
}

fn voidSwitch() {
    match true {
        true => {
            println!("void switch");
        },
        false => {
            println!("no");
        },
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    voidSwitch();
    println!("{} {}", label(Grade::A), label(Grade::F));
    let n: usize = ((Grade::__zr_values_1()).len());
    match n {
        1usize | 2usize => {
            println!("pocos");
        },
        _ => {
            println!("varios");
        },
    }
    match n {
        1usize => {
            println!("no");
        },
        _ => {
        },
    }
    let mut s: String = String::from("hola");
    println!("{}", ('__zr_blk_7: {
    match s.as_str() {
        "hola" | "hi" => {
            break '__zr_blk_7 String::from("saludo");
        },
        _ => {
            break '__zr_blk_7 String::from("otro");
        },
    }
}));
    match "bye" {
        "bye" => {
            println!("despedida");
        },
        _ => {
        },
    }
    match true {
        true => {
            println!("sí");
        },
        false => {
            println!("no");
        },
    }
    println!("{} {} {} {}", guard(1), guard(3), choose(true), choose(false));
    let optional: Option<i32> = ('__zr_blk_8: {
    match false {
        true => {
            break '__zr_blk_8 Some(1);
        },
        false => {
            break '__zr_blk_8 None;
        },
    }
});
    println!("{}", (optional).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let count: usize = ((('__zr_blk_9: {
    match true {
        true => {
            break '__zr_blk_9 vec![Grade::A];
        },
        false => {
            break '__zr_blk_9 vec![Grade::F];
        },
    }
})).len());
    println!("{}", count);
    match s.as_str() {
        "hola" => {
            s = String::from("cambio");
        },
        _ => {
        },
    }
    println!("{}", s);
    let nested: i32 = ('__zr_blk_10: {
    match 0 {
        _ => {
            match true {
                true => {
                    break '__zr_blk_10 8;
                },
                false => {
                    break '__zr_blk_10 9;
                },
            }
        },
    }
});
    println!("{}", nested);
    let mut i: i32 = 0;
    '__zr_blk_11: while i < 3 {
        i += 1;
        let x: i32 = ('__zr_blk_12: {
    match true {
        true => {
            if i == 1 {
                continue '__zr_blk_11;
            }
            break '__zr_blk_12 i;
        },
        false => {
            break '__zr_blk_12 0;
        },
    }
});
        println!("{}", x);
    }
}
