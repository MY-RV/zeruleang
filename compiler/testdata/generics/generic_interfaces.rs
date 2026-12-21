#![forbid(unsafe_code)]
// Generado por zer desde generic_interfaces.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

pub(crate) trait Named: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named>;
    fn __zr_tmp_1(&self) -> &dyn Named;
    fn __zr_tmp_2(&mut self) -> &mut dyn Named;
    fn describe<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Named> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Named for ::std::boxed::Box<dyn Named> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { Named::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> &dyn Named { &**self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Named { &mut **self }
    fn describe<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { Named::describe(&**self) }
}

pub(crate) trait Ready: 'static {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Ready>;
    fn __zr_tmp_4(&self) -> &dyn Ready;
    fn __zr_tmp_5(&mut self) -> &mut dyn Ready;
    fn ready(&self) -> bool;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Ready> {
    fn clone(&self) -> Self { self.__zr_tmp_3() }
}
impl Ready for ::std::boxed::Box<dyn Ready> {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Ready> { Ready::__zr_tmp_3(&**self) }
    fn __zr_tmp_4(&self) -> &dyn Ready { &**self }
    fn __zr_tmp_5(&mut self) -> &mut dyn Ready { &mut **self }
    fn ready(&self) -> bool { Ready::ready(&**self) }
}

pub(crate) trait Ranked: 'static {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Ranked>;
    fn __zr_tmp_7(&self) -> &dyn Ranked;
    fn __zr_tmp_8(&mut self) -> &mut dyn Ranked;
    fn gt(&self, other: i32) -> bool;
    fn rank(&self) -> i32;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Ranked> {
    fn clone(&self) -> Self { self.__zr_tmp_6() }
}
impl Ranked for ::std::boxed::Box<dyn Ranked> {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Ranked> { Ranked::__zr_tmp_6(&**self) }
    fn __zr_tmp_7(&self) -> &dyn Ranked { &**self }
    fn __zr_tmp_8(&mut self) -> &mut dyn Ranked { &mut **self }
    fn gt(&self, other: i32) -> bool { Ranked::gt(&**self, other) }
    fn rank(&self) -> i32 { Ranked::rank(&**self) }
}

pub(crate) trait Textual: 'static {
    fn __zr_tmp_9(&self) -> ::std::boxed::Box<dyn Textual>;
    fn __zr_tmp_10(&self) -> &dyn Textual;
    fn __zr_tmp_11(&mut self) -> &mut dyn Textual;
    fn __zr_contract_protocol<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Textual> {
    fn clone(&self) -> Self { self.__zr_tmp_9() }
}
impl Textual for ::std::boxed::Box<dyn Textual> {
    fn __zr_tmp_9(&self) -> ::std::boxed::Box<dyn Textual> { Textual::__zr_tmp_9(&**self) }
    fn __zr_tmp_10(&self) -> &dyn Textual { &**self }
    fn __zr_tmp_11(&mut self) -> &mut dyn Textual { &mut **self }
    fn __zr_contract_protocol<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { Textual::__zr_contract_protocol(&**self) }
}

#[derive(Clone)]
struct Job {
    name: String,
}

#[derive(Clone, Copy)]
struct Score {
    n: i32,
}

#[derive(Clone, Copy)]
struct Caja<T: ::std::clone::Clone + 'static + Named> {
    item: T,
}

impl Job {
    fn describe(&self) -> String {
        return self.name.clone();
    }

    fn ready(&self) -> bool {
        return true;
    }
}

impl Score {
    fn gt(&self, other: i32) -> bool {
        return self.n > other;
    }

    fn rank(&self) -> i32 {
        return self.n;
    }

    fn __zr_string(&self) -> String {
        return format!("score:{}", self.n);
    }
}

impl<T: ::std::clone::Clone + 'static + Named> Caja<T> {
    fn describe<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> {
        return Named::describe(&(self.item));
    }
}

impl Named for Job {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Named { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Named { self }
    fn describe<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Err(Job::describe(self)) }
}

impl<T: ::std::clone::Clone + 'static + Named> Named for Caja<T> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Named { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Named { self }
    fn describe<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { <Caja<T>>::describe(self) }
}

impl Ready for Job {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Ready> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_4(&self) -> &dyn Ready { self }
    fn __zr_tmp_5(&mut self) -> &mut dyn Ready { self }
    fn ready(&self) -> bool { Job::ready(self) }
}

