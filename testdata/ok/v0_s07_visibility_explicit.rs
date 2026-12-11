#![forbid(unsafe_code)]
// Generado por zer desde v0_s07_visibility_explicit.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

pub(crate) trait PubContract: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn PubContract>;
    fn __zr_tmp_1(&self) -> Self where Self: Sized;
    fn __zr_tmp_2(&self) -> &dyn PubContract;
    fn __zr_tmp_3(&mut self) -> &mut dyn PubContract;
    fn read(&self) -> i32;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn PubContract> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl PubContract for ::std::boxed::Box<dyn PubContract> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn PubContract> { PubContract::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn PubContract { &**self }
    fn __zr_tmp_3(&mut self) -> &mut dyn PubContract { &mut **self }
    fn read(&self) -> i32 { PubContract::read(&**self) }
}

pub(crate) trait ItnContract: 'static {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn ItnContract>;
    fn __zr_tmp_5(&self) -> Self where Self: Sized;
    fn __zr_tmp_6(&self) -> &dyn ItnContract;
    fn __zr_tmp_7(&mut self) -> &mut dyn ItnContract;
    fn read(&self) -> i32;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn ItnContract> {
    fn clone(&self) -> Self { self.__zr_tmp_4() }
}
impl ItnContract for ::std::boxed::Box<dyn ItnContract> {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn ItnContract> { ItnContract::__zr_tmp_4(&**self) }
    fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_6(&self) -> &dyn ItnContract { &**self }
    fn __zr_tmp_7(&mut self) -> &mut dyn ItnContract { &mut **self }
    fn read(&self) -> i32 { ItnContract::read(&**self) }
}

