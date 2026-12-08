// Generado por zer desde groups_switch.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    First,
    Second,
}
impl Mode {
    fn __zr_tuple_1() -> &'static [Self; 2] {
        &[Self::First, Self::Second]
    }
    fn __zr_tuple_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "First" => (Some(Self::First), None),
            "Second" => (Some(Self::Second), None),
            _ => (None, Some(ZrError { msg: String::from("key inválida para Mode") })),
        }
    }
}
impl ::std::fmt::Display for Mode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::First => "First",
            Self::Second => "Second",
        })
    }
}

fn grouped(n: i32) -> (i32, i32) {
    return (n, n + 1);
}

fn choose(mode: Mode) -> i32 {
    let choice: i32 = ('__zr_switch_1: {
    match mode {
        Mode::First => {
            let inner: i32 = '__zr_block_2: {
                break '__zr_block_2 4;
            };
            break '__zr_switch_1 inner + 1;
        },
        Mode::Second => {
            break '__zr_switch_1 9;
        },
    }
});
    return choice * 2;
}

fn effectReturn(flag: bool) -> i32 {
    return '__zr_block_3: {
        match flag {
            true => {
                break '__zr_block_3 6;
            },
            false => {
                break '__zr_block_3 7;
            },
        }
    };
}

fn main() {
    let value: i32 = '__zr_block_5: {
        let selected: i32 = ('__zr_switch_6: {
    match Mode::First {
        Mode::First => {
            break '__zr_switch_6 '__zr_block_7: {
                let base: i32 = 4;
                break '__zr_block_7 base + 1;
            };
        },
        Mode::Second => {
            break '__zr_switch_6 7;
        },
    }
});
        break '__zr_block_5 selected * 2;
    };
    println!("{}", value);
    println!("{} {}", choose(Mode::First), choose(Mode::Second));
    let nested: i32 = ('__zr_switch_8: {
    match true {
        true => {
            let first: i32 = '__zr_block_9: {
                break '__zr_block_9 ('__zr_switch_10: {
    match false {
        true => {
            break '__zr_switch_10 0;
        },
        false => {
            break '__zr_switch_10 3;
        },
    }
});
            };
            break '__zr_switch_8 first + 1;
        },
        false => {
            break '__zr_switch_8 0;
        },
    }
});
    println!("{}", nested);
    let (a, b) = grouped(2);
    println!("{} {}", a, b);
    let optional: Option<i32> = '__zr_block_11: {
        break '__zr_block_11 ('__zr_switch_12: {
    match false {
        true => {
            break '__zr_switch_12 Some(1);
        },
        false => {
            break '__zr_switch_12 None;
        },
    }
});
    };
    println!("{}", (optional).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{} {}", effectReturn(true), effectReturn(false));
}
