#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]
use crate::models::Named as N;
use crate::models::Ready as R;
use crate::models::Item as I;
use crate::models::Other;
use crate::models::show;
use crate::models::make;
use crate::facade::run;

#[derive(Clone)]
struct Holder {
    value: ::std::boxed::Box<dyn N>,
}

fn name(i: &crate::models::__zr_union_1) -> String {
    return ('__zr_blk_0: {
    match i {
        crate::models::__zr_union_1::Case0(i) => {
            break '__zr_blk_0 i.name.clone();
        },
        crate::models::__zr_union_1::Case1(i) => {
            break '__zr_blk_0 String::from("other");
        },
    }
});
}

fn main() {
    let i: I = I { name: String::from("one") };
    println!("{}", (match &(show(&i)) { Ok(__zr_view_1) => *__zr_view_1, Err(__zr_owned_2) => &**__zr_owned_2 }));
    let xs: Vec<::std::boxed::Box<dyn N>> = vec![::std::boxed::Box::new(I { name: String::from("two") }), ::std::boxed::Box::new(Other { code: 2 })];
    '__zr_blk_3: for x in (&(xs)).iter() {
        println!("{}", (match &(show(::std::convert::AsRef::<dyn N>::as_ref(x))) { Ok(__zr_view_4) => *__zr_view_4, Err(__zr_owned_5) => &**__zr_owned_5 }));
    }
    let h: Holder = Holder { value: make() };
    println!("{}", (match &(N::describe(::std::convert::AsRef::<dyn N>::as_ref(&(h.value)))) { Ok(__zr_view_6) => *__zr_view_6, Err(__zr_owned_7) => &**__zr_owned_7 }));
    println!("{}", name(&(crate::models::__zr_union_1::Case0((*(&i)).clone()))));
    let r: ::std::boxed::Box<dyn R> = ::std::boxed::Box::new(I { name: String::from("ready") });
    println!("{}", R::ready(::std::convert::AsRef::<dyn R>::as_ref(&r)));
    println!("{}", run());
}

mod models {

    #[derive(Clone)]
    pub(crate) enum __zr_union_1 {
        Case0(Item),
        Case1(Other),
    }

    pub(crate) trait Named: 'static {
        fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn Named>;
        fn __zr_tmp_9(&self) -> &dyn Named;
        fn __zr_tmp_10(&mut self) -> &mut dyn Named;
        fn describe<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String>;
    }
    impl ::std::clone::Clone for ::std::boxed::Box<dyn Named> {
        fn clone(&self) -> Self { self.__zr_tmp_8() }
    }
    impl Named for ::std::boxed::Box<dyn Named> {
        fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn Named> { Named::__zr_tmp_8(&**self) }
        fn __zr_tmp_9(&self) -> &dyn Named { &**self }
        fn __zr_tmp_10(&mut self) -> &mut dyn Named { &mut **self }
        fn describe<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { Named::describe(&**self) }
    }

    pub(crate) trait Ready: 'static {
        fn __zr_tmp_11(&self) -> ::std::boxed::Box<dyn Ready>;
        fn __zr_tmp_12(&self) -> &dyn Ready;
        fn __zr_tmp_13(&mut self) -> &mut dyn Ready;
        fn ready(&self) -> bool;
    }
    impl ::std::clone::Clone for ::std::boxed::Box<dyn Ready> {
        fn clone(&self) -> Self { self.__zr_tmp_11() }
    }
    impl Ready for ::std::boxed::Box<dyn Ready> {
        fn __zr_tmp_11(&self) -> ::std::boxed::Box<dyn Ready> { Ready::__zr_tmp_11(&**self) }
        fn __zr_tmp_12(&self) -> &dyn Ready { &**self }
        fn __zr_tmp_13(&mut self) -> &mut dyn Ready { &mut **self }
        fn ready(&self) -> bool { Ready::ready(&**self) }
    }

    #[derive(Clone)]
    pub(crate) struct Item {
        pub(crate) name: String,
    }

    #[derive(Clone, Copy)]
    pub(crate) struct Other {
        pub(crate) code: i32,
    }

    impl Item {
        pub(crate) fn describe(&self) -> String {
            return self.name.clone();
        }

        fn ready(&self) -> bool {
            return true;
        }
    }

    impl Other {
        pub(crate) fn describe(&self) -> String {
            return String::from("other");
        }
    }

    impl Named for Item {
        fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
        fn __zr_tmp_9(&self) -> &dyn Named { self }
        fn __zr_tmp_10(&mut self) -> &mut dyn Named { self }
        fn describe<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Err(Item::describe(self)) }
    }

    impl Named for Other {
        fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
        fn __zr_tmp_9(&self) -> &dyn Named { self }
        fn __zr_tmp_10(&mut self) -> &mut dyn Named { self }
        fn describe<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Err(Other::describe(self)) }
    }

    impl Ready for Item {
        fn __zr_tmp_11(&self) -> ::std::boxed::Box<dyn Ready> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
        fn __zr_tmp_12(&self) -> &dyn Ready { self }
        fn __zr_tmp_13(&mut self) -> &mut dyn Ready { self }
        fn ready(&self) -> bool { Item::ready(self) }
    }

    impl crate::facade::Local for Item {
        fn __zr_tmp_14(&self) -> ::std::boxed::Box<dyn crate::facade::Local> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
        fn __zr_tmp_15(&self) -> &dyn crate::facade::Local { self }
        fn __zr_tmp_16(&mut self) -> &mut dyn crate::facade::Local { self }
        fn describe<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Err(Item::describe(self)) }
    }

    pub(crate) fn show<'zr, __zr_tmp_17: Named + ?Sized>(x: &'zr __zr_tmp_17) -> ::std::result::Result<&'zr str, String> {
        return Named::describe(x);
    }

    pub(crate) fn make() -> ::std::boxed::Box<dyn Named> {
        return ::std::boxed::Box::new(Item { name: String::from("made") });
    }
}

mod facade {
    use crate::models::Item;

    pub(crate) trait Local: 'static {
        fn __zr_tmp_14(&self) -> ::std::boxed::Box<dyn Local>;
        fn __zr_tmp_15(&self) -> &dyn Local;
        fn __zr_tmp_16(&mut self) -> &mut dyn Local;
        fn describe<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String>;
    }
    impl ::std::clone::Clone for ::std::boxed::Box<dyn Local> {
        fn clone(&self) -> Self { self.__zr_tmp_14() }
    }
    impl Local for ::std::boxed::Box<dyn Local> {
        fn __zr_tmp_14(&self) -> ::std::boxed::Box<dyn Local> { Local::__zr_tmp_14(&**self) }
        fn __zr_tmp_15(&self) -> &dyn Local { &**self }
        fn __zr_tmp_16(&mut self) -> &mut dyn Local { &mut **self }
        fn describe<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { Local::describe(&**self) }
    }

    fn apply<'zr, __zr_tmp_18: Local + ?Sized>(x: &'zr __zr_tmp_18) -> ::std::result::Result<&'zr str, String> {
        return Local::describe(x);
    }

    pub(crate) fn run() -> String {
        return (match apply(&(Item { name: String::from("local") })) { Ok(__zr_view_19) => (__zr_view_19).to_owned(), Err(__zr_owned_20) => __zr_owned_20 });
    }
}
