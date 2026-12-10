#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]
use crate::api::Internal;
use crate::api::Local;
use crate::api::LocalOnly;
use crate::lib::Public;
use crate::lib::Remote;

pub(crate) trait LocalContract: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn LocalContract>;
    fn __zr_tmp_1(&self) -> Self where Self: Sized;
    fn __zr_tmp_2(&self) -> &dyn LocalContract;
    fn __zr_tmp_3(&mut self) -> &mut dyn LocalContract;
    fn read(&self) -> i32;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn LocalContract> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl LocalContract for ::std::boxed::Box<dyn LocalContract> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn LocalContract> { LocalContract::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn LocalContract { &**self }
    fn __zr_tmp_3(&mut self) -> &mut dyn LocalContract { &mut **self }
    fn read(&self) -> i32 { LocalContract::read(&**self) }
}

fn main() {
    let a: ::std::boxed::Box<dyn Internal> = ::std::boxed::Box::new(Local {  });
    let b: ::std::boxed::Box<dyn Public> = ::std::boxed::Box::new(Remote {  });
    let c: ::std::boxed::Box<dyn LocalContract> = ::std::boxed::Box::new(LocalOnly {  });
    println!("{}", LocalContract::read(::std::convert::AsRef::<dyn LocalContract>::as_ref(&c)));
    println!("{}", Internal::read(::std::convert::AsRef::<dyn Internal>::as_ref(&a)));
    println!("{}", Public::read(::std::convert::AsRef::<dyn Public>::as_ref(&b)));
}

mod api {

    pub(crate) trait Internal: 'static {
        fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Internal>;
        fn __zr_tmp_5(&self) -> Self where Self: Sized;
        fn __zr_tmp_6(&self) -> &dyn Internal;
        fn __zr_tmp_7(&mut self) -> &mut dyn Internal;
        fn read(&self) -> i32;
    }
    impl ::std::clone::Clone for ::std::boxed::Box<dyn Internal> {
        fn clone(&self) -> Self { self.__zr_tmp_4() }
    }
    impl Internal for ::std::boxed::Box<dyn Internal> {
        fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Internal> { Internal::__zr_tmp_4(&**self) }
        fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
        fn __zr_tmp_6(&self) -> &dyn Internal { &**self }
        fn __zr_tmp_7(&mut self) -> &mut dyn Internal { &mut **self }
        fn read(&self) -> i32 { Internal::read(&**self) }
    }

    #[derive(Clone, Copy)]
    pub(crate) struct Local {
    }

    #[derive(Clone, Copy)]
    pub(crate) struct LocalOnly {
    }

    impl Local {
        pub(crate) fn read(&self) -> i32 {
            return 7;
        }
    }

    impl LocalOnly {
        fn read(&self) -> i32 {
            return 11;
        }
    }

    impl crate::LocalContract for LocalOnly {
        fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn crate::LocalContract> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
        fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
        fn __zr_tmp_2(&self) -> &dyn crate::LocalContract { self }
        fn __zr_tmp_3(&mut self) -> &mut dyn crate::LocalContract { self }
        fn read(&self) -> i32 { LocalOnly::read(self) }
    }

    impl Internal for Local {
        fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Internal> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
        fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
        fn __zr_tmp_6(&self) -> &dyn Internal { self }
        fn __zr_tmp_7(&mut self) -> &mut dyn Internal { self }
        fn read(&self) -> i32 { Local::read(self) }
    }
}

mod lib {

    pub(crate) trait Public: 'static {
        fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn Public>;
        fn __zr_tmp_9(&self) -> Self where Self: Sized;
        fn __zr_tmp_10(&self) -> &dyn Public;
        fn __zr_tmp_11(&mut self) -> &mut dyn Public;
        fn read(&self) -> i32;
    }
    impl ::std::clone::Clone for ::std::boxed::Box<dyn Public> {
        fn clone(&self) -> Self { self.__zr_tmp_8() }
    }
    impl Public for ::std::boxed::Box<dyn Public> {
        fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn Public> { Public::__zr_tmp_8(&**self) }
        fn __zr_tmp_9(&self) -> Self { ::std::clone::Clone::clone(self) }
        fn __zr_tmp_10(&self) -> &dyn Public { &**self }
        fn __zr_tmp_11(&mut self) -> &mut dyn Public { &mut **self }
        fn read(&self) -> i32 { Public::read(&**self) }
    }

    #[derive(Clone, Copy)]
    pub struct Remote {
    }

    impl Remote {
        pub fn read(&self) -> i32 {
            return 9;
        }
    }

    impl Public for Remote {
        fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn Public> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
        fn __zr_tmp_9(&self) -> Self { ::std::clone::Clone::clone(self) }
        fn __zr_tmp_10(&self) -> &dyn Public { self }
        fn __zr_tmp_11(&mut self) -> &mut dyn Public { self }
        fn read(&self) -> i32 { Remote::read(self) }
    }
}
