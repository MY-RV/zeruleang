#![forbid(unsafe_code)]
// Generado por zer desde arrows_generic.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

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

struct Mapper<T: ::std::clone::Clone + 'static> {
    f: ::std::boxed::Box<dyn Fn(&T) -> T>,
}

fn apply<T: ::std::clone::Clone + 'static>(x: &T, f: &impl Fn(&T) -> T) -> T {
    return (f)(x);
}

fn identity<T: ::std::clone::Clone + 'static>(x: &T) -> T {
    return (*x).clone();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{}", apply::<String>(&(("hello").to_string()), &({ let __zr_callback_0 = ::std::boxed::Box::new(|x: &str| x.to_string()); move |__zr_arg_1: &String| (__zr_callback_0)(__zr_arg_1.as_str()) })));
    println!("{}", apply::<i32>(&(5), &({ let __zr_callback_2 = ::std::boxed::Box::new(|__zr_arg_4: i32| identity::<i32>(&(__zr_arg_4))); move |__zr_arg_3: &i32| (__zr_callback_2)((*__zr_arg_3)) })));
    println!("{}", (apply::<Vec<i32>>(&((&(vec![1, 2])).to_vec()), &({ let __zr_callback_5 = ::std::boxed::Box::new(|xs: &[i32]| (xs).to_vec()); move |__zr_arg_6: &Vec<i32>| (__zr_callback_5)(__zr_arg_6) })))[(1) as usize]);
    let m: Mapper<i32> = Mapper::<i32> { f: ::std::boxed::Box::new(({ let __zr_callback_7 = ::std::boxed::Box::new(move |x: i32| x); move |__zr_arg_8: &i32| (__zr_callback_7)((*__zr_arg_8)) })) };
    println!("{}", (m.f)(&(3)));
    let words: Mapper<String> = Mapper::<String> { f: ::std::boxed::Box::new(({ let __zr_callback_9 = ::std::boxed::Box::new(move |x: &str| x.to_string()); move |__zr_arg_10: &String| (__zr_callback_9)(__zr_arg_10.as_str()) })) };
    println!("{}", (words.f)(&(("mapped").to_string())));
    let f: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb str) -> ::std::result::Result<&'zr_cb str, String> + '_> = { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb str) -> ::std::result::Result<&'zr_cb str, String>> = ::std::boxed::Box::new(|__zr_arg_12: &str| ::std::result::Result::Err((|__zr_arg_11: &str| identity::<String>(&((__zr_arg_11).to_string())))(__zr_arg_12))); __zr_callback };
    println!("{}", (match &((f)("generic")) { Ok(__zr_view_13) => *__zr_view_13, Err(__zr_owned_14) => &**__zr_owned_14 }));
}