impl Ranked for Score {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Ranked> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_7(&self) -> &dyn Ranked { self }
    fn __zr_tmp_8(&mut self) -> &mut dyn Ranked { self }
    fn gt(&self, other: i32) -> bool { Score::gt(self, other) }
    fn rank(&self) -> i32 { Score::rank(self) }
}

impl Textual for Score {
    fn __zr_tmp_9(&self) -> ::std::boxed::Box<dyn Textual> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_10(&self) -> &dyn Textual { self }
    fn __zr_tmp_11(&mut self) -> &mut dyn Textual { self }
    fn __zr_contract_protocol<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Err(Score::__zr_string(self)) }
}

impl ::std::fmt::Display for Score {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { write!(f, "{}", self.__zr_string()) }
}

fn describeAll<T: ::std::clone::Clone + 'static + Named>(xs: &[T]) {
    for x in (xs).iter() {
        println!("{}", (match &(Named::describe(x)) { Ok(__zr_view_12) => *__zr_view_12, Err(__zr_owned_13) => &**__zr_owned_13 }));
    }
}

fn forward<'zr, T: ::std::clone::Clone + 'static + Named>(x: &'zr T) -> ::std::result::Result<&'zr str, String> {
    return Named::describe(x);
}

fn ready<T: ::std::clone::Clone + 'static + Ready>(x: &T) -> bool {
    return Ready::ready(x);
}

fn max<'zr, T: ::std::clone::Clone + 'static + Ranked>(a: &'zr T, b: &'zr T) -> &'zr T {
    return if Ranked::gt(a, Ranked::rank(b)) { a } else { b };
}

fn render<T: ::std::clone::Clone + 'static + Textual>(x: &T) -> String {
    return format!("{}", (match &(Textual::__zr_contract_protocol(x)) { Ok(__zr_view_14) => *__zr_view_14, Err(__zr_owned_15) => &**__zr_owned_15 }));
}

fn main() {
    let j: Job = Job { name: String::from("one") };
    describeAll::<Job>(&(vec![j.clone(), Job { name: String::from("two") }]));
    let b: Caja<Job> = Caja::<Job> { item: Job { name: String::from("boxed") } };
    println!("{}", (match &(forward::<Caja<Job>>(&(b))) { Ok(__zr_view_16) => *__zr_view_16, Err(__zr_owned_17) => &**__zr_owned_17 }));
    let erased: ::std::boxed::Box<dyn Named> = ::std::boxed::Box::new(Caja::<Job> { item: Job { name: String::from("erased") } });
    println!("{}", (match &(Named::describe(::std::convert::AsRef::<dyn Named>::as_ref(&erased))) { Ok(__zr_view_18) => *__zr_view_18, Err(__zr_owned_19) => &**__zr_owned_19 }));
    println!("{}", (match &(forward::<::std::boxed::Box<dyn Named>>(&(erased))) { Ok(__zr_view_20) => *__zr_view_20, Err(__zr_owned_21) => &**__zr_owned_21 }));
    let things: Vec<::std::boxed::Box<dyn Named>> = vec![::std::boxed::Box::new(Job { name: String::from("mixed-one") }), ::std::boxed::Box::new(Caja::<Job> { item: Job { name: String::from("mixed-box") } })];
    describeAll::<::std::boxed::Box<dyn Named>>(&(things));
    println!("{}", ready::<Job>(&(j)));
    let s: Score = max::<Score>(&(Score { n: 2 }), &(Score { n: 7 })).clone();
    println!("{}", render::<Score>(&(s)));
    let printable: ::std::boxed::Box<dyn Textual> = ::std::boxed::Box::new(Score { n: 8 });
    println!("{}", (match &(Textual::__zr_contract_protocol(::std::convert::AsRef::<dyn Textual>::as_ref(&printable))) { Ok(__zr_view_22) => *__zr_view_22, Err(__zr_owned_23) => &**__zr_owned_23 }));
    let maybe: Option<::std::boxed::Box<dyn Textual>> = Some(::std::boxed::Box::new(Score { n: 9 }));
    println!("{}", (&maybe).as_ref().map(|__zr_tmp_24| (match Textual::__zr_contract_protocol(::std::convert::AsRef::<dyn Textual>::as_ref(__zr_tmp_24)) { Ok(__zr_view_25) => (__zr_view_25).to_owned(), Err(__zr_owned_26) => __zr_owned_26 })).unwrap_or_else(|| String::from("nil")));
}
