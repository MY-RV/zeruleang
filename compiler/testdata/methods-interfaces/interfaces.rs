#![forbid(unsafe_code)]
// Generado por zer desde interfaces.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

mod zr_rt {
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
}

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

pub(crate) trait Retryable: 'static {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Retryable>;
    fn __zr_tmp_4(&self) -> &dyn Retryable;
    fn __zr_tmp_5(&mut self) -> &mut dyn Retryable;
    fn retry(&self) -> bool;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Retryable> {
    fn clone(&self) -> Self { self.__zr_tmp_3() }
}
impl Retryable for ::std::boxed::Box<dyn Retryable> {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Retryable> { Retryable::__zr_tmp_3(&**self) }
    fn __zr_tmp_4(&self) -> &dyn Retryable { &**self }
    fn __zr_tmp_5(&mut self) -> &mut dyn Retryable { &mut **self }
    fn retry(&self) -> bool { Retryable::retry(&**self) }
}

pub(crate) trait Duplicate: 'static {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Duplicate>;
    fn __zr_tmp_7(&self) -> &dyn Duplicate;
    fn __zr_tmp_8(&mut self) -> &mut dyn Duplicate;
    fn duplicate<'zr>(&'zr self) -> ::std::result::Result<&'zr dyn Duplicate, ::std::boxed::Box<dyn Duplicate>>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Duplicate> {
    fn clone(&self) -> Self { self.__zr_tmp_6() }
}
impl Duplicate for ::std::boxed::Box<dyn Duplicate> {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Duplicate> { Duplicate::__zr_tmp_6(&**self) }
    fn __zr_tmp_7(&self) -> &dyn Duplicate { &**self }
    fn __zr_tmp_8(&mut self) -> &mut dyn Duplicate { &mut **self }
    fn duplicate<'zr>(&'zr self) -> ::std::result::Result<&'zr dyn Duplicate, ::std::boxed::Box<dyn Duplicate>> { Duplicate::duplicate(&**self) }
}

pub(crate) trait Cheaper: 'static {
    fn __zr_tmp_9(&self) -> ::std::boxed::Box<dyn Cheaper>;
    fn __zr_tmp_10(&self) -> &dyn Cheaper;
    fn __zr_tmp_11(&mut self) -> &mut dyn Cheaper;
    fn cheaperThan(&self, other: &Cost) -> bool;
    fn label<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Cheaper> {
    fn clone(&self) -> Self { self.__zr_tmp_9() }
}
impl Cheaper for ::std::boxed::Box<dyn Cheaper> {
    fn __zr_tmp_9(&self) -> ::std::boxed::Box<dyn Cheaper> { Cheaper::__zr_tmp_9(&**self) }
    fn __zr_tmp_10(&self) -> &dyn Cheaper { &**self }
    fn __zr_tmp_11(&mut self) -> &mut dyn Cheaper { &mut **self }
    fn cheaperThan(&self, other: &Cost) -> bool { Cheaper::cheaperThan(&**self, other) }
    fn label<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { Cheaper::label(&**self) }
}

#[derive(Clone, Copy)]
struct Item {
    value: i32,
}

#[derive(Clone)]
struct Job {
    name: String,
}

#[derive(Clone)]
struct User {
    name: String,
}

#[derive(Clone, Copy)]
struct Cost {
    amount: i32,
}

#[derive(Clone)]
struct Holder {
    item: ::std::boxed::Box<dyn Named>,
}

impl Item {
    fn duplicate(&self) -> ::std::boxed::Box<dyn Duplicate> {
        return ::std::boxed::Box::new(Item { value: self.value });
    }
}

impl Job {
    fn describe(&self) -> String {
        return self.name.clone();
    }

    fn retry(&self) -> bool {
        return true;
    }
}

impl User {
    fn describe(&self) -> String {
        return format!("user {}", self.name);
    }
}

impl Cost {
    fn cheaperThan(&self, other: &Cost) -> bool {
        return self.amount < other.amount;
    }

    fn label(&self) -> String {
        return String::from("cost");
    }
}

impl Named for Job {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Named { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Named { self }
    fn describe<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Err(Job::describe(self)) }
}

impl Named for User {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Named { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Named { self }
    fn describe<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Err(User::describe(self)) }
}

impl Retryable for Job {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Retryable> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_4(&self) -> &dyn Retryable { self }
    fn __zr_tmp_5(&mut self) -> &mut dyn Retryable { self }
    fn retry(&self) -> bool { Job::retry(self) }
}

impl Duplicate for Item {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Duplicate> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_7(&self) -> &dyn Duplicate { self }
    fn __zr_tmp_8(&mut self) -> &mut dyn Duplicate { self }
    fn duplicate<'zr>(&'zr self) -> ::std::result::Result<&'zr dyn Duplicate, ::std::boxed::Box<dyn Duplicate>> { ::std::result::Result::Err(Item::duplicate(self)) }
}

