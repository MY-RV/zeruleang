#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

pub(crate) trait Named: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named>;
    fn __zr_tmp_1(&self) -> Self where Self: Sized;
    fn __zr_tmp_2(&self) -> &dyn Named;
    fn __zr_tmp_3(&mut self) -> &mut dyn Named;
    fn describe(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Named> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Named for ::std::boxed::Box<dyn Named> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { Named::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Named { &**self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Named { &mut **self }
    fn describe(&self) -> String { Named::describe(&**self) }
}

impl Named for String {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Named { self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Named { self }
    fn describe(&self) -> String { crate::ops_ext::ZrExtensionDescribe::describe(self) }
}

fn show<__zr_tmp_4: Named + ?Sized>(x: &__zr_tmp_4) -> String {
    return Named::describe(x);
}

fn forward(s: &str) -> String {
    return show(&((s).to_string()));
}

fn main() {
    let s: String = String::from("owned");
    println!("{}", show(&s));
    println!("{}", show(&(("literal").to_string())));
    println!("{}", forward(&s));
}

mod ops_ext {

    pub(crate) trait ZrExtensionDescribe {
        fn describe(&self) -> String;
    }
    impl ZrExtensionDescribe for String {
        fn describe(&self) -> String {
            return format!("text:{}", self);
        }
    }
}
