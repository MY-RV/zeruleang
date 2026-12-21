#![forbid(unsafe_code)]
// Generado por zer desde blocks_switches.zr. No editar.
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum K {
    A,
    B,
}
impl K {
    fn __zr_values_1() -> &'static [Self; 2] {
        &[Self::A, Self::B]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            "B" => (Some(Self::B), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para K")))),
        }
    }
}
impl ::std::fmt::Display for K {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::A => "A",
            Self::B => "B",
        })
    }
}

fn id<'zr, T: ::std::clone::Clone + 'static>(x: &'zr T) -> &'zr T {
    return x;
}

fn main() {
    println!("{}", (id::<Option<i32>>(&(('__zr_blk_4: {
    match 2 {
        1 => {
            break '__zr_blk_4 Some(4);
        },
        _ => {
            break '__zr_blk_4 None;
        },
    }
})))).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let typed: Option<i64> = {
        '__zr_blk_5: {
            '__zr_blk_6: for n in (&(vec![1])).iter() {
                match (*n) {
                    1 => {
                        break '__zr_blk_5 Some(7i64);
                    },
                    _ => {
                        break '__zr_blk_5 Some(8i64);
                    },
                }
            }
            break '__zr_blk_5 None;
        }
    };
    println!("{}", (typed).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let a: Option<i32> = ('__zr_blk_7: {
    match K::A {
        K::A => {
            break '__zr_blk_7 Some(1);
        },
        K::B => {
            break '__zr_blk_7 None;
        },
    }
});
    println!("{}", (a).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let b: Option<i32> = ('__zr_blk_8: {
    match false {
        true => {
            break '__zr_blk_8 Some(2);
        },
        false => {
            break '__zr_blk_8 None;
        },
    }
});
    println!("{}", (b).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let c: Option<i32> = ('__zr_blk_9: {
    match 1 {
        1 => {
            break '__zr_blk_9 None;
        },
        _ => {
            break '__zr_blk_9 Some(3);
        },
    }
});
    println!("{}", (c).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let d: Option<i64> = ('__zr_blk_10: {
    match 1 {
        1 => {
            break '__zr_blk_10 Some(4i64);
        },
        _ => {
            break '__zr_blk_10 None;
        },
    }
});
    println!("{}", (d).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let e: Option<i32> = {
        '__zr_blk_11: {
            '__zr_blk_12: for n in (&(vec![1])).iter() {
                match (*n) {
                    1 => {
                        break '__zr_blk_11 Some(5);
                    },
                    _ => {
                    },
                }
            }
            break '__zr_blk_11 None;
        }
    };
    println!("{}", (e).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
