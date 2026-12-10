#![forbid(unsafe_code)]
// Generado por zer desde switch_bare.zr. No editar.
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
enum Priority {
    Low,
    Normal,
    High,
}
impl Priority {
    fn __zr_values_1() -> &'static [Self; 3] {
        &[Self::Low, Self::Normal, Self::High]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Low" => (Some(Self::Low), None),
            "Normal" => (Some(Self::Normal), None),
            "High" => (Some(Self::High), None),
            _ => (None, Some(ZrError { msg: String::from("key inválida para Priority") })),
        }
    }
}
impl ::std::fmt::Display for Priority {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::Low => "Low",
            Self::Normal => "Normal",
            Self::High => "High",
        })
    }
}

fn label(p: Priority) -> String {
    return ('__zr_blk_4: {
    match p {
        Priority::High => {
            break '__zr_blk_4 String::from("urgente");
        },
        Priority::Low | Priority::Normal => {
            break '__zr_blk_4 String::from("normal");
        },
    }
});
}

fn main() {
    '__zr_blk_5: for p in (Priority::__zr_values_1()).iter() {
        println!("{}: {}", (*p), label((*p)));
    }
    match Priority::Low {
        Priority::Low => {
            println!("calificado también vale");
        },
        _ => {
            println!("otro");
        },
    }
}
