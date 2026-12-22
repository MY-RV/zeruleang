#![forbid(unsafe_code)]
// Generado por zer desde v0_s07_ref_identity.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Copy)]
struct Value {
    n: i32,
}

#[derive(Clone)]
struct Envelope {
    item: ::zrrt::refs::Ref<Value>,
}

#[derive(Clone, Copy)]
struct Unusual {
    n: i32,
}

impl Unusual {
    fn __zr_eq(&self, other: &Unusual) -> bool {
        return false;
    }
}

impl ::std::cmp::PartialEq for Unusual {
    fn eq(&self, other: &Self) -> bool { self.__zr_eq(other) }
}

fn keyOf(key: &::zrrt::refs::Ref<Value>, label: &str) -> ::zrrt::refs::Ref<Value> {
    println!("{}", label);
    return <::zrrt::refs::Ref<Value> as ::std::clone::Clone>::clone(&(key));
}

fn main() {
    let a: ::zrrt::refs::Ref<Value> = ::zrrt::refs::Ref::__zr_new(Value { n: 1 });
    let alias: ::zrrt::refs::Ref<Value> = <::zrrt::refs::Ref<Value> as ::std::clone::Clone>::clone(&(a));
    let b: ::zrrt::refs::Ref<Value> = ::zrrt::refs::Ref::__zr_new(Value { n: 1 });
    let c: ::zrrt::refs::Ref<Value> = ::zrrt::refs::Ref::__zr_new(Value { n: 2 });
    println!("{} {} {}", ::std::ptr::eq(::std::ptr::from_ref(&(a)).cast::<()>(), ::std::ptr::from_ref(&(a)).cast::<()>()), ::std::ptr::eq(::std::ptr::from_ref(&(a)).cast::<()>(), ::std::ptr::from_ref(&(alias)).cast::<()>()), ::std::ptr::eq(::std::ptr::from_ref(&(a)).cast::<()>(), ::std::ptr::from_ref(&(b)).cast::<()>()));
    println!("{} {} {} {} {}", ((a).__zr_read()).__zr_same_box((a).__zr_read()), ((a).__zr_read()).__zr_same_box((alias).__zr_read()), !(((a).__zr_read()).__zr_same_box((alias).__zr_read())), ((a).__zr_read()).__zr_same_box((b).__zr_read()), !(((a).__zr_read()).__zr_same_box((c).__zr_read())));
    let outer: ::zrrt::refs::IRef<Envelope> = ::zrrt::refs::IRef::__zr_new(Envelope { item: ::zrrt::refs::Ref::__zr_new(Value { n: 3 }) });
    let outerAlias: ::zrrt::refs::IRef<Envelope> = <::zrrt::refs::IRef<Envelope> as ::std::clone::Clone>::clone(&(outer));
    println!("{} {}", (((*(outer).__zr_get()).item).__zr_read()).__zr_same_box(((*(outerAlias).__zr_get()).item).__zr_read()), ::std::ptr::eq(::std::ptr::from_ref(&((*(outer).__zr_get()).item)).cast::<()>(), ::std::ptr::from_ref(&((*(outerAlias).__zr_get()).item)).cast::<()>()));
    let innerAlias: ::zrrt::refs::Ref<Value> = <::zrrt::refs::Ref<Value> as ::std::clone::Clone>::clone(&((*(outer).__zr_get()).item));
    println!("{} {}", (((*(outer).__zr_get()).item).__zr_read()).__zr_same_box((innerAlias).__zr_read()), ::std::ptr::eq(::std::ptr::from_ref(&((*(outer).__zr_get()).item)).cast::<()>(), ::std::ptr::from_ref(&(innerAlias)).cast::<()>()));
    let odd: ::zrrt::refs::IRef<Unusual> = ::zrrt::refs::IRef::__zr_new(Unusual { n: 0 });
    let oddAlias: ::zrrt::refs::IRef<Unusual> = <::zrrt::refs::IRef<Unusual> as ::std::clone::Clone>::clone(&(odd));
    println!("{} {} {}", ::std::ptr::eq(::std::ptr::from_ref(&(odd)).cast::<()>(), ::std::ptr::from_ref(&(oddAlias)).cast::<()>()), ((odd).__zr_read()).__zr_same_box((oddAlias).__zr_read()), !(((odd).__zr_read()).__zr_same_box((oddAlias).__zr_read())));
    println!("{}", { let __zr_tmp_0 = &(*(odd).__zr_get()); let __zr_tmp_1 = &(*(oddAlias).__zr_get()); __zr_tmp_0.__zr_eq(__zr_tmp_1) });
    let number: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(7);
    let numberAlias: ::zrrt::refs::Ref<i32> = <::zrrt::refs::Ref<i32> as ::std::clone::Clone>::clone(&(number));
    let otherNumber: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(7);
    println!("{} {} {}", ::std::ptr::eq(::std::ptr::from_ref(&(number)).cast::<()>(), ::std::ptr::from_ref(&(numberAlias)).cast::<()>()), ::std::ptr::eq(::std::ptr::from_ref(&(number)).cast::<()>(), ::std::ptr::from_ref(&(otherNumber)).cast::<()>()), ((number).__zr_read()).__zr_same_box((numberAlias).__zr_read()));
    let items: ::zrrt::refs::Ref<Vec<i32>> = ::zrrt::refs::Ref::__zr_new(vec![1, 2]);
    let itemsAlias: ::zrrt::refs::Ref<Vec<i32>> = <::zrrt::refs::Ref<Vec<i32>> as ::std::clone::Clone>::clone(&(items));
    let otherItems: ::zrrt::refs::Ref<Vec<i32>> = ::zrrt::refs::Ref::__zr_new(vec![1, 2]);
    println!("{} {}", ::std::ptr::eq(::std::ptr::from_ref(&(items)).cast::<()>(), ::std::ptr::from_ref(&(itemsAlias)).cast::<()>()), ::std::ptr::eq(::std::ptr::from_ref(&(items)).cast::<()>(), ::std::ptr::from_ref(&(otherItems)).cast::<()>()));
    println!("{}", ((keyOf(&a, "left")).__zr_read()).__zr_same_box((keyOf(&alias, "right")).__zr_read()));
    let left: ::zrrt::refs::Ref<Value> = keyOf(&a, "identity-left");
    let right: ::zrrt::refs::Ref<Value> = keyOf(&alias, "identity-right");
    println!("{}", ::std::ptr::eq(::std::ptr::from_ref(&(left)).cast::<()>(), ::std::ptr::from_ref(&(right)).cast::<()>()));
}
