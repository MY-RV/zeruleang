#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]
use crate::contracts::Labeled as Named;
use crate::contracts::Textual;
use crate::model::Item;

fn show<T: ::std::clone::Clone + 'static + Named>(x: &T) -> String {
    return Named::label(x);
}

fn forward<T: ::std::clone::Clone + 'static + Named>(x: &T) -> String {
    return show::<T>(x);
}

fn describeText<T: ::std::clone::Clone + 'static + Textual>(x: &T) -> String {
    return Textual::__zr_contract_protocol(x);
}

fn main() {
    let item: Item = Item { n: 3 };
    println!("{}", forward::<Item>(&(item)));
    println!("{}", show::<i32>(&(4)));
    println!("{}", describeText::<Item>(&(item)));
    let value: ::std::boxed::Box<dyn Named> = ::std::boxed::Box::new(Item { n: 5 });
    println!("{}", Named::label(::std::convert::AsRef::<dyn Named>::as_ref(&value)));
    let values: Vec<::std::boxed::Box<dyn Named>> = vec![::std::boxed::Box::new(Item { n: 6 }), ::std::boxed::Box::new(7)];
    for v in (&(values)).iter() {
        println!("{}", Named::label(::std::convert::AsRef::<dyn Named>::as_ref(v)));
    }
}

mod contracts {

    pub(crate) trait Labeled: 'static {
        fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Labeled>;
        fn __zr_tmp_1(&self) -> Self where Self: Sized;
        fn __zr_tmp_2(&self) -> &dyn Labeled;
        fn __zr_tmp_3(&mut self) -> &mut dyn Labeled;
        fn label(&self) -> String;
    }
    impl ::std::clone::Clone for ::std::boxed::Box<dyn Labeled> {
        fn clone(&self) -> Self { self.__zr_tmp_0() }
    }
    impl Labeled for ::std::boxed::Box<dyn Labeled> {
        fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Labeled> { Labeled::__zr_tmp_0(&**self) }
        fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
        fn __zr_tmp_2(&self) -> &dyn Labeled { &**self }
        fn __zr_tmp_3(&mut self) -> &mut dyn Labeled { &mut **self }
        fn label(&self) -> String { Labeled::label(&**self) }
    }

    pub(crate) trait Textual: 'static {
        fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Textual>;
        fn __zr_tmp_5(&self) -> Self where Self: Sized;
        fn __zr_tmp_6(&self) -> &dyn Textual;
        fn __zr_tmp_7(&mut self) -> &mut dyn Textual;
        fn __zr_contract_protocol(&self) -> String;
    }
    impl ::std::clone::Clone for ::std::boxed::Box<dyn Textual> {
        fn clone(&self) -> Self { self.__zr_tmp_4() }
    }
    impl Textual for ::std::boxed::Box<dyn Textual> {
        fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Textual> { Textual::__zr_tmp_4(&**self) }
        fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
        fn __zr_tmp_6(&self) -> &dyn Textual { &**self }
        fn __zr_tmp_7(&mut self) -> &mut dyn Textual { &mut **self }
        fn __zr_contract_protocol(&self) -> String { Textual::__zr_contract_protocol(&**self) }
    }

    impl Labeled for i32 {
        fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Labeled> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
        fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
        fn __zr_tmp_2(&self) -> &dyn Labeled { self }
        fn __zr_tmp_3(&mut self) -> &mut dyn Labeled { self }
        fn label(&self) -> String { crate::ops_ext::ZrExtensionDescribe2::describe(self) }
    }
}

mod model {

    #[derive(Clone, Copy)]
    pub(crate) struct Item {
        pub(crate) n: i32,
    }

    impl Item {
        pub(crate) fn __zr_string(&self) -> String {
            return format!("item:{}", self.n);
        }
    }

    impl crate::contracts::Labeled for Item {
        fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn crate::contracts::Labeled> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
        fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
        fn __zr_tmp_2(&self) -> &dyn crate::contracts::Labeled { self }
        fn __zr_tmp_3(&mut self) -> &mut dyn crate::contracts::Labeled { self }
        fn label(&self) -> String { crate::ops_ext::ZrExtensionDescribe::describe(self) }
    }

    impl crate::contracts::Textual for Item {
        fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn crate::contracts::Textual> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
        fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
        fn __zr_tmp_6(&self) -> &dyn crate::contracts::Textual { self }
        fn __zr_tmp_7(&mut self) -> &mut dyn crate::contracts::Textual { self }
        fn __zr_contract_protocol(&self) -> String { Item::__zr_string(self) }
    }

    impl ::std::fmt::Display for Item {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { write!(f, "{}", self.__zr_string()) }
    }
}

mod ops_ext {
    use crate::model::Item;

    pub(crate) trait ZrExtensionDescribe {
        fn describe(&self) -> String;
    }
    impl ZrExtensionDescribe for Item {
        fn describe(&self) -> String {
            return format!("extension:{}", self.n);
        }
    }

    pub(crate) trait ZrExtensionDescribe2 {
        fn describe(&self) -> String;
    }
    impl ZrExtensionDescribe2 for i32 {
        fn describe(&self) -> String {
            return format!("number:{}", (*self));
        }
    }
}
