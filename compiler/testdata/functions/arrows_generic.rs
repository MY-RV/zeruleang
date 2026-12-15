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
    f: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb T) -> ::std::result::Result<&'zr_cb T, T>>,
}

fn apply<'zr, T: ::std::clone::Clone + 'static>(x: &'zr T, f: &impl for<'zr_cb> Fn(&'zr_cb T) -> ::std::result::Result<&'zr_cb T, T>) -> ::std::result::Result<&'zr T, T> {
    return (f)(x);
}

fn identity<'zr, T: ::std::clone::Clone + 'static>(x: &'zr T) -> &'zr T {
    return x;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{}", (match &(__zr_concrete_4("hello", &({ let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb str) -> ::std::result::Result<&'zr_cb str, String> + '_> = ::std::boxed::Box::new(|x: &str| ::std::result::Result::Ok(x)); __zr_callback }))) { Ok(__zr_view_0) => *__zr_view_0, Err(__zr_owned_1) => &**__zr_owned_1 }));
    println!("{}", __zr_concrete_5(5, &(::std::boxed::Box::new(__zr_concrete_6))));
    println!("{}", ((match &(__zr_concrete_7(&(vec![1, 2]), &({ let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb [i32]) -> ::std::result::Result<&'zr_cb [i32], Vec<i32>> + '_> = ::std::boxed::Box::new(|xs: &[i32]| ::std::result::Result::Err((xs).to_vec())); __zr_callback }))) { Ok(__zr_view_2) => *__zr_view_2, Err(__zr_owned_3) => &**__zr_owned_3 }))[(1) as usize]);
    let m: Mapper<i32> = Mapper::<i32> { f: { let __zr_callback_4 = ::std::boxed::Box::new(move |x: i32| x); { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb i32) -> ::std::result::Result<&'zr_cb i32, i32> + '_> = ::std::boxed::Box::new(move |__zr_arg_5: &i32| ::std::result::Result::Err((__zr_callback_4)((*__zr_arg_5)))); __zr_callback } } };
    println!("{}", (match (m.f)(&(3)) { Ok(__zr_view_6) => (__zr_view_6).to_owned(), Err(__zr_owned_7) => __zr_owned_7 }));
    let words: Mapper<String> = Mapper::<String> { f: { let __zr_callback_8 = { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb str) -> ::std::result::Result<&'zr_cb str, String> + '_> = ::std::boxed::Box::new(move |x: &str| ::std::result::Result::Ok(x)); __zr_callback }; { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb String) -> ::std::result::Result<&'zr_cb String, String> + '_> = ::std::boxed::Box::new(move |__zr_arg_9: &String| { match (__zr_callback_8)(__zr_arg_9.as_str()) { Ok(_) => Ok(__zr_arg_9), Err(__zr_owned_11) => Err(__zr_owned_11) } }); __zr_callback } } };
    println!("{}", (match &(((words.f)(&(("mapped").to_string()))).map(|__zr_view_12| __zr_view_12.as_str())) { Ok(__zr_view_13) => *__zr_view_13, Err(__zr_owned_14) => &**__zr_owned_14 }));
    let f: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb str) -> ::std::result::Result<&'zr_cb str, String> + '_> = { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb str) -> ::std::result::Result<&'zr_cb str, String>> = ::std::boxed::Box::new(|__zr_arg_15: &str| ::std::result::Result::Ok((__zr_concrete_8)(__zr_arg_15))); __zr_callback };
    println!("{}", (match &((f)("generic")) { Ok(__zr_view_16) => *__zr_view_16, Err(__zr_owned_17) => &**__zr_owned_17 }));
}

pub(crate) fn __zr_concrete_4<'zr>(x: &'zr str, f: &impl for<'zr_cb> Fn(&'zr_cb str) -> ::std::result::Result<&'zr_cb str, String>) -> ::std::result::Result<&'zr str, String> {
    return (f)(x);
}

pub(crate) fn __zr_concrete_5(x: i32, f: &impl Fn(i32) -> i32) -> i32 {
    return (f)(x);
}

pub(crate) fn __zr_concrete_6(x: i32) -> i32 {
    return x;
}

pub(crate) fn __zr_concrete_7<'zr>(x: &'zr [i32], f: &impl for<'zr_cb> Fn(&'zr_cb [i32]) -> ::std::result::Result<&'zr_cb [i32], Vec<i32>>) -> ::std::result::Result<&'zr [i32], Vec<i32>> {
    return (f)(x);
}

pub(crate) fn __zr_concrete_8<'zr>(x: &'zr str) -> &'zr str {
    return x;
}
