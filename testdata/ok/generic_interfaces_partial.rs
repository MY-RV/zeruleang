#![forbid(unsafe_code)]
// Generado por zer desde generic_interfaces_partial.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

pub(crate) trait Getter: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Getter>;
    fn __zr_tmp_1(&self) -> Self where Self: Sized;
    fn __zr_tmp_2(&self) -> &dyn Getter;
    fn __zr_tmp_3(&mut self) -> &mut dyn Getter;
    fn get(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Getter> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Getter for ::std::boxed::Box<dyn Getter> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Getter> { Getter::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Getter { &**self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Getter { &mut **self }
    fn get(&self) -> String { Getter::get(&**self) }
}

#[derive(Clone, Copy)]
struct Box<T: ::std::clone::Clone + 'static> {
    value: T,
}

impl<T: ::std::clone::Clone + 'static> Box<T> {
    fn get(&self) -> T {
        return (self.value).clone();
    }
}

impl Getter for Box<String> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Getter> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Getter { self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Getter { self }
    fn get(&self) -> String { <Box<String>>::get(self) }
}

fn show<T: ::std::clone::Clone + 'static + Getter>(x: &T) -> String {
    return Getter::get(x);
}

fn main() {
    let b: Box<String> = Box::<String> { value: String::from("text") };
    println!("{}", show::<Box<String>>(&(b)));
    let erased: ::std::boxed::Box<dyn Getter> = ::std::boxed::Box::new(Box::<String> { value: String::from("erased") });
    println!("{}", Getter::get(::std::convert::AsRef::<dyn Getter>::as_ref(&erased)));
}
