#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]
use crate::model::Named;
use crate::model::User;

fn main() {
    let mut u: User = User { n: 2 };
    println!("{}", crate::ops_ext::ZrExtensionInspect::inspect(&mut (u)));
    println!("{}", crate::ops_ext::ZrExtensionConsume::consume(u));
    let mut n: ::std::boxed::Box<dyn Named> = ::std::boxed::Box::new(User { n: 4 });
    println!("{}", crate::ops_ext::ZrExtensionInspect::inspect(::std::convert::AsMut::<dyn Named>::as_mut(&mut (n))));
    println!("{}", crate::ops_ext::ZrExtensionConsume::consume(n));
}

mod model {

    pub(crate) trait Named: 'static {
        fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named>;
        fn __zr_tmp_1(&self) -> Self where Self: Sized;
        fn __zr_tmp_2(&self) -> &dyn Named;
        fn __zr_tmp_3(&mut self) -> &mut dyn Named;
        fn read(&self) -> i32;
    }
    impl ::std::clone::Clone for ::std::boxed::Box<dyn Named> {
        fn clone(&self) -> Self { self.__zr_tmp_0() }
    }
    impl Named for ::std::boxed::Box<dyn Named> {
        fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { Named::__zr_tmp_0(&**self) }
        fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
        fn __zr_tmp_2(&self) -> &dyn Named { &**self }
        fn __zr_tmp_3(&mut self) -> &mut dyn Named { &mut **self }
        fn read(&self) -> i32 { Named::read(&**self) }
    }

    #[derive(Clone, Copy)]
    pub(crate) struct User {
        pub(crate) n: i32,
    }

    impl User {
        pub(crate) fn read(&self) -> i32 {
            return self.n;
        }
    }

    impl Named for User {
        fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
        fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
        fn __zr_tmp_2(&self) -> &dyn Named { self }
        fn __zr_tmp_3(&mut self) -> &mut dyn Named { self }
        fn read(&self) -> i32 { User::read(self) }
    }
}

mod ops_ext {
    use crate::model::Named;

    pub(crate) trait ZrExtensionInspect {
        fn inspect(&mut self) -> i32;
    }
    impl<__zr_tmp_4: Named + ?Sized> ZrExtensionInspect for __zr_tmp_4 {
        fn inspect(&mut self) -> i32 {
            return Named::read(self);
        }
    }

    pub(crate) trait ZrExtensionConsume {
        fn consume(self) -> i32;
    }
    impl<__zr_tmp_5: Named> ZrExtensionConsume for __zr_tmp_5 {
        fn consume(self) -> i32 {
            return Named::read(&self);
        }
    }
}
