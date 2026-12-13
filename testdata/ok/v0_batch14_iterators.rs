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

trait __ZrCursor<T>: 'static {
    fn step_cursor(&mut self) -> ::std::option::Option<T>;
    fn copy_cursor(&self) -> ::std::boxed::Box<dyn __ZrCursor<T>>;
}
impl<T: 'static, I: ::std::iter::Iterator<Item = T> + ::std::clone::Clone + 'static> __ZrCursor<T> for I {
    fn step_cursor(&mut self) -> ::std::option::Option<T> { ::std::iter::Iterator::next(self) }
    fn copy_cursor(&self) -> ::std::boxed::Box<dyn __ZrCursor<T>> { ::std::boxed::Box::new(self.clone()) }
}
pub(crate) struct __ZrIterator<T: 'static>(::std::boxed::Box<dyn __ZrCursor<T>>);
impl<T: 'static> ::std::clone::Clone for __ZrIterator<T> { fn clone(&self) -> Self { Self(self.0.copy_cursor()) } }
impl<T: 'static> ::std::iter::Iterator for __ZrIterator<T> {
    type Item = T;
    fn next(&mut self) -> ::std::option::Option<T> { self.0.step_cursor() }
}
pub(crate) trait __ZrIterableTrait<T: 'static> { fn zr_iterator(&self) -> __ZrIterator<T>; }
pub(crate) struct __ZrIterable<T: 'static>(::std::rc::Rc<dyn ::std::ops::Fn() -> __ZrIterator<T>>);
impl<T: 'static> ::std::clone::Clone for __ZrIterable<T> { fn clone(&self) -> Self { Self(self.0.clone()) } }
impl<T: 'static> __ZrIterableTrait<T> for __ZrIterable<T> { fn zr_iterator(&self) -> __ZrIterator<T> { (self.0)() } }
impl<T: ::std::clone::Clone + 'static> __ZrIterableTrait<T> for ::std::vec::Vec<T> { fn zr_iterator(&self) -> __ZrIterator<T> { __ZrIterator(::std::boxed::Box::new(self.clone().into_iter())) } }

#[derive(Clone, Copy)]
struct Cursor {
    n: i32,
}

impl Cursor {
    fn next(&mut self) -> Option<i32> {
        if self.n == 0 {
            return None;
        }
        self.n -= 1;
        return Some(self.n + 1);
    }
}

impl ::std::iter::Iterator for Cursor {
    type Item = i32;
    fn next(&mut self) -> ::std::option::Option<Self::Item> { <Cursor>::next(self) }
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
    println!("{}", (copia.next()).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (cursor.next()).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    for n in (identidad(&cursor)).to_owned() {
        println!("{}", n);
    }
    let mut temporal: crate::__ZrIterator<i32> = (identidad(&crate::__ZrIterator(::std::boxed::Box::new(Cursor { n: 6 })))).to_owned();
    println!("{}", (temporal.next()).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let concreto: Cursor = Cursor { n: 8 };
    let mut borrado: crate::__ZrIterator<i32> = borrar(&concreto);
    println!("{}", (borrado.next()).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let items: crate::__ZrIterable<i32> = { let __zr_tmp_0 = vec![4, 5]; crate::__ZrIterable(::std::rc::Rc::new(move || crate::__ZrIterableTrait::zr_iterator(&__zr_tmp_0))) };
    for n in crate::__ZrIterableTrait::zr_iterator(secuencia(&items)) {
        println!("{}", n);
    }
}
