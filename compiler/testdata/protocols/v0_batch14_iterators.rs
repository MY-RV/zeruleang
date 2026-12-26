#![forbid(unsafe_code)]
// Generado por zer desde v0_batch14_iterators.zr. No editar.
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

pub(crate) trait __ZrNext: ::std::iter::Iterator {
    fn zr_step(&mut self) -> (Self::Item, bool);
}
trait __ZrCursor<T>: 'static {
    fn step_cursor(&mut self) -> (T, bool);
    fn copy_cursor(&self) -> ::std::boxed::Box<dyn __ZrCursor<T>>;
}
impl<T: 'static, I: __ZrNext<Item = T> + ::std::clone::Clone + 'static> __ZrCursor<T> for I {
    fn step_cursor(&mut self) -> (T, bool) { self.zr_step() }
    fn copy_cursor(&self) -> ::std::boxed::Box<dyn __ZrCursor<T>> { ::std::boxed::Box::new(self.clone()) }
}
pub(crate) struct __ZrIterator<T: 'static>(::std::boxed::Box<dyn __ZrCursor<T>>);
impl<T: 'static> ::std::clone::Clone for __ZrIterator<T> { fn clone(&self) -> Self { Self(self.0.copy_cursor()) } }
impl<T: 'static> ::std::iter::Iterator for __ZrIterator<T> {
    type Item = T;
    fn next(&mut self) -> ::std::option::Option<T> {
        let (value, done) = self.zr_step();
        if done { ::std::option::Option::None } else { ::std::option::Option::Some(value) }
    }
}
impl<T: 'static> __ZrNext for __ZrIterator<T> {
    fn zr_step(&mut self) -> (T, bool) { self.0.step_cursor() }
}
trait __ZrNativeCursor<T>: 'static {
    fn step_native(&mut self) -> ::std::option::Option<T>;
    fn copy_native(&self) -> ::std::boxed::Box<dyn __ZrNativeCursor<T>>;
}
impl<T: 'static, I: ::std::iter::Iterator<Item = T> + ::std::clone::Clone + 'static> __ZrNativeCursor<T> for I {
    fn step_native(&mut self) -> ::std::option::Option<T> { ::std::iter::Iterator::next(self) }
    fn copy_native(&self) -> ::std::boxed::Box<dyn __ZrNativeCursor<T>> { ::std::boxed::Box::new(self.clone()) }
}
pub(crate) struct __ZrTraversal<T: 'static>(::std::boxed::Box<dyn __ZrNativeCursor<T>>);
impl<T: 'static> ::std::clone::Clone for __ZrTraversal<T> { fn clone(&self) -> Self { Self(self.0.copy_native()) } }
impl<T: 'static> ::std::iter::Iterator for __ZrTraversal<T> {
    type Item = T;
    fn next(&mut self) -> ::std::option::Option<T> { self.0.step_native() }
}
pub(crate) trait __ZrIterableTrait<T: 'static> { fn zr_iterator(&self) -> __ZrTraversal<T>; }
pub(crate) struct __ZrIterable<T: 'static>(::std::rc::Rc<dyn ::std::ops::Fn() -> __ZrTraversal<T>>);
impl<T: 'static> ::std::clone::Clone for __ZrIterable<T> { fn clone(&self) -> Self { Self(self.0.clone()) } }
impl<T: 'static> __ZrIterableTrait<T> for __ZrIterable<T> { fn zr_iterator(&self) -> __ZrTraversal<T> { (self.0)() } }
impl<T: ::std::marker::Copy + 'static> __ZrIterableTrait<T> for ::std::vec::Vec<T> { fn zr_iterator(&self) -> __ZrTraversal<T> { __ZrTraversal(::std::boxed::Box::new(self.iter().copied().collect::<::std::vec::Vec<_>>().into_iter())) } }

#[derive(Clone, Copy)]
struct Cursor {
    n: i32,
}

impl Cursor {
    fn next(&mut self) -> (i32, bool) {
        if self.n == 0 {
            return (0, true);
        }
        self.n -= 1;
        return (self.n + 1, false);
    }
}

impl ::std::iter::Iterator for Cursor {
    type Item = i32;
    fn next(&mut self) -> ::std::option::Option<Self::Item> {
        let (value, done) = crate::__ZrNext::zr_step(self);
        if done { None } else { Some(value) }
    }
}

impl crate::__ZrNext for Cursor {
    fn zr_step(&mut self) -> (Self::Item, bool) { <Cursor>::next(self) }
}

fn identidad<'zr>(x: &'zr crate::__ZrIterator<i32>) -> &'zr crate::__ZrIterator<i32> {
    return x;
}

fn secuencia<'zr>(x: &'zr crate::__ZrIterable<i32>) -> &'zr crate::__ZrIterable<i32> {
    return x;
}

fn borrar(x: &Cursor) -> crate::__ZrIterator<i32> {
    return crate::__ZrIterator(::std::boxed::Box::new((*x).clone()));
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut cursor: crate::__ZrIterator<i32> = crate::__ZrIterator(::std::boxed::Box::new(Cursor { n: 2 }));
    let vista = identidad(&cursor);
    let mut copia: crate::__ZrIterator<i32> = (vista).to_owned();
    let (copied, _) = crate::__ZrNext::zr_step(&mut copia);
    println!("{}", copied);
    let (current, _) = crate::__ZrNext::zr_step(&mut cursor);
    println!("{}", current);
    for n in (identidad(&cursor)).to_owned() {
        println!("{}", n);
    }
    let mut temporal: crate::__ZrIterator<i32> = (identidad(&crate::__ZrIterator(::std::boxed::Box::new(Cursor { n: 6 })))).to_owned();
    let (temporary, _) = crate::__ZrNext::zr_step(&mut temporal);
    println!("{}", temporary);
    let concreto: Cursor = Cursor { n: 8 };
    let mut borrado: crate::__ZrIterator<i32> = borrar(&concreto);
    let (erased, _) = crate::__ZrNext::zr_step(&mut borrado);
    println!("{}", erased);
    let items: crate::__ZrIterable<i32> = { let __zr_tmp_0 = vec![4, 5]; crate::__ZrIterable(::std::rc::Rc::new(move || crate::__ZrIterableTrait::zr_iterator(&__zr_tmp_0))) };
    for n in crate::__ZrIterableTrait::zr_iterator(secuencia(&items)) {
        println!("{}", n);
    }
}
