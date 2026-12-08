#![forbid(unsafe_code)]
// Generado por zer desde generic_optional_abi.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

pub(crate) trait Check: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Check>;
    fn __zr_tmp_1(&self) -> Self where Self: Sized;
    fn __zr_tmp_2(&self) -> &dyn Check;
    fn __zr_tmp_3(&mut self) -> &mut dyn Check;
    fn check(&self, x: Option<i32>) -> bool;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Check> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Check for ::std::boxed::Box<dyn Check> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Check> { Check::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Check { &**self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Check { &mut **self }
    fn check(&self, x: Option<i32>) -> bool { Check::check(&**self, x) }
}

#[derive(Clone, Copy)]
struct Box<T: ::std::clone::Clone + 'static> {
    value: T,
}

impl<T: ::std::clone::Clone + 'static> Box<T> {
    fn check(&self, x: &Option<T>) -> bool {
        return (x).is_some();
    }
}

impl Check for Box<i32> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Check> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Check { self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Check { self }
    fn check(&self, x: Option<i32>) -> bool { <Box<i32>>::check(self, &x) }
}

fn present<T: ::std::clone::Clone + 'static>(x: &Option<T>) -> bool {
    return (x).is_some();
}

fn forward(x: Option<i32>) -> bool {
    return present::<i32>(&(x));
}

fn check<T: ::std::clone::Clone + 'static + Check>(x: &T) -> bool {
    return Check::check(x, Some(1));
}

fn main() {
    println!("{}", present::<i32>(&(Some(3))));
    println!("{}", present::<i32>(&(None)));
    println!("{}", forward(Some(4)));
    println!("{}", check::<Box<i32>>(&(Box::<i32> { value: 1 })));
}
