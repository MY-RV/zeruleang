#![forbid(unsafe_code)]
// Generado por zer desde match.zr. No editar.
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
#[repr(u8)]
enum Mode {
    On,
    Off,
}
impl Mode {
    fn __zr_values_1() -> &'static [Self; 2] {
        &[Self::On, Self::Off]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "On" => (Some(Self::On), None),
            "Off" => (Some(Self::Off), None),
            _ => (None, Some(ZrError { msg: String::from("key inválida para Mode") })),
        }
    }
}
impl ::std::fmt::Display for Mode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::On => "On",
            Self::Off => "Off",
        })
    }
}

fn label(m: Mode) -> String {
    return ('__zr_blk_4: {
    match m {
        Mode::On => {
            break '__zr_blk_4 String::from("on");
        },
        Mode::Off => {
            break '__zr_blk_4 String::from("off");
        },
    }
});
}

fn main() {
    println!("{}", label(Mode::On));
    let n: i32 = 2;
    println!("{}", ('__zr_blk_5: {
    match n {
        1 => {
            break '__zr_blk_5 String::from("one");
        },
        _ => {
            break '__zr_blk_5 String::from("other");
        },
    }
}));
}
