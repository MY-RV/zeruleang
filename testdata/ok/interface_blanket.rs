#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]
use crate::model::Named;
use crate::model::Item;

pub(crate) trait Greetable: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Greetable>;
    fn __zr_tmp_1(&self) -> Self where Self: Sized;
    fn __zr_tmp_2(&self) -> &dyn Greetable;
    fn __zr_tmp_3(&mut self) -> &mut dyn Greetable;
    fn greet(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Greetable> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Greetable for ::std::boxed::Box<dyn Greetable> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Greetable> { Greetable::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Greetable { &**self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Greetable { &mut **self }
    fn greet(&self) -> String { Greetable::greet(&**self) }
}

fn show<T: ::std::clone::Clone + 'static + Named>(x: &T) -> String {
    return crate::ops_ext::ZrExtensionGreet::greet(x);
}

fn showGreet<T: ::std::clone::Clone + 'static + Greetable>(x: &T) -> String {
    return Greetable::greet(x);
}

fn main() {
    let x: Item = Item { name: String::from("concrete") };
    println!("{}", crate::ops_ext::ZrExtensionGreet::greet(&(x)));
    println!("{}", x.name);
    println!("{}", show::<Item>(&(x)));
    println!("{}", showGreet::<Item>(&(x)));
    let y: ::std::boxed::Box<dyn Named> = ::std::boxed::Box::new(Item { name: String::from("erased") });
    println!("{}", crate::ops_ext::ZrExtensionGreet::greet(::std::convert::AsRef::<dyn Named>::as_ref(&y)));
    println!("{}", crate::ops_ext::ZrExtensionGreet::greet(::std::convert::AsRef::<dyn Named>::as_ref(&y)));
    let z: ::std::boxed::Box<dyn Greetable> = ::std::boxed::Box::new(Item { name: String::from("adapter") });
    println!("{}", Greetable::greet(::std::convert::AsRef::<dyn Greetable>::as_ref(&z)));
    println!("{}", crate::ops_ext::ZrExtensionEcho::echo::<::std::boxed::Box<dyn Named>>(::std::convert::AsRef::<dyn Named>::as_ref(&y), &(y)));
}

mod model {

    pub(crate) trait Named: 'static {
        fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Named>;
        fn __zr_tmp_5(&self) -> Self where Self: Sized;
        fn __zr_tmp_6(&self) -> &dyn Named;
        fn __zr_tmp_7(&mut self) -> &mut dyn Named;
        fn describe(&self) -> String;
    }
    impl ::std::clone::Clone for ::std::boxed::Box<dyn Named> {
        fn clone(&self) -> Self { self.__zr_tmp_4() }
    }
    impl Named for ::std::boxed::Box<dyn Named> {
        fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Named> { Named::__zr_tmp_4(&**self) }
        fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
        fn __zr_tmp_6(&self) -> &dyn Named { &**self }
        fn __zr_tmp_7(&mut self) -> &mut dyn Named { &mut **self }
        fn describe(&self) -> String { Named::describe(&**self) }
    }

    #[derive(Clone)]
    pub(crate) struct Item {
        pub(crate) name: String,
    }

    impl Item {
        pub(crate) fn describe(&self) -> String {
            return self.name.clone();
        }
    }

    impl crate::Greetable for Item {
        fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn crate::Greetable> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
        fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
        fn __zr_tmp_2(&self) -> &dyn crate::Greetable { self }
        fn __zr_tmp_3(&mut self) -> &mut dyn crate::Greetable { self }
        fn greet(&self) -> String { crate::ops_ext::ZrExtensionGreet::greet(self) }
    }

    impl Named for Item {
        fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
        fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
        fn __zr_tmp_6(&self) -> &dyn Named { self }
        fn __zr_tmp_7(&mut self) -> &mut dyn Named { self }
        fn describe(&self) -> String { Item::describe(self) }
    }
}

mod ops_ext {
    use crate::model::Named;

    pub(crate) trait ZrExtensionGreet {
        fn greet(&self) -> String;
    }
    impl<__zr_tmp_8: Named + ?Sized> ZrExtensionGreet for __zr_tmp_8 {
        fn greet(&self) -> String {
            return format!("hello {}", Named::describe(self));
        }
    }

    pub(crate) trait ZrExtensionEcho {
        fn echo<T: ::std::clone::Clone + 'static + Named>(&self, other: &T) -> String;
    }
    impl<__zr_tmp_9: Named + ?Sized> ZrExtensionEcho for __zr_tmp_9 {
        fn echo<T: ::std::clone::Clone + 'static + Named>(&self, other: &T) -> String {
            return format!("{} + {}", Named::describe(self), Named::describe(other));
        }
    }
}
