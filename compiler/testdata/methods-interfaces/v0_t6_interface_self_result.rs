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
    fn __zr_tmp_1(&self) -> &dyn Rebuild;
    fn __zr_tmp_2(&mut self) -> &mut dyn Rebuild;
    fn next<'zr>(&'zr self) -> ::std::result::Result<&'zr dyn Rebuild, ::std::boxed::Box<dyn Rebuild>>;
    fn copies<'zr>(&'zr self) -> ::std::result::Result<&'zr [Counter], Vec<Counter>>;
    fn restart(self: ::std::boxed::Box<Self>) -> ::std::boxed::Box<dyn Rebuild>;
    fn combine<'zr>(self: ::std::boxed::Box<Self>, other: &'zr Counter) -> ::std::result::Result<&'zr dyn Rebuild, ::std::boxed::Box<dyn Rebuild>>;
    fn value(&self) -> i32;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Rebuild> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Rebuild for ::std::boxed::Box<dyn Rebuild> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Rebuild> { Rebuild::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> &dyn Rebuild { &**self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Rebuild { &mut **self }
    fn next<'zr>(&'zr self) -> ::std::result::Result<&'zr dyn Rebuild, ::std::boxed::Box<dyn Rebuild>> { Rebuild::next(&**self) }
    fn copies<'zr>(&'zr self) -> ::std::result::Result<&'zr [Counter], Vec<Counter>> { Rebuild::copies(&**self) }
    fn restart(self: ::std::boxed::Box<Self>) -> ::std::boxed::Box<dyn Rebuild> { Rebuild::restart(*self) }
    fn combine<'zr>(self: ::std::boxed::Box<Self>, other: &'zr Counter) -> ::std::result::Result<&'zr dyn Rebuild, ::std::boxed::Box<dyn Rebuild>> { Rebuild::combine(*self, other) }
    fn value(&self) -> i32 { Rebuild::value(&**self) }
}

#[derive(Clone, Copy)]
struct Counter {
    n: i32,
}

impl Counter {
    fn next(&self) -> ::std::boxed::Box<dyn Rebuild> {
        return ::std::boxed::Box::new(Counter { n: self.n + 1 });
    }

    fn copies(&self) -> Vec<Counter> {
        return vec![(*self).clone()];
    }

    fn restart(self) -> ::std::boxed::Box<dyn Rebuild> {
        return ::std::boxed::Box::new(Counter { n: 0 });
    }

    fn combine(self, other: &Counter) -> ::std::boxed::Box<dyn Rebuild> {
        return ::std::boxed::Box::new(Counter { n: self.n + other.n });
    }

    fn value(&self) -> i32 {
        return self.n;
    }
}

impl Rebuild for Counter {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Rebuild> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Rebuild { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Rebuild { self }
    fn next<'zr>(&'zr self) -> ::std::result::Result<&'zr dyn Rebuild, ::std::boxed::Box<dyn Rebuild>> { ::std::result::Result::Err(Counter::next(self)) }
    fn copies<'zr>(&'zr self) -> ::std::result::Result<&'zr [Counter], Vec<Counter>> { ::std::result::Result::Err(Counter::copies(self)) }
    fn restart(self: ::std::boxed::Box<Self>) -> ::std::boxed::Box<dyn Rebuild> { Counter::restart(*self) }
    fn combine<'zr>(self: ::std::boxed::Box<Self>, other: &'zr Counter) -> ::std::result::Result<&'zr dyn Rebuild, ::std::boxed::Box<dyn Rebuild>> { ::std::result::Result::Err(Counter::combine(*self, other)) }
    fn value(&self) -> i32 { Counter::value(self) }
}

fn next<'zr, __zr_tmp_3: Rebuild + ?Sized>(x: &'zr __zr_tmp_3) -> ::std::result::Result<&'zr dyn Rebuild, ::std::boxed::Box<dyn Rebuild>> {
    return Rebuild::next(x);
}

fn nextConcrete<'zr, T: ::std::clone::Clone + 'static + Rebuild>(x: &'zr T) -> ::std::result::Result<&'zr dyn Rebuild, ::std::boxed::Box<dyn Rebuild>> {
    return Rebuild::next(x);
}

fn double(x: Counter) -> ::std::boxed::Box<dyn Rebuild> {
    let other: Counter = x.clone();
    return (x).combine(&other);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let x: ::std::boxed::Box<dyn Rebuild> = ::std::boxed::Box::new(Counter { n: 1 });
    println!("{}", Rebuild::value((match &(Rebuild::next(::std::convert::AsRef::<dyn Rebuild>::as_ref(&x))) { Ok(__zr_view_4) => *__zr_view_4, Err(__zr_owned_5) => __zr_owned_5.as_ref() })));
    println!("{}", Rebuild::value((match &(next(::std::convert::AsRef::<dyn Rebuild>::as_ref(&x))) { Ok(__zr_view_6) => *__zr_view_6, Err(__zr_owned_7) => __zr_owned_7.as_ref() })));
    println!("{}", ((match &(Rebuild::copies(::std::convert::AsRef::<dyn Rebuild>::as_ref(&x))) { Ok(__zr_view_8) => *__zr_view_8, Err(__zr_owned_9) => &**__zr_owned_9 }))[(0) as usize].value());
    println!("{}", Rebuild::value((match &(nextConcrete::<Counter>(&(Counter { n: 9 }))) { Ok(__zr_view_10) => *__zr_view_10, Err(__zr_owned_11) => __zr_owned_11.as_ref() })));
    println!("{}", Rebuild::value(::std::convert::AsRef::<dyn Rebuild>::as_ref(&Rebuild::restart(x))));
    println!("{}", Rebuild::value(::std::convert::AsRef::<dyn Rebuild>::as_ref(&double(Counter { n: 14 }))));
}
