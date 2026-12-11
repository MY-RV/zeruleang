#![forbid(unsafe_code)]
// Generado por zer desde v0_t6_interface_receivers.zr. No editar.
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

pub(crate) trait Counter: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Counter>;
    fn __zr_tmp_1(&self) -> Self where Self: Sized;
    fn __zr_tmp_2(&self) -> &dyn Counter;
    fn __zr_tmp_3(&mut self) -> &mut dyn Counter;
    fn increment(&mut self);
    fn finish(self: ::std::boxed::Box<Self>) -> i32;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Counter> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Counter for ::std::boxed::Box<dyn Counter> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Counter> { Counter::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Counter { &**self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Counter { &mut **self }
    fn increment(&mut self) { Counter::increment(&mut **self) }
    fn finish(self: ::std::boxed::Box<Self>) -> i32 { Counter::finish(*self) }
}

#[derive(Clone, Copy)]
struct Total {
    n: i32,
}

impl Total {
    fn increment(&mut self) {
        self.n += 1;
    }

    fn finish(self) -> i32 {
        return self.n;
    }
}

impl Counter for Total {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Counter> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Counter { self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Counter { self }
    fn increment(&mut self) { Total::increment(self) }
    fn finish(self: ::std::boxed::Box<Self>) -> i32 { Total::finish(*self) }
}

fn advance<__zr_tmp_4: Counter + ?Sized>(x: &mut __zr_tmp_4) {
    Counter::increment(&mut *x);
}

fn finish(x: ::std::boxed::Box<dyn Counter>) -> i32 {
    return Counter::finish(x);
}

fn advanceConcrete<T: ::std::clone::Clone + 'static + Counter>(x: &mut T) {
    Counter::increment(x);
}

fn finishConcrete<T: ::std::clone::Clone + 'static + Counter>(x: T) -> i32 {
    return Counter::finish(::std::boxed::Box::new(x));
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut x: ::std::boxed::Box<dyn Counter> = ::std::boxed::Box::new(Total { n: 1 });
    advance(::std::convert::AsMut::<dyn Counter>::as_mut(&mut (x)));
    Counter::increment(::std::convert::AsMut::<dyn Counter>::as_mut(&mut (x)));
    println!("{}", finish(x));
    let mut y: Total = Total { n: 10 };
    advanceConcrete::<Total>(&mut (y));
    println!("{}", finishConcrete::<Total>(y));
    let mut z: ::std::boxed::Box<dyn Counter> = ::std::boxed::Box::new(Total { n: 20 });
    println!("{}", Counter::finish((*(&z)).clone()));
    Counter::increment(::std::convert::AsMut::<dyn Counter>::as_mut(&mut (z)));
    println!("{}", Counter::finish(z));
    let mut optional: Option<::std::boxed::Box<dyn Counter>> = Some(::std::boxed::Box::new(Total { n: 30 }));
    match (optional).as_mut() { Some(__zr_optional_6) => Counter::increment(::std::convert::AsMut::<dyn Counter>::as_mut(&mut (*__zr_optional_6))), None => () };
    let last: Option<i32> = match optional { Some(__zr_optional_7) => Some(Counter::finish(__zr_optional_7)), None => None };
    if (last).is_some() {
        println!("{}", (last).unwrap());
    }
}
