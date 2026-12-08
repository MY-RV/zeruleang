// Generado por zer desde switch.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

#[derive(Clone, Copy)]
struct __zr_Grade_data {
    points: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Grade {
    A,
    F,
}
impl Grade {
    fn __zr_tuple_0(self) -> __zr_Grade_data {
        match self {
            Self::A => __zr_Grade_data { points: 4 },
            Self::F => __zr_Grade_data { points: 0 },
        }
    }
    fn __zr_tuple_1() -> &'static [Self; 2] {
        &[Self::A, Self::F]
    }
    fn __zr_tuple_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            "F" => (Some(Self::F), None),
            _ => (None, Some(ZrError { msg: String::from("key inválida para Grade") })),
        }
    }
    fn __zr_tuple_3(value: &__zr_Grade_data) -> (Option<Self>, Option<ZrError>) {
        if value.points == 4 { return (Some(Self::A), None); }
        if value.points == 0 { return (Some(Self::F), None); }
        (None, Some(ZrError { msg: String::from("valor inválido para Grade") }))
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
    return ('__zr_switch_1: {
    match g {
        Grade::A => {
            break '__zr_switch_1 String::from("top");
        },
        Grade::F => {
            let t: String = String::from("low");
            break '__zr_switch_1 t;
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
    return ('__zr_switch_3: {
    match b {
        true => {
            '__zr_tuple_4: loop {
                if b {
                    break '__zr_switch_3 3;
                }
                break '__zr_tuple_4;
            }
            break '__zr_switch_3 4;
        },
        false => {
            break '__zr_switch_3 5;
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

fn main() {
    voidSwitch();
    println!("{} {}", label(Grade::A), label(Grade::F));
    let n: i32 = ((Grade::__zr_tuple_1()).len() as i32);
    match n {
        1 | 2 => {
            println!("pocos");
        },
        _ => {
            println!("varios");
        },
    }
    match n {
        1 => {
            println!("no");
        },
        _ => {},
    }
    let mut s: String = String::from("hola");
    println!("{}", ('__zr_switch_7: {
    match s.as_str() {
        "hola" | "hi" => {
            break '__zr_switch_7 String::from("saludo");
        },
        _ => {
            break '__zr_switch_7 String::from("otro");
        },
    }
}));
    match "bye" {
        "bye" => {
            println!("despedida");
        },
        _ => {},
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
    let optional: Option<i32> = ('__zr_switch_10: {
    match false {
        true => {
            break '__zr_switch_10 Some(1);
        },
        false => {
            break '__zr_switch_10 None;
        },
    }
});
    println!("{}", (optional).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let count: i32 = ((('__zr_switch_11: {
    match true {
        true => {
            break '__zr_switch_11 vec![Grade::A];
        },
        false => {
            break '__zr_switch_11 vec![Grade::F];
        },
    }
})).len() as i32);
    println!("{}", count);
    match s.as_str() {
        "hola" => {
            s = String::from("cambio");
        },
        _ => {
        },
    }
    println!("{}", s);
    let nested: i32 = ('__zr_switch_13: {
    match 0 {
        _ => {
            match true {
                true => {
                    break '__zr_switch_13 8;
                },
                false => {
                    break '__zr_switch_13 9;
                },
            }
        },
    }
});
    println!("{}", nested);
    let mut i: i32 = 0;
    '__zr_loop_16: while i < 3 {
        i += 1;
        let x: i32 = ('__zr_switch_15: {
    match true {
        true => {
            if i == 1 {
                continue '__zr_loop_16;
            }
            break '__zr_switch_15 i;
        },
        false => {
            break '__zr_switch_15 0;
        },
    }
});
        println!("{}", x);
    }
}