pub(crate) trait LocContract: 'static {
    fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn LocContract>;
    fn __zr_tmp_9(&self) -> Self where Self: Sized;
    fn __zr_tmp_10(&self) -> &dyn LocContract;
    fn __zr_tmp_11(&mut self) -> &mut dyn LocContract;
    fn read(&self) -> i32;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn LocContract> {
    fn clone(&self) -> Self { self.__zr_tmp_8() }
}
impl LocContract for ::std::boxed::Box<dyn LocContract> {
    fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn LocContract> { LocContract::__zr_tmp_8(&**self) }
    fn __zr_tmp_9(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_10(&self) -> &dyn LocContract { &**self }
    fn __zr_tmp_11(&mut self) -> &mut dyn LocContract { &mut **self }
    fn read(&self) -> i32 { LocContract::read(&**self) }
}

#[derive(Clone, Copy)]
struct PubPub {
    n: i32,
}

#[derive(Clone, Copy)]
struct PubLoc {
    n: i32,
}

#[derive(Clone, Copy)]
struct PubItn {
    n: i32,
}

#[derive(Clone, Copy)]
struct ItnItn {
    n: i32,
}

#[derive(Clone, Copy)]
struct ItnPub {
    n: i32,
}

#[derive(Clone, Copy)]
struct ItnLoc {
    n: i32,
}

#[derive(Clone, Copy)]
struct LocLoc {
    n: i32,
}

#[derive(Clone, Copy)]
struct LocItn {
    n: i32,
}

#[derive(Clone, Copy)]
struct LocPub {
    n: i32,
}

impl PubPub {
    pub fn read(&self) -> i32 {
        return self.n;
    }
}

impl PubLoc {
    fn read(&self) -> i32 {
        return self.n;
    }
}

impl PubItn {
    pub(crate) fn read(&self) -> i32 {
        return self.n;
    }
}

impl ItnItn {
    pub(crate) fn read(&self) -> i32 {
        return self.n;
    }
}

impl ItnPub {
    pub fn read(&self) -> i32 {
        return self.n;
    }
}

impl ItnLoc {
    fn read(&self) -> i32 {
        return self.n;
    }
}

impl LocLoc {
    fn read(&self) -> i32 {
        return self.n;
    }
}

impl LocItn {
    pub(crate) fn read(&self) -> i32 {
        return self.n;
    }
}

impl LocPub {
    pub fn read(&self) -> i32 {
        return self.n;
    }
}

impl PubContract for PubPub {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn PubContract> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn PubContract { self }
    fn __zr_tmp_3(&mut self) -> &mut dyn PubContract { self }
    fn read(&self) -> i32 { PubPub::read(self) }
}

impl PubContract for PubLoc {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn PubContract> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn PubContract { self }
    fn __zr_tmp_3(&mut self) -> &mut dyn PubContract { self }
    fn read(&self) -> i32 { PubLoc::read(self) }
}

impl PubContract for PubItn {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn PubContract> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn PubContract { self }
    fn __zr_tmp_3(&mut self) -> &mut dyn PubContract { self }
    fn read(&self) -> i32 { PubItn::read(self) }
}

impl ItnContract for ItnItn {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn ItnContract> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_6(&self) -> &dyn ItnContract { self }
    fn __zr_tmp_7(&mut self) -> &mut dyn ItnContract { self }
    fn read(&self) -> i32 { ItnItn::read(self) }
}

impl ItnContract for ItnPub {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn ItnContract> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_6(&self) -> &dyn ItnContract { self }
    fn __zr_tmp_7(&mut self) -> &mut dyn ItnContract { self }
    fn read(&self) -> i32 { ItnPub::read(self) }
}

impl ItnContract for ItnLoc {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn ItnContract> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_6(&self) -> &dyn ItnContract { self }
    fn __zr_tmp_7(&mut self) -> &mut dyn ItnContract { self }
    fn read(&self) -> i32 { ItnLoc::read(self) }
}

impl LocContract for LocLoc {
    fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn LocContract> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_9(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_10(&self) -> &dyn LocContract { self }
    fn __zr_tmp_11(&mut self) -> &mut dyn LocContract { self }
    fn read(&self) -> i32 { LocLoc::read(self) }
}

impl LocContract for LocItn {
    fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn LocContract> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_9(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_10(&self) -> &dyn LocContract { self }
    fn __zr_tmp_11(&mut self) -> &mut dyn LocContract { self }
    fn read(&self) -> i32 { LocItn::read(self) }
}

impl LocContract for LocPub {
    fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn LocContract> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_9(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_10(&self) -> &dyn LocContract { self }
    fn __zr_tmp_11(&mut self) -> &mut dyn LocContract { self }
    fn read(&self) -> i32 { LocPub::read(self) }
}

fn main() {
    let value0: ::std::boxed::Box<dyn PubContract> = ::std::boxed::Box::new(PubPub { n: 0 });
    println!("{}", PubContract::read(::std::convert::AsRef::<dyn PubContract>::as_ref(&value0)));
    let value1: ::std::boxed::Box<dyn ItnContract> = ::std::boxed::Box::new(ItnItn { n: 1 });
    println!("{}", ItnContract::read(::std::convert::AsRef::<dyn ItnContract>::as_ref(&value1)));
    let value2: ::std::boxed::Box<dyn ItnContract> = ::std::boxed::Box::new(ItnPub { n: 2 });
    println!("{}", ItnContract::read(::std::convert::AsRef::<dyn ItnContract>::as_ref(&value2)));
    let value3: ::std::boxed::Box<dyn LocContract> = ::std::boxed::Box::new(LocLoc { n: 3 });
    println!("{}", LocContract::read(::std::convert::AsRef::<dyn LocContract>::as_ref(&value3)));
    let value4: ::std::boxed::Box<dyn LocContract> = ::std::boxed::Box::new(LocItn { n: 4 });
    println!("{}", LocContract::read(::std::convert::AsRef::<dyn LocContract>::as_ref(&value4)));
    let value5: ::std::boxed::Box<dyn LocContract> = ::std::boxed::Box::new(LocPub { n: 5 });
    println!("{}", LocContract::read(::std::convert::AsRef::<dyn LocContract>::as_ref(&value5)));
    let value6: ::std::boxed::Box<dyn PubContract> = ::std::boxed::Box::new(PubLoc { n: 6 });
    println!("{}", PubContract::read(::std::convert::AsRef::<dyn PubContract>::as_ref(&value6)));
    let value7: ::std::boxed::Box<dyn PubContract> = ::std::boxed::Box::new(PubItn { n: 7 });
    println!("{}", PubContract::read(::std::convert::AsRef::<dyn PubContract>::as_ref(&value7)));
    let value8: ::std::boxed::Box<dyn ItnContract> = ::std::boxed::Box::new(ItnLoc { n: 8 });
    println!("{}", ItnContract::read(::std::convert::AsRef::<dyn ItnContract>::as_ref(&value8)));
}
