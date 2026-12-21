#![forbid(unsafe_code)]
// Generado por zer desde vref_new.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn ver(v: &::zrrt::refs::VRef<i32>) {
    println!("vista");
}

fn original(r: &::zrrt::refs::Ref<i32>) {
    println!("original");
}

fn vista<T: ::std::clone::Clone + 'static>(r: &::zrrt::refs::Ref<T>) -> ::zrrt::refs::VRef<T> {
    return r.__zr_view();
}

fn main() {
    let r: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(5);
    let i: ::zrrt::refs::IRef<i32> = ::zrrt::refs::IRef::__zr_new(6);
    let a: ::zrrt::refs::VRef<i32> = r.__zr_view();
    let b: ::zrrt::refs::VRef<i32> = i.__zr_view();
    ver(&a);
    ver(&b);
    ver(&vista::<i32>(&r));
    ver(&i.__zr_view());
    original(&r);
    println!("{}", (*(i).__zr_get()));
}
