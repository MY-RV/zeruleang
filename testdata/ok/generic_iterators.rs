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
struct Box<T: ::std::clone::Clone + 'static> {
    v: T,
}

#[derive(Clone)]
struct Count<T: ::std::clone::Clone + 'static> {
    values: Vec<T>,
    index: usize,
}

#[derive(Clone)]
struct Items<T: ::std::clone::Clone + 'static> {
    values: Vec<T>,
}

impl<T: ::std::clone::Clone + 'static> Count<T> {
    fn next(&mut self) -> Option<T> {
        if self.index == ((self.values).len()) {
            return None;
        }
        let value: T = ((self.values)[(self.index) as usize]).clone();
        self.index += 1usize;
        return Some(value);
    }
}

impl<T: ::std::clone::Clone + 'static> Items<T> {
    fn __zr_iterator(&self) -> crate::__ZrIterator<T> {
        return crate::__ZrIterator(::std::boxed::Box::new(Count::<T> { values: (&(self.values)).to_vec(), index: 0usize }));
    }
}

impl<T: ::std::clone::Clone + 'static> ::std::iter::Iterator for Count<T> {
    type Item = T;
    fn next(&mut self) -> ::std::option::Option<Self::Item> { <Count<T>>::next(self) }
}

impl<T: ::std::clone::Clone + 'static> crate::__ZrIterableTrait<T> for Items<T> {
    fn zr_iterator(&self) -> crate::__ZrIterator<T> { self.__zr_iterator() }
}
impl<'a, T: ::std::clone::Clone + 'static> ::std::iter::IntoIterator for &'a Items<T> {
    type Item = T;
    type IntoIter = crate::__ZrIterator<Self::Item>;
    fn into_iter(self) -> Self::IntoIter { self.__zr_iterator() }
}

fn show<T: ::std::clone::Clone + 'static + ::std::fmt::Display, I: ::std::clone::Clone + 'static + ::std::iter::Iterator<Item = T>>(cursor: &I) {
    for x in (*cursor).clone() {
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
    println!("{}", (first::<i32, Count<i32>>(&(Count::<i32> { values: vec![9], index: 0usize }))).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let items: Items<String> = Items::<String> { values: vec![String::from("a"), String::from("b")] };
    for x in items.__zr_iterator() {
        print!("{}", x);
    }
    println!();
    show::<String, Count<String>>(&(Count::<String> { values: vec![String::from("c"), String::from("d")], index: 0usize }));
    showAll::<String, Items<String>>(&(items));
    showAll::<i32, Vec<i32>>(&((&(vec![4, 5])).to_vec()));
    let r#abstract: crate::__ZrIterable<String> = { let __zr_tmp_0 = items; crate::__ZrIterable(::std::rc::Rc::new(move || crate::__ZrIterableTrait::zr_iterator(&__zr_tmp_0))) };
    for x in crate::__ZrIterableTrait::zr_iterator(&(r#abstract)) {
        print!("{}", x);
    }
    println!();
    let mut cursor: crate::__ZrIterator<String> = crate::__ZrIterator(::std::boxed::Box::new(Count::<String> { values: vec![String::from("e"), String::from("f")], index: 0usize }));
    let head: Option<String> = cursor.next();
    println!("{}", (head).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    for x in cursor {
        print!("{}", x);
    }
    println!();
}

fn first<T: ::std::clone::Clone + 'static, I: ::std::clone::Clone + 'static + ::std::iter::Iterator<Item = T>>(cursor: &I) -> Option<T> {
    for x in (*cursor).clone() {
        return Some(x);
    }
    return None;
}
