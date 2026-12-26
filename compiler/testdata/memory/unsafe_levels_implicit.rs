#![forbid(unsafe_code)]
// Generado por zer desde unsafe_levels_implicit.zr. No editar.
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
struct Dato {
    n: i32,
}

#[derive(Clone, Copy)]
struct Cursor {
    queda: i32,
}

#[derive(Clone, Copy)]
struct Serie {
}

impl Dato {
    fn __zr_add(&self, otro: &Dato) -> Dato {
        return Dato { n: self.n + otro.n };
    }

    fn __zr_lt(&self, otro: &Dato) -> bool {
        return self.n < otro.n;
    }

    fn __zr_eq(&self, otro: &Dato) -> bool {
        return self.n == otro.n;
    }
}

impl Cursor {
    fn next(&mut self) -> (i32, bool) {
        if self.queda == 0 {
            return (0, true);
        }
        self.queda -= 1;
        return (self.queda + 1, false);
    }
}

impl Serie {
    fn __zr_iterator(&self) -> Cursor {
        return Cursor { queda: 2 };
    }
}

impl ::std::cmp::PartialEq for Dato {
    fn eq(&self, other: &Self) -> bool { self.__zr_eq(other) }
}

impl ::std::cmp::PartialOrd for Dato {
    fn partial_cmp(&self, other: &Self) -> ::std::option::Option<::std::cmp::Ordering> {
        if self.__zr_lt(other) { ::std::option::Option::Some(::std::cmp::Ordering::Less) }
        else if other.__zr_lt(self) { ::std::option::Option::Some(::std::cmp::Ordering::Greater) }
        else { ::std::option::Option::Some(::std::cmp::Ordering::Equal) }
    }
    fn lt(&self, other: &Self) -> bool { self.__zr_lt(other) }
    fn gt(&self, other: &Self) -> bool { other.__zr_lt(self) }
    fn le(&self, other: &Self) -> bool { !other.__zr_lt(self) }
    fn ge(&self, other: &Self) -> bool { !self.__zr_lt(other) }
}

impl ::std::ops::Add<Dato> for Dato {
    type Output = Dato;
    fn add(self, mut other: Dato) -> Self::Output { self.__zr_add(&other) }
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

impl crate::__ZrIterableTrait<i32> for Serie {
    fn zr_iterator(&self) -> crate::__ZrTraversal<i32> { crate::__ZrTraversal(::std::boxed::Box::new(self.__zr_iterator())) }
}
impl<'a> ::std::iter::IntoIterator for &'a Serie {
    type Item = i32;
    type IntoIter = crate::__ZrTraversal<Self::Item>;
    fn into_iter(self) -> Self::IntoIter { crate::__ZrTraversal(::std::boxed::Box::new(self.__zr_iterator())) }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut a: Dato = Dato { n: 1 };
    let b: Dato = Dato { n: 2 };
    {
        { let __zr_tmp_0 = &b; let __zr_tmp_1 = (a).__zr_add(__zr_tmp_0); a = __zr_tmp_1; }
    };
    println!("{}", a.n);
    let mut datos: Vec<Dato> = vec![a, b];
    {
        { let __zr_tmp_2 = &mut (datos); __zr_tmp_2.sort_by(|__zr_tmp_3, __zr_tmp_4| if __zr_tmp_3.__zr_lt(__zr_tmp_4) { ::std::cmp::Ordering::Less } else if __zr_tmp_4.__zr_lt(__zr_tmp_3) { ::std::cmp::Ordering::Greater } else { ::std::cmp::Ordering::Equal });  };
    };
    println!("{}", (datos)[(0) as usize].n);
    {
        println!("{}", { let __zr_tmp_7 = &(datos); let mut __zr_tmp_5 = __zr_tmp_7.iter(); let __zr_tmp_8 = &(Dato { n: 2 }); let mut __zr_tmp_9 = false; while let Some(__zr_tmp_6) = ::std::iter::Iterator::next(&mut __zr_tmp_5) { if { let __zr_tmp_11 = &__zr_tmp_6; let __zr_tmp_12 = &__zr_tmp_8; __zr_tmp_11.__zr_eq(__zr_tmp_12) } { __zr_tmp_9 = true; break; } } __zr_tmp_9 });
    };
    {
        let serie: Serie = Serie {  };
        for n in serie.__zr_iterator() {
            println!("{}", n);
        }
    };
}
