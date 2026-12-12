#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]
use crate::contracts::Textual;
use crate::model::Item;

fn describeText<'zr, T: ::std::clone::Clone + 'static + Textual>(x: &'zr T) -> ::std::result::Result<&'zr str, String> {
    return Textual::__zr_contract_protocol(x);
}

fn main() {
    let item: Item = Item { n: 3 };
    println!("{}", crate::ops_ext::ZrExtensionDescribe::describe(&(item)));
    println!("{}", crate::ops_ext::ZrExtensionDescribe2::describe(&(4)));
    println!("{}", (match &(describeText::<Item>(&(item))) { Ok(__zr_view_0) => *__zr_view_0, Err(__zr_owned_1) => &**__zr_owned_1 }));
}

mod contracts {

    pub(crate) trait Labeled: 'static {
        fn __zr_tmp_2(&self) -> ::std::boxed::Box<dyn Labeled>;
        fn __zr_tmp_3(&self) -> &dyn Labeled;
        fn __zr_tmp_4(&mut self) -> &mut dyn Labeled;
        fn label<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String>;
    }
    impl ::std::clone::Clone for ::std::boxed::Box<dyn Labeled> {
        fn clone(&self) -> Self { self.__zr_tmp_2() }
    }
    impl Labeled for ::std::boxed::Box<dyn Labeled> {
        fn __zr_tmp_2(&self) -> ::std::boxed::Box<dyn Labeled> { Labeled::__zr_tmp_2(&**self) }
        fn __zr_tmp_3(&self) -> &dyn Labeled { &**self }
        fn __zr_tmp_4(&mut self) -> &mut dyn Labeled { &mut **self }
        fn label<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { Labeled::label(&**self) }
    }

    pub(crate) trait Textual: 'static {
        fn __zr_tmp_5(&self) -> ::std::boxed::Box<dyn Textual>;
        fn __zr_tmp_6(&self) -> &dyn Textual;
        fn __zr_tmp_7(&mut self) -> &mut dyn Textual;
        fn __zr_contract_protocol<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String>;
    }
    impl ::std::clone::Clone for ::std::boxed::Box<dyn Textual> {
        fn clone(&self) -> Self { self.__zr_tmp_5() }
    }
    impl Textual for ::std::boxed::Box<dyn Textual> {
        fn __zr_tmp_5(&self) -> ::std::boxed::Box<dyn Textual> { Textual::__zr_tmp_5(&**self) }
        fn __zr_tmp_6(&self) -> &dyn Textual { &**self }
        fn __zr_tmp_7(&mut self) -> &mut dyn Textual { &mut **self }
        fn __zr_contract_protocol<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { Textual::__zr_contract_protocol(&**self) }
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

    impl crate::contracts::Textual for Item {
        fn __zr_tmp_5(&self) -> ::std::boxed::Box<dyn crate::contracts::Textual> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
        fn __zr_tmp_6(&self) -> &dyn crate::contracts::Textual { self }
        fn __zr_tmp_7(&mut self) -> &mut dyn crate::contracts::Textual { self }
        fn __zr_contract_protocol<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Err(Item::__zr_string(self)) }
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