impl Cheaper for Cost {
    fn __zr_tmp_9(&self) -> ::std::boxed::Box<dyn Cheaper> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_10(&self) -> &dyn Cheaper { self }
    fn __zr_tmp_11(&mut self) -> &mut dyn Cheaper { self }
    fn cheaperThan(&self, other: &Cost) -> bool { Cost::cheaperThan(self, other) }
    fn label<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Err(Cost::label(self)) }
}

fn dup<'zr, __zr_tmp_12: Duplicate + ?Sized>(x: &'zr __zr_tmp_12) -> ::std::result::Result<&'zr dyn Duplicate, ::std::boxed::Box<dyn Duplicate>> {
    return Duplicate::duplicate(x);
}

fn costLabel<'zr, __zr_tmp_13: Cheaper + ?Sized>(x: &'zr __zr_tmp_13) -> ::std::result::Result<&'zr str, String> {
    return Cheaper::label(x);
}

fn show<'zr, __zr_tmp_14: Named + ?Sized>(x: &'zr __zr_tmp_14) -> ::std::result::Result<&'zr str, String> {
    return Named::describe(x);
}

fn forward<'zr, __zr_tmp_15: Named + ?Sized>(x: &'zr __zr_tmp_15) -> ::std::result::Result<&'zr str, String> {
    return show(x);
}

fn keep<'zr, __zr_tmp_16: Named + ?Sized>(x: &'zr __zr_tmp_16) -> &'zr dyn Named {
    return (x).__zr_tmp_1();
}

fn same<__zr_tmp_17: Cheaper + ?Sized>(x: &__zr_tmp_17, other: &Cost) -> bool {
    return Cheaper::cheaperThan(x, other);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let j: Job = Job { name: String::from("build") };
    let u: User = User { name: String::from("Ada") };
    println!("{}", (match &(show(&j)) { Ok(__zr_view_18) => *__zr_view_18, Err(__zr_owned_19) => &**__zr_owned_19 }));
    println!("{}", (match &(forward(&u)) { Ok(__zr_view_20) => *__zr_view_20, Err(__zr_owned_21) => &**__zr_owned_21 }));
    let r: ::std::boxed::Box<dyn Retryable> = ::std::boxed::Box::new(Job { name: String::from("retry") });
    println!("{}", Retryable::retry(::std::convert::AsRef::<dyn Retryable>::as_ref(&r)));
    let things: Vec<::std::boxed::Box<dyn Named>> = vec![::std::boxed::Box::new(Job { name: String::from("one") }), ::std::boxed::Box::new(User { name: String::from("two") })];
    for thing in (&(things)).iter() {
        println!("{}", (match &(Named::describe(::std::convert::AsRef::<dyn Named>::as_ref(thing))) { Ok(__zr_view_22) => *__zr_view_22, Err(__zr_owned_23) => &**__zr_owned_23 }));
    }
    println!("{}", (match &(show(::std::convert::AsRef::<dyn Named>::as_ref(&((things)[(0) as usize])))) { Ok(__zr_view_24) => *__zr_view_24, Err(__zr_owned_25) => &**__zr_owned_25 }));
    let h: Holder = Holder { item: ::std::boxed::Box::new(User { name: String::from("field") }) };
    let copy: Holder = h.clone();
    println!("{}", (match &(Named::describe(::std::convert::AsRef::<dyn Named>::as_ref(&(copy.item)))) { Ok(__zr_view_26) => *__zr_view_26, Err(__zr_owned_27) => &**__zr_owned_27 }));
    let owned = (keep(&j)).__zr_tmp_1();
    println!("{}", (match &(Named::describe(owned)) { Ok(__zr_view_28) => *__zr_view_28, Err(__zr_owned_29) => &**__zr_owned_29 }));
    println!("{}", same(&(Cost { amount: 3 }), &(Cost { amount: 3 })));
    let d: ::std::boxed::Box<dyn Duplicate> = (match dup(&(Item { value: 7 })) { Ok(__zr_view_30) => (__zr_view_30).__zr_tmp_6(), Err(__zr_owned_31) => __zr_owned_31 });
    let costs: Vec<::std::boxed::Box<dyn Cheaper>> = vec![::std::boxed::Box::new(Cost { amount: 4 })];
    println!("{}", (match &(Cheaper::label(::std::convert::AsRef::<dyn Cheaper>::as_ref(&((costs)[(0) as usize])))) { Ok(__zr_view_32) => *__zr_view_32, Err(__zr_owned_33) => &**__zr_owned_33 }));
    println!("{}", (match &(costLabel(::std::convert::AsRef::<dyn Cheaper>::as_ref(&((costs)[(0) as usize])))) { Ok(__zr_view_34) => *__zr_view_34, Err(__zr_owned_35) => &**__zr_owned_35 }));
}
