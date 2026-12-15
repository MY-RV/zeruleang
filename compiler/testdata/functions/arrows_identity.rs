#![forbid(unsafe_code)]
// Generado por zer desde arrows_identity.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn identity<T: ::std::clone::Clone + 'static>(x: T) -> T {
    return x;
}

fn r#use(f: &impl Fn(i32) -> i32) -> i32 {
    return (f)(4);
}

fn forward(f: &impl Fn(i32) -> i32) -> i32 {
    return r#use(f);
}

fn main() {
    let same: ::std::boxed::Box<dyn Fn(i32) -> i32 + '_> = ::std::boxed::Box::new(|x: i32| x);
    println!("{}", (same)(3));
    let n: i32 = 8;
    println!("{}", if true { n } else { 2 });
    println!("{}", forward(&(::std::boxed::Box::new(identity::<i32>))));
    println!("{}", (::std::boxed::Box::new(|x: i32| x))(9));
    let mut content: String = String::from("live");
    {
        '__zr_blk_0: {
            let f: ::std::boxed::Box<dyn Fn() -> String + '_> = ::std::boxed::Box::new(|| format!("{}", content));
            println!("{}", (f)());
        }
    };
    content = String::from("released");
    println!("{}", content);
}
