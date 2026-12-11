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

pub(crate) trait Retryable: 'static {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Retryable>;
    fn __zr_tmp_5(&self) -> Self where Self: Sized;
    fn __zr_tmp_6(&self) -> &dyn Retryable;
    fn __zr_tmp_7(&mut self) -> &mut dyn Retryable;
    fn retry(&self) -> bool;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Retryable> {
    fn clone(&self) -> Self { self.__zr_tmp_4() }
}
impl Retryable for ::std::boxed::Box<dyn Retryable> {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Retryable> { Retryable::__zr_tmp_4(&**self) }
    fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_6(&self) -> &dyn Retryable { &**self }
    fn __zr_tmp_7(&mut self) -> &mut dyn Retryable { &mut **self }
    fn retry(&self) -> bool { Retryable::retry(&**self) }
}

pub(crate) trait Duplicate: 'static {
    fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn Duplicate>;
    fn __zr_tmp_9(&self) -> Self where Self: Sized;
    fn __zr_tmp_10(&self) -> &dyn Duplicate;
    fn __zr_tmp_11(&mut self) -> &mut dyn Duplicate;
    fn duplicate(&self) -> Self where Self: Sized;
    fn __zr_self_result(&self) -> ::std::boxed::Box<dyn Duplicate>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Duplicate> {
    fn clone(&self) -> Self { self.__zr_tmp_8() }
}

pub(crate) trait Cheaper: 'static {
    fn __zr_tmp_12(&self) -> ::std::boxed::Box<dyn Cheaper>;
    fn __zr_tmp_13(&self) -> Self where Self: Sized;
    fn __zr_tmp_14(&self) -> &dyn Cheaper;
    fn __zr_tmp_15(&mut self) -> &mut dyn Cheaper;
    fn cheaperThan(&self, other: &Self) -> bool where Self: Sized;
    fn label(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Cheaper> {
    fn clone(&self) -> Self { self.__zr_tmp_12() }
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
    fn duplicate(&self) -> Item {
        return Item { value: self.value };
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
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Named { self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Named { self }
    fn describe(&self) -> String { Job::describe(self) }
}

impl Named for User {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Named { self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Named { self }
    fn describe(&self) -> String { User::describe(self) }
}

impl Retryable for Job {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Retryable> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_6(&self) -> &dyn Retryable { self }
    fn __zr_tmp_7(&mut self) -> &mut dyn Retryable { self }
    fn retry(&self) -> bool { Job::retry(self) }
}

impl Duplicate for Item {
    fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn Duplicate> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_9(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_10(&self) -> &dyn Duplicate { self }
    fn __zr_tmp_11(&mut self) -> &mut dyn Duplicate { self }
    fn duplicate(&self) -> Item { Item::duplicate(self) }
    fn __zr_self_result(&self) -> ::std::boxed::Box<dyn Duplicate> { (::std::boxed::Box::new(Item::duplicate(self)) as ::std::boxed::Box<dyn Duplicate>) }
}

impl Cheaper for Cost {
    fn __zr_tmp_12(&self) -> ::std::boxed::Box<dyn Cheaper> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_13(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_14(&self) -> &dyn Cheaper { self }
    fn __zr_tmp_15(&mut self) -> &mut dyn Cheaper { self }
    fn cheaperThan(&self, other: &Self) -> bool { Cost::cheaperThan(self, other) }
    fn label(&self) -> String { Cost::label(self) }
}

fn dup<__zr_tmp_16: Duplicate + ?Sized>(x: &__zr_tmp_16) -> ::std::boxed::Box<dyn Duplicate> {
    return Duplicate::__zr_self_result(x);
}

fn costLabel<__zr_tmp_17: Cheaper + ?Sized>(x: &__zr_tmp_17) -> String {
    return Cheaper::label(x);
}

fn show<__zr_tmp_18: Named + ?Sized>(x: &__zr_tmp_18) -> String {
    return Named::describe(x);
}

fn forward<__zr_tmp_19: Named + ?Sized>(x: &__zr_tmp_19) -> String {
    return show(x);
}

fn keep<__zr_tmp_20: Named + ?Sized>(x: &__zr_tmp_20) -> ::std::boxed::Box<dyn Named> {
    return x.__zr_tmp_0();
}

fn same<__zr_tmp_21: Cheaper>(x: &__zr_tmp_21) -> bool {
    return Cheaper::cheaperThan(x, x);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let j: Job = Job { name: String::from("build") };
    let u: User = User { name: String::from("Ada") };
    println!("{}", show(&j));
    println!("{}", forward(&u));
    let r: ::std::boxed::Box<dyn Retryable> = ::std::boxed::Box::new(Job { name: String::from("retry") });
    println!("{}", Retryable::retry(::std::convert::AsRef::<dyn Retryable>::as_ref(&r)));
    let things: Vec<::std::boxed::Box<dyn Named>> = vec![::std::boxed::Box::new(Job { name: String::from("one") }), ::std::boxed::Box::new(User { name: String::from("two") })];
    for thing in (&(things)).iter() {
        println!("{}", Named::describe(::std::convert::AsRef::<dyn Named>::as_ref(thing)));
    }
    println!("{}", show(::std::convert::AsRef::<dyn Named>::as_ref(&((things)[(0) as usize]))));
    let h: Holder = Holder { item: ::std::boxed::Box::new(User { name: String::from("field") }) };
    let copy: Holder = h.clone();
    println!("{}", Named::describe(::std::convert::AsRef::<dyn Named>::as_ref(&(copy.item))));
    let owned: ::std::boxed::Box<dyn Named> = keep(&j);
    println!("{}", Named::describe(::std::convert::AsRef::<dyn Named>::as_ref(&owned)));
    println!("{}", same(&(Cost { amount: 3 })));
    let d: ::std::boxed::Box<dyn Duplicate> = dup(&(Item { value: 7 }));
    let costs: Vec<::std::boxed::Box<dyn Cheaper>> = vec![::std::boxed::Box::new(Cost { amount: 4 })];
    println!("{}", Cheaper::label(::std::convert::AsRef::<dyn Cheaper>::as_ref(&((costs)[(0) as usize]))));
    println!("{}", costLabel(::std::convert::AsRef::<dyn Cheaper>::as_ref(&((costs)[(0) as usize]))));
}
