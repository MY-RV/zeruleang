#![forbid(unsafe_code)]
// Generado por zer desde collection_cursor.zr. No editar.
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

pub(crate) trait ZrPrint { fn render(&self, out: &mut ::std::string::String, nested: bool); }
impl crate::ZrPrint for i32 {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        ::std::fmt::Write::write_fmt(out, format_args!("{}", self)).unwrap();
    }
}
impl<T: crate::ZrPrint + ?Sized> crate::ZrPrint for &T {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        crate::ZrPrint::render(&**self, out, nested);
    }
}
impl<T: crate::ZrPrint + ?Sized> crate::ZrPrint for &mut T {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        crate::ZrPrint::render(&**self, out, nested);
    }
}
impl<T: crate::ZrPrint> crate::ZrPrint for ::std::option::Option<T> {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        match self {
            ::std::option::Option::Some(value) => {
                crate::ZrPrint::render(value, out, nested);
            }
            ::std::option::Option::None => out.push_str("nil"),
        }
    }
}
impl<T: crate::ZrPrint> crate::ZrPrint for ::std::vec::Vec<T> {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push('[');
        for (i, item) in (self).iter().enumerate() {
            if i != 0 { out.push_str(", "); }
            crate::ZrPrint::render(item, out, true);
        }
        out.push(']');
    }
}
impl<T: crate::ZrPrint> crate::ZrPrint for [T] {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push('[');
        for (i, item) in (self).iter().enumerate() {
            if i != 0 { out.push_str(", "); }
            crate::ZrPrint::render(item, out, true);
        }
        out.push(']');
    }
}

struct Cursor {
    left: i32,
}

impl Cursor {
    fn __zr_clone(&self) -> Cursor {
        return Cursor { left: 0 };
    }

    fn next(&mut self) -> (i32, bool) {
        if self.left == 0 {
            return (0, true);
        }
        self.left -= 1;
        return (self.left + 1, false);
    }
}

impl ::std::clone::Clone for Cursor {
    fn clone(&self) -> Self { self.__zr_clone() }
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

fn serie() -> Option<Cursor> {
    return Some(Cursor { left: 2 });
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{}", (match serie() { Some(__zr_optional_3) => { let mut __zr_tmp_0 = __zr_optional_3; let __zr_tmp_2 = 0usize; let mut __zr_tmp_3 = None; let mut __zr_tmp_4: usize = 0; while let Some(__zr_tmp_1) = ::std::iter::Iterator::next(&mut __zr_tmp_0) { if __zr_tmp_4 == __zr_tmp_2 { __zr_tmp_3 = Some(__zr_tmp_1); break; } __zr_tmp_4 += 1; } __zr_tmp_3 }, None => None }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", { let mut __zr_out_5 = String::new(); crate::ZrPrint::render(&(match serie() { Some(__zr_optional_4) => Some({ let mut __zr_tmp_6 = __zr_optional_4; let __zr_tmp_8 = &(::std::boxed::Box::new(|v: i32| v == 1)); let mut __zr_tmp_9 = ::std::vec::Vec::new(); while let Some(__zr_tmp_7) = ::std::iter::Iterator::next(&mut __zr_tmp_6) { if (__zr_tmp_8)(__zr_tmp_7) { __zr_tmp_9.push(__zr_tmp_7); } } __zr_tmp_9 }), None => None }), &mut __zr_out_5, false); __zr_out_5 });
    println!("{}", { let mut __zr_out_11 = String::new(); crate::ZrPrint::render(&(match serie() { Some(__zr_optional_5) => Some({ let mut __zr_tmp_12 = __zr_optional_5; let __zr_tmp_14 = &(::std::boxed::Box::new(|v: i32| v + 1)); let mut __zr_tmp_15 = ::std::vec::Vec::new(); while let Some(__zr_tmp_13) = ::std::iter::Iterator::next(&mut __zr_tmp_12) { __zr_tmp_15.push((__zr_tmp_14)(__zr_tmp_13)); } __zr_tmp_15 }), None => None }), &mut __zr_out_11, false); __zr_out_11 });
    println!("{}", (match serie() { Some(__zr_optional_6) => Some({ let mut __zr_tmp_17 = __zr_optional_6; let __zr_tmp_19 = 2; let mut __zr_tmp_20 = false; while let Some(__zr_tmp_18) = ::std::iter::Iterator::next(&mut __zr_tmp_17) { if __zr_tmp_18 == __zr_tmp_19 { __zr_tmp_20 = true; break; } } __zr_tmp_20 }), None => None }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", { let mut __zr_out_22 = String::new(); crate::ZrPrint::render(&(match serie() { Some(__zr_optional_7) => Some({ let mut __zr_tmp_23 = __zr_optional_7; let mut __zr_tmp_26 = ::std::vec::Vec::new(); while let Some(__zr_tmp_24) = ::std::iter::Iterator::next(&mut __zr_tmp_23) { __zr_tmp_26.push(__zr_tmp_24); } __zr_tmp_26.sort(); __zr_tmp_26 }), None => None }), &mut __zr_out_22, false); __zr_out_22 });
}
