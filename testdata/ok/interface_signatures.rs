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
    fn name<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Named> {
    fn clone(&self) -> Self { self.__zr_tmp_3() }
}
impl Named for ::std::boxed::Box<dyn Named> {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Named> { Named::__zr_tmp_3(&**self) }
    fn __zr_tmp_4(&self) -> &dyn Named { &**self }
    fn __zr_tmp_5(&mut self) -> &mut dyn Named { &mut **self }
    fn name<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { Named::name(&**self) }
}

pub(crate) trait Greet: 'static {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Greet>;
    fn __zr_tmp_7(&self) -> &dyn Greet;
    fn __zr_tmp_8(&mut self) -> &mut dyn Greet;
    fn greet<'zr>(&'zr self, other: &dyn Named) -> ::std::result::Result<&'zr str, String>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Greet> {
    fn clone(&self) -> Self { self.__zr_tmp_6() }
}
impl Greet for ::std::boxed::Box<dyn Greet> {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Greet> { Greet::__zr_tmp_6(&**self) }
    fn __zr_tmp_7(&self) -> &dyn Greet { &**self }
    fn __zr_tmp_8(&mut self) -> &mut dyn Greet { &mut **self }
    fn greet<'zr>(&'zr self, other: &dyn Named) -> ::std::result::Result<&'zr str, String> { Greet::greet(&**self, other) }
}

pub(crate) trait MaybeCopy: 'static {
    fn __zr_tmp_9(&self) -> ::std::boxed::Box<dyn MaybeCopy>;
    fn __zr_tmp_10(&self) -> &dyn MaybeCopy;
    fn __zr_tmp_11(&mut self) -> &mut dyn MaybeCopy;
    fn duplicate<'zr>(&'zr self) -> ::std::result::Result<&'zr Option<::std::boxed::Box<dyn MaybeCopy>>, Option<::std::boxed::Box<dyn MaybeCopy>>>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn MaybeCopy> {
    fn clone(&self) -> Self { self.__zr_tmp_9() }
}
impl MaybeCopy for ::std::boxed::Box<dyn MaybeCopy> {
    fn __zr_tmp_9(&self) -> ::std::boxed::Box<dyn MaybeCopy> { MaybeCopy::__zr_tmp_9(&**self) }
    fn __zr_tmp_10(&self) -> &dyn MaybeCopy { &**self }
    fn __zr_tmp_11(&mut self) -> &mut dyn MaybeCopy { &mut **self }
    fn duplicate<'zr>(&'zr self) -> ::std::result::Result<&'zr Option<::std::boxed::Box<dyn MaybeCopy>>, Option<::std::boxed::Box<dyn MaybeCopy>>> { MaybeCopy::duplicate(&**self) }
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
    fn greet<'zr, __zr_tmp_12: Named + ?Sized>(&self, other: &'zr __zr_tmp_12) -> ::std::result::Result<&'zr str, String> {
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
    fn name<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Err(A::name(self)) }
}

impl Greet for B {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Greet> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_7(&self) -> &dyn Greet { self }
    fn __zr_tmp_8(&mut self) -> &mut dyn Greet { self }
    fn greet<'zr>(&'zr self, other: &dyn Named) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Err((match B::greet(self, other) { Ok(__zr_view_13) => (__zr_view_13).to_owned(), Err(__zr_owned_14) => __zr_owned_14 })) }
}

impl MaybeCopy for Number {
    fn __zr_tmp_9(&self) -> ::std::boxed::Box<dyn MaybeCopy> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_10(&self) -> &dyn MaybeCopy { self }
    fn __zr_tmp_11(&mut self) -> &mut dyn MaybeCopy { self }
    fn duplicate<'zr>(&'zr self) -> ::std::result::Result<&'zr Option<::std::boxed::Box<dyn MaybeCopy>>, Option<::std::boxed::Box<dyn MaybeCopy>>> { ::std::result::Result::Err(Number::duplicate(self)) }
}

fn greet<'zr, __zr_tmp_15: Greet + ?Sized, __zr_tmp_16: Named + ?Sized>(x: &'zr __zr_tmp_15, other: &__zr_tmp_16) -> ::std::result::Result<&'zr str, String> {
    return Greet::greet(x, (other).__zr_tmp_4());
}

fn main() {
    let b: ::std::boxed::Box<dyn Greet> = ::std::boxed::Box::new(B {  });
    let a: ::std::boxed::Box<dyn Named> = ::std::boxed::Box::new(A { s: String::from("hello") });
    println!("{}", (match &(greet(::std::convert::AsRef::<dyn Greet>::as_ref(&b), ::std::convert::AsRef::<dyn Named>::as_ref(&a))) { Ok(__zr_view_17) => *__zr_view_17, Err(__zr_owned_18) => &**__zr_owned_18 }));
    println!("{}", (match &(greet(&(B {  }), &(A { s: String::from("concrete") }))) { Ok(__zr_view_19) => *__zr_view_19, Err(__zr_owned_20) => &**__zr_owned_20 }));
    let collision: ::std::boxed::Box<dyn Getter> = ::std::boxed::Box::new(Thing { n: 4 });
    println!("{}", Getter::as_ref(::std::convert::AsRef::<dyn Getter>::as_ref(&collision)));
    let copied: Option<::std::boxed::Box<dyn MaybeCopy>> = (match copyMaybe(&(Number { n: 3 })) { Ok(__zr_view_21) => (__zr_view_21).to_owned(), Err(__zr_owned_22) => __zr_owned_22 });
    println!("{}", (copied).is_some());
}

fn copyMaybe<'zr, __zr_tmp_23: MaybeCopy + ?Sized>(x: &'zr __zr_tmp_23) -> ::std::result::Result<&'zr Option<::std::boxed::Box<dyn MaybeCopy>>, Option<::std::boxed::Box<dyn MaybeCopy>>> {
    return MaybeCopy::duplicate(x);
}
