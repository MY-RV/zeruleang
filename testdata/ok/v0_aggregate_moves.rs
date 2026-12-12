#![forbid(unsafe_code)]
// Generado por zer desde v0_aggregate_moves.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Flag {
    On,
    Off,
}
impl Flag {
    fn __zr_values_1() -> &'static [Self; 2] {
        static VALUES: [Flag; 2] = [Flag::On, Flag::Off];
        &VALUES
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "On" => (Some(Self::On), None),
            "Off" => (Some(Self::Off), None),
            _ => (None, Some(ZrError { msg: String::from("key inválida para Flag") })),
        }
    }

    fn __zr_dispose(&self) {
        println!("close {}", self);
    }
}
impl ::std::fmt::Display for Flag {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::On => "On",
            Self::Off => "Off",
        })
    }
}

impl ::std::ops::Drop for Flag {
    fn drop(&mut self) { self.__zr_dispose(); }
}

fn main() {
    let p: (i32, i32) = (4, 5);
    let q: (i32, i32) = p;
    let n: Option<i32> = Some(7);
    let m: Option<i32> = n;
    let a: Flag = Flag::On;
    let b: Flag = (*(&a)).clone();
    println!("{} {} {} {}", q.1, (m).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), a, b);
    ::std::mem::drop(b);
    println!("{}", a);
}
