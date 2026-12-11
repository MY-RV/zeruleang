#![forbid(unsafe_code)]
// Generado por zer desde v0_t6_interface_self_result.zr. No editar.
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

pub(crate) trait Rebuild: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Rebuild>;
    fn __zr_tmp_1(&self) -> Self where Self: Sized;
    fn __zr_tmp_2(&self) -> &dyn Rebuild;
    fn __zr_tmp_3(&mut self) -> &mut dyn Rebuild;
    fn next(&self) -> Self where Self: Sized;
    fn __zr_self_result(&self) -> ::std::boxed::Box<dyn Rebuild>;
    fn copies(&self) -> Vec<Self> where Self: Sized;
    fn __zr_self_result2(&self) -> Vec<::std::boxed::Box<dyn Rebuild>>;
    fn restart(self: ::std::boxed::Box<Self>) -> Self where Self: Sized;
    fn __zr_self_result3(self: ::std::boxed::Box<Self>) -> ::std::boxed::Box<dyn Rebuild>;
    fn combine(self: ::std::boxed::Box<Self>, other: &Self) -> Self where Self: Sized;
    fn value(&self) -> i32;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Rebuild> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}

#[derive(Clone, Copy)]
struct Counter {
    n: i32,
}

impl Counter {
    fn next(&self) -> Counter {
        return Counter { n: self.n + 1 };
    }

    fn copies(&self) -> Vec<Counter> {
        return vec![(*self).clone()];
    }

    fn restart(self) -> Counter {
        return Counter { n: 0 };
    }

    fn combine(self, other: &Counter) -> Counter {
        return Counter { n: self.n + other.n };
    }

    fn value(&self) -> i32 {
        return self.n;
    }
}

impl Rebuild for Counter {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Rebuild> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Rebuild { self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Rebuild { self }
    fn next(&self) -> Counter { Counter::next(self) }
    fn __zr_self_result(&self) -> ::std::boxed::Box<dyn Rebuild> { (::std::boxed::Box::new(Counter::next(self)) as ::std::boxed::Box<dyn Rebuild>) }
    fn copies(&self) -> Vec<Counter> { Counter::copies(self) }
    fn __zr_self_result2(&self) -> Vec<::std::boxed::Box<dyn Rebuild>> { (Counter::copies(self)).into_iter().map(|__zr_tmp_4| (::std::boxed::Box::new(__zr_tmp_4) as ::std::boxed::Box<dyn Rebuild>)).collect::<Vec<_>>() }
    fn restart(self: ::std::boxed::Box<Self>) -> Counter { Counter::restart(*self) }
    fn __zr_self_result3(self: ::std::boxed::Box<Self>) -> ::std::boxed::Box<dyn Rebuild> { (::std::boxed::Box::new(Counter::restart(*self)) as ::std::boxed::Box<dyn Rebuild>) }
    fn combine(self: ::std::boxed::Box<Self>, other: &Self) -> Counter { Counter::combine(*self, other) }
    fn value(&self) -> i32 { Counter::value(self) }
}

fn next<__zr_tmp_5: Rebuild + ?Sized>(x: &__zr_tmp_5) -> ::std::boxed::Box<dyn Rebuild> {
    return Rebuild::__zr_self_result(x);
}

fn nextConcrete<T: ::std::clone::Clone + 'static + Rebuild>(x: &T) -> T {
    return Rebuild::next(x);
}

fn double<__zr_tmp_6: Rebuild>(x: &__zr_tmp_6) -> ::std::boxed::Box<dyn Rebuild> {
    return (::std::boxed::Box::new(Rebuild::combine(::std::boxed::Box::new(Rebuild::__zr_tmp_1(x)), x)) as ::std::boxed::Box<dyn Rebuild>);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let x: ::std::boxed::Box<dyn Rebuild> = ::std::boxed::Box::new(Counter { n: 1 });
    println!("{}", Rebuild::value(::std::convert::AsRef::<dyn Rebuild>::as_ref(&Rebuild::__zr_self_result(::std::convert::AsRef::<dyn Rebuild>::as_ref(&x)))));
    println!("{}", Rebuild::value(::std::convert::AsRef::<dyn Rebuild>::as_ref(&next(::std::convert::AsRef::<dyn Rebuild>::as_ref(&x)))));
    println!("{}", Rebuild::value(::std::convert::AsRef::<dyn Rebuild>::as_ref(&((Rebuild::__zr_self_result2(::std::convert::AsRef::<dyn Rebuild>::as_ref(&x)))[(0) as usize]))));
    println!("{}", nextConcrete::<Counter>(&(Counter { n: 9 })).value());
    println!("{}", Rebuild::value(::std::convert::AsRef::<dyn Rebuild>::as_ref(&Rebuild::__zr_self_result3(x))));
    println!("{}", Rebuild::value(::std::convert::AsRef::<dyn Rebuild>::as_ref(&double(&(Counter { n: 14 })))));
}
