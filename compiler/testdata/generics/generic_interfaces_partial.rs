#![forbid(unsafe_code)]
// Generado por zer desde generic_interfaces_partial.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

pub(crate) trait Getter: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Getter>;
    fn __zr_tmp_1(&self) -> &dyn Getter;
    fn __zr_tmp_2(&mut self) -> &mut dyn Getter;
    fn get<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Getter> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Getter for ::std::boxed::Box<dyn Getter> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Getter> { Getter::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> &dyn Getter { &**self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Getter { &mut **self }
    fn get<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { Getter::get(&**self) }
}

#[derive(Clone, Copy)]
struct Caja<T: ::std::clone::Clone + 'static> {
    value: T,
}

impl<T: ::std::clone::Clone + 'static> Caja<T> {
    fn get<'zr>(&'zr self) -> &'zr T {
        return &(self.value);
    }
}

impl Getter for Caja<String> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Getter> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Getter { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Getter { self }
    fn get<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Ok((<Caja<String>>::get(self)).as_str()) }
}

fn show<'zr, T: ::std::clone::Clone + 'static + Getter>(x: &'zr T) -> ::std::result::Result<&'zr str, String> {
    return Getter::get(x);
}

fn main() {
    let b: Caja<String> = Caja::<String> { value: String::from("text") };
    println!("{}", (match &(show::<Caja<String>>(&(b))) { Ok(__zr_view_3) => *__zr_view_3, Err(__zr_owned_4) => &**__zr_owned_4 }));
    let erased: ::std::boxed::Box<dyn Getter> = ::std::boxed::Box::new(Caja::<String> { value: String::from("erased") });
    println!("{}", (match &(Getter::get(::std::convert::AsRef::<dyn Getter>::as_ref(&erased))) { Ok(__zr_view_5) => *__zr_view_5, Err(__zr_owned_6) => &**__zr_owned_6 }));
}
