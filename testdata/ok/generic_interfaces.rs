#![forbid(unsafe_code)]
// Generado por zer desde generic_interfaces.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

pub(crate) trait Named: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named>;
    fn __zr_tmp_1(&self) -> Self where Self: Sized;
    fn __zr_tmp_2(&self) -> &dyn Named;
    fn __zr_tmp_3(&mut self) -> &mut dyn Named;
    fn describe(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Named> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Named for ::std::boxed::Box<dyn Named> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { Named::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Named { &**self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Named { &mut **self }
    fn describe(&self) -> String { Named::describe(&**self) }
}

pub(crate) trait Ready: 'static {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Ready>;
    fn __zr_tmp_5(&self) -> Self where Self: Sized;
    fn __zr_tmp_6(&self) -> &dyn Ready;
    fn __zr_tmp_7(&mut self) -> &mut dyn Ready;
    fn ready(&self) -> bool;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Ready> {
    fn clone(&self) -> Self { self.__zr_tmp_4() }
}
impl Ready for ::std::boxed::Box<dyn Ready> {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Ready> { Ready::__zr_tmp_4(&**self) }
    fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_6(&self) -> &dyn Ready { &**self }
    fn __zr_tmp_7(&mut self) -> &mut dyn Ready { &mut **self }
    fn ready(&self) -> bool { Ready::ready(&**self) }
}

pub(crate) trait Ordered: 'static {
    fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn Ordered>;
    fn __zr_tmp_9(&self) -> Self where Self: Sized;
    fn __zr_tmp_10(&self) -> &dyn Ordered;
    fn __zr_tmp_11(&mut self) -> &mut dyn Ordered;
    fn gt(&self, other: &Self) -> bool where Self: Sized;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Ordered> {
    fn clone(&self) -> Self { self.__zr_tmp_8() }
}

pub(crate) trait Textual: 'static {
    fn __zr_tmp_12(&self) -> ::std::boxed::Box<dyn Textual>;
    fn __zr_tmp_13(&self) -> Self where Self: Sized;
    fn __zr_tmp_14(&self) -> &dyn Textual;
    fn __zr_tmp_15(&mut self) -> &mut dyn Textual;
    fn __zr_contract_protocol(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Textual> {
    fn clone(&self) -> Self { self.__zr_tmp_12() }
}
impl Textual for ::std::boxed::Box<dyn Textual> {
    fn __zr_tmp_12(&self) -> ::std::boxed::Box<dyn Textual> { Textual::__zr_tmp_12(&**self) }
    fn __zr_tmp_13(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_14(&self) -> &dyn Textual { &**self }
    fn __zr_tmp_15(&mut self) -> &mut dyn Textual { &mut **self }
    fn __zr_contract_protocol(&self) -> String { Textual::__zr_contract_protocol(&**self) }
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
struct Box<T: ::std::clone::Clone + 'static + Named> {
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
    fn gt(&self, other: &Score) -> bool {
        return self.n > other.n;
    }

    fn __zr_string(&self) -> String {
        return format!("score:{}", self.n);
    }
}

impl<T: ::std::clone::Clone + 'static + Named> Box<T> {
    fn describe(&self) -> String {
        return Named::describe(&(self.item));
    }
}

impl Named for Job {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Named { self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Named { self }
    fn describe(&self) -> String { Job::describe(self) }
}

impl<T: ::std::clone::Clone + 'static + Named> Named for Box<T> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Named { self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Named { self }
    fn describe(&self) -> String { <Box<T>>::describe(self) }
}

impl Ready for Job {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Ready> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_6(&self) -> &dyn Ready { self }
    fn __zr_tmp_7(&mut self) -> &mut dyn Ready { self }
    fn ready(&self) -> bool { Job::ready(self) }
}

impl Ordered for Score {
    fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn Ordered> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_9(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_10(&self) -> &dyn Ordered { self }
    fn __zr_tmp_11(&mut self) -> &mut dyn Ordered { self }
    fn gt(&self, other: &Self) -> bool { Score::gt(self, other) }
}

impl Textual for Score {
    fn __zr_tmp_12(&self) -> ::std::boxed::Box<dyn Textual> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_13(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_14(&self) -> &dyn Textual { self }
    fn __zr_tmp_15(&mut self) -> &mut dyn Textual { self }
    fn __zr_contract_protocol(&self) -> String { Score::__zr_string(self) }
}

impl ::std::fmt::Display for Score {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { write!(f, "{}", self.__zr_string()) }
}

fn describeAll<T: ::std::clone::Clone + 'static + Named>(xs: &[T]) {
    for x in (xs).iter() {
        println!("{}", Named::describe(x));
    }
}

fn forward<T: ::std::clone::Clone + 'static + Named>(x: &T) -> String {
    return Named::describe(x);
}

fn ready<T: ::std::clone::Clone + 'static + Ready>(x: &T) -> bool {
    return Ready::ready(x);
}

fn max<T: ::std::clone::Clone + 'static + Ordered>(a: &T, b: &T) -> T {
    return if Ordered::gt(a, b) { (*a).clone() } else { (*b).clone() };
}

fn render<T: ::std::clone::Clone + 'static + Textual>(x: &T) -> String {
    return format!("{}", Textual::__zr_contract_protocol(x));
}

fn main() {
    let j: Job = Job { name: String::from("one") };
    describeAll::<Job>(&(vec![j.clone(), Job { name: String::from("two") }]));
    let b: Box<Job> = Box::<Job> { item: Job { name: String::from("boxed") } };
    println!("{}", forward::<Box<Job>>(&(b)));
    let erased: ::std::boxed::Box<dyn Named> = ::std::boxed::Box::new(Box::<Job> { item: Job { name: String::from("erased") } });
    println!("{}", Named::describe(::std::convert::AsRef::<dyn Named>::as_ref(&erased)));
    println!("{}", forward::<::std::boxed::Box<dyn Named>>(&(erased)));
    let things: Vec<::std::boxed::Box<dyn Named>> = vec![::std::boxed::Box::new(Job { name: String::from("mixed-one") }), ::std::boxed::Box::new(Box::<Job> { item: Job { name: String::from("mixed-box") } })];
    describeAll::<::std::boxed::Box<dyn Named>>(&(things));
    println!("{}", ready::<Job>(&(j)));
    let s: Score = max::<Score>(&(Score { n: 2 }), &(Score { n: 7 }));
    println!("{}", render::<Score>(&(s)));
    let printable: ::std::boxed::Box<dyn Textual> = ::std::boxed::Box::new(Score { n: 8 });
    println!("{}", Textual::__zr_contract_protocol(::std::convert::AsRef::<dyn Textual>::as_ref(&printable)));
    let maybe: Option<::std::boxed::Box<dyn Textual>> = Some(::std::boxed::Box::new(Score { n: 9 }));
    println!("{}", (&maybe).as_ref().map(|__zr_tmp_16| Textual::__zr_contract_protocol(::std::convert::AsRef::<dyn Textual>::as_ref(__zr_tmp_16))).unwrap_or_else(|| String::from("nil")));
}
