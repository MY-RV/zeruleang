#![forbid(unsafe_code)]
// Generado por zer desde interface_signatures.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

pub(crate) trait Getter: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Getter>;
    fn __zr_tmp_1(&self) -> &dyn Getter;
    fn __zr_tmp_2(&mut self) -> &mut dyn Getter;
    fn as_ref(&self) -> i32;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Getter> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Getter for ::std::boxed::Box<dyn Getter> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Getter> { Getter::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> &dyn Getter { &**self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Getter { &mut **self }
    fn as_ref(&self) -> i32 { Getter::as_ref(&**self) }
}

pub(crate) trait Named: 'static {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Named>;
    fn __zr_tmp_4(&self) -> &dyn Named;
    fn __zr_tmp_5(&mut self) -> &mut dyn Named;
    fn name(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Named> {
    fn clone(&self) -> Self { self.__zr_tmp_3() }
}
impl Named for ::std::boxed::Box<dyn Named> {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Named> { Named::__zr_tmp_3(&**self) }
    fn __zr_tmp_4(&self) -> &dyn Named { &**self }
    fn __zr_tmp_5(&mut self) -> &mut dyn Named { &mut **self }
    fn name(&self) -> String { Named::name(&**self) }
}

pub(crate) trait Greet: 'static {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Greet>;
    fn __zr_tmp_7(&self) -> &dyn Greet;
    fn __zr_tmp_8(&mut self) -> &mut dyn Greet;
    fn greet(&self, other: &dyn Named) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Greet> {
    fn clone(&self) -> Self { self.__zr_tmp_6() }
}
impl Greet for ::std::boxed::Box<dyn Greet> {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Greet> { Greet::__zr_tmp_6(&**self) }
    fn __zr_tmp_7(&self) -> &dyn Greet { &**self }
    fn __zr_tmp_8(&mut self) -> &mut dyn Greet { &mut **self }
    fn greet(&self, other: &dyn Named) -> String { Greet::greet(&**self, other) }
}

pub(crate) trait MaybeCopy: 'static {
    fn __zr_tmp_9(&self) -> ::std::boxed::Box<dyn MaybeCopy>;
    fn __zr_tmp_10(&self) -> &dyn MaybeCopy;
    fn __zr_tmp_11(&mut self) -> &mut dyn MaybeCopy;
    fn duplicate(&self) -> Option<::std::boxed::Box<dyn MaybeCopy>>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn MaybeCopy> {
    fn clone(&self) -> Self { self.__zr_tmp_9() }
}
impl MaybeCopy for ::std::boxed::Box<dyn MaybeCopy> {
    fn __zr_tmp_9(&self) -> ::std::boxed::Box<dyn MaybeCopy> { MaybeCopy::__zr_tmp_9(&**self) }
    fn __zr_tmp_10(&self) -> &dyn MaybeCopy { &**self }
    fn __zr_tmp_11(&mut self) -> &mut dyn MaybeCopy { &mut **self }
    fn duplicate(&self) -> Option<::std::boxed::Box<dyn MaybeCopy>> { MaybeCopy::duplicate(&**self) }
}

#[derive(Clone, Copy)]
struct Thing {
    n: i32,
}

#[derive(Clone)]
struct A {
    s: String,
}

#[derive(Clone, Copy)]
struct B {
}

#[derive(Clone, Copy)]
struct Number {
    n: i32,
}

impl Thing {
    fn as_ref(&self) -> i32 {
        return self.n;
    }
}

impl A {
    fn name(&self) -> String {
        return self.s.clone();
    }
}

impl B {
    fn greet<__zr_tmp_12: Named + ?Sized>(&self, other: &__zr_tmp_12) -> String {
        return Named::name(other);
    }
}

impl Number {
    fn duplicate(&self) -> Option<::std::boxed::Box<dyn MaybeCopy>> {
        return Some(::std::boxed::Box::new(Number { n: self.n }));
    }
}

impl Getter for Thing {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Getter> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Getter { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Getter { self }
    fn as_ref(&self) -> i32 { Thing::as_ref(self) }
}

impl Named for A {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_4(&self) -> &dyn Named { self }
    fn __zr_tmp_5(&mut self) -> &mut dyn Named { self }
    fn name(&self) -> String { A::name(self) }
}

impl Greet for B {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Greet> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_7(&self) -> &dyn Greet { self }
    fn __zr_tmp_8(&mut self) -> &mut dyn Greet { self }
    fn greet(&self, other: &dyn Named) -> String { B::greet(self, other) }
}

impl MaybeCopy for Number {
    fn __zr_tmp_9(&self) -> ::std::boxed::Box<dyn MaybeCopy> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_10(&self) -> &dyn MaybeCopy { self }
    fn __zr_tmp_11(&mut self) -> &mut dyn MaybeCopy { self }
    fn duplicate(&self) -> Option<::std::boxed::Box<dyn MaybeCopy>> { Number::duplicate(self) }
}

fn greet<__zr_tmp_13: Greet + ?Sized, __zr_tmp_14: Named + ?Sized>(x: &__zr_tmp_13, other: &__zr_tmp_14) -> String {
    return Greet::greet(x, (other).__zr_tmp_4());
}

fn main() {
    let b: ::std::boxed::Box<dyn Greet> = ::std::boxed::Box::new(B {  });
    let a: ::std::boxed::Box<dyn Named> = ::std::boxed::Box::new(A { s: String::from("hello") });
    println!("{}", greet(::std::convert::AsRef::<dyn Greet>::as_ref(&b), ::std::convert::AsRef::<dyn Named>::as_ref(&a)));
    println!("{}", greet(&(B {  }), &(A { s: String::from("concrete") })));
    let collision: ::std::boxed::Box<dyn Getter> = ::std::boxed::Box::new(Thing { n: 4 });
    println!("{}", Getter::as_ref(::std::convert::AsRef::<dyn Getter>::as_ref(&collision)));
    let copied: Option<::std::boxed::Box<dyn MaybeCopy>> = copyMaybe(&(Number { n: 3 }));
    println!("{}", (copied).is_some());
}

fn copyMaybe<__zr_tmp_15: MaybeCopy + ?Sized>(x: &__zr_tmp_15) -> Option<::std::boxed::Box<dyn MaybeCopy>> {
    return MaybeCopy::duplicate(x);
}
