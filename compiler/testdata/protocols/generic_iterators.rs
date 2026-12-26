#![forbid(unsafe_code)]
// Generado por zer desde generic_iterators.zr. No editar.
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
struct Caja<T: ::std::clone::Clone + 'static> {
    v: T,
}

#[derive(Clone)]
struct Count<T: ::std::clone::Clone + 'static> {
    values: Vec<T>,
    index: usize,
    end: T,
}

#[derive(Clone)]
struct Items<T: ::std::clone::Clone + 'static> {
    values: Vec<T>,
    end: T,
}

impl<T: ::std::clone::Clone + 'static> Count<T> {
    fn next(&mut self) -> (T, bool) {
        if self.index == ((self.values).len()) {
            return ((self.end).clone(), true);
        }
        let value: T = ((self.values)[(self.index) as usize]).clone();
        self.index += 1usize;
        return (value, false);
    }
}

impl<T: ::std::clone::Clone + 'static> Items<T> {
    fn __zr_iterator(&self) -> crate::__ZrIterator<T> {
        return crate::__ZrIterator(::std::boxed::Box::new(Count::<T> { values: (&(self.values)).to_vec(), index: 0usize, end: (self.end).clone() }));
    }
}

impl<T: ::std::clone::Clone + 'static> ::std::iter::Iterator for Count<T> {
    type Item = T;
    fn next(&mut self) -> ::std::option::Option<Self::Item> {
        let (value, done) = crate::__ZrNext::zr_step(self);
        if done { None } else { Some(value) }
    }
}

impl<T: ::std::clone::Clone + 'static> crate::__ZrNext for Count<T> {
    fn zr_step(&mut self) -> (Self::Item, bool) { <Count<T>>::next(self) }
}

impl<T: ::std::clone::Clone + 'static> crate::__ZrIterableTrait<T> for Items<T> {
    fn zr_iterator(&self) -> crate::__ZrTraversal<T> { crate::__ZrTraversal(::std::boxed::Box::new(self.__zr_iterator())) }
}
impl<'a, T: ::std::clone::Clone + 'static> ::std::iter::IntoIterator for &'a Items<T> {
    type Item = T;
    type IntoIter = crate::__ZrTraversal<Self::Item>;
    fn into_iter(self) -> Self::IntoIter { crate::__ZrTraversal(::std::boxed::Box::new(self.__zr_iterator())) }
}

fn show<T: ::std::clone::Clone + 'static + ::std::fmt::Display, I: ::std::clone::Clone + 'static + crate::__ZrNext<Item = T>>(cursor: &I) {
    for x in (cursor).clone() {
        print!("{} ", x);
    }
    println!();
}

fn showAll<T: ::std::clone::Clone + 'static + ::std::fmt::Display, I: ::std::clone::Clone + 'static + crate::__ZrIterableTrait<T>>(items: &I) {
    for x in crate::__ZrIterableTrait::zr_iterator(items) {
        print!("{} ", x);
    }
    println!();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{}", (first::<i32, Count<i32>>(&(Count::<i32> { values: vec![9], index: 0usize, end: 0 }))).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let items: Items<String> = Items::<String> { values: vec![String::from("a"), String::from("b")], end: String::from("") };
    for x in items.__zr_iterator() {
        print!("{}", x);
    }
    println!();
    show::<String, Count<String>>(&(Count::<String> { values: vec![String::from("c"), String::from("d")], index: 0usize, end: String::from("") }));
    showAll::<String, Items<String>>(&(items));
    showAll::<i32, Vec<i32>>(&(vec![4, 5]));
    let r#abstract: crate::__ZrIterable<String> = { let __zr_tmp_0 = items; crate::__ZrIterable(::std::rc::Rc::new(move || crate::__ZrIterableTrait::zr_iterator(&__zr_tmp_0))) };
    for x in crate::__ZrIterableTrait::zr_iterator(&(r#abstract)) {
        print!("{}", x);
    }
    println!();
    let mut cursor: crate::__ZrIterator<String> = crate::__ZrIterator(::std::boxed::Box::new(Count::<String> { values: vec![String::from("e"), String::from("f")], index: 0usize, end: String::from("fin") }));
    let mut head: String = String::from("");
    (head, _) = crate::__ZrNext::zr_step(&mut cursor);
    println!("{}", head);
    for x in cursor {
        print!("{}", x);
    }
    println!();
    let mut empty: crate::__ZrIterator<String> = crate::__ZrIterator(::std::boxed::Box::new(Count::<String> { values: vec![], index: 0usize, end: String::from("fin") }));
    let (end, done) = advance::<String, crate::__ZrIterator<String>>(&mut (empty));
    println!("{} {}", end, done);
    let native: crate::__ZrIterable<i32> = { let __zr_tmp_1 = vec![6, 7]; crate::__ZrIterable(::std::rc::Rc::new(move || crate::__ZrIterableTrait::zr_iterator(&__zr_tmp_1))) };
    let traversal: crate::__ZrTraversal<i32> = crate::__ZrIterableTrait::zr_iterator(&(native));
    for x in traversal {
        print!("{}", x);
    }
    println!();
}

fn advance<T: ::std::clone::Clone + 'static, I: ::std::clone::Clone + 'static + crate::__ZrNext<Item = T>>(cursor: &mut I) -> (T, bool) {
    return crate::__ZrNext::zr_step(cursor);
}

fn first<T: ::std::clone::Clone + 'static, I: ::std::clone::Clone + 'static + crate::__ZrNext<Item = T>>(cursor: &I) -> Option<T> {
    for x in (cursor).clone() {
        return Some(x);
    }
    return None;
}
