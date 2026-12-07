// Generado por zer desde optional_names.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Debug)]
struct _ZrError { msg: ::std::string::String }
impl std::fmt::Display for _ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

#[derive(Clone)]
struct String {
    value: ::std::string::String,
}

#[derive(Clone, Copy)]
struct Option {
    value: i32,
}

#[derive(Clone, Copy)]
struct ZrError {
    value: i32,
}

#[derive(Clone, Copy)]
struct Point {
    x: i32,
}

impl Point {
    fn edit(&mut self) {
        self.x += 1;
    }
}

fn main() {
    let e: ::std::option::Option<_ZrError> = ::std::option::Option::Some(_ZrError { msg: ("ok").to_string() });
    println!("{}", (e).as_ref().map(|v| v.to_string()).unwrap_or_else(|| ::std::string::String::from("nil")));
    let mut p: ::std::option::Option<Point> = ::std::option::Option::Some(Point { x: 1 });
    if (p).is_some() {
        (p).as_mut().unwrap().x = 2;
        (p).as_mut().unwrap().edit();
        println!("{}", (p).unwrap().x);
    }
    let mut numbers: ::std::option::Option<Vec<i32>> = ::std::option::Option::Some(vec![1]);
    if (numbers).is_some() {
        {
            let __zr_array_1 = 3;
            let __zr_array_2 = (0) as usize;
            let _ = &(((numbers).as_mut().unwrap())[__zr_array_2]);
            ((numbers).as_mut().unwrap())[__zr_array_2] = __zr_array_1;
        }
        println!("{}", ((numbers).as_ref().unwrap())[ (0) as usize]);
    }
}
