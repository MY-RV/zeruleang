#![forbid(unsafe_code)]
// Generado por zer desde interfaces_self.zr. No editar.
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

pub(crate) trait Batch: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Batch>;
    fn __zr_tmp_1(&self) -> Self where Self: Sized;
    fn __zr_tmp_2(&self) -> &dyn Batch;
    fn __zr_tmp_3(&mut self) -> &mut dyn Batch;
    fn test(&self, xs: &[Self]) -> bool where Self: Sized;
    fn optional(&self, other: &Option<Self>) -> bool where Self: Sized;
    fn own(&self, other: Self) -> bool where Self: Sized;
    fn copies(&self) -> Vec<Self> where Self: Sized;
    fn __zr_self_result(&self) -> Vec<::std::boxed::Box<dyn Batch>>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Batch> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}

pub(crate) trait MaybeSmall: 'static {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn MaybeSmall>;
    fn __zr_tmp_5(&self) -> Self where Self: Sized;
    fn __zr_tmp_6(&self) -> &dyn MaybeSmall;
    fn __zr_tmp_7(&mut self) -> &mut dyn MaybeSmall;
    fn optional(&self, other: &Option<Self>) -> bool where Self: Sized;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn MaybeSmall> {
    fn clone(&self) -> Self { self.__zr_tmp_4() }
}

#[derive(Clone)]
struct Item {
    n: i32,
    name: String,
}

#[derive(Clone, Copy)]
struct Small {
    n: i32,
}

impl Item {
    fn test(&self, xs: &[Item]) -> bool {
        return ((xs).len()) == 1usize && (xs)[(0) as usize].n == self.n;
    }

    fn optional(&self, other: &Option<Item>) -> bool {
        let value: Option<Item> = (*other).clone();
        if !(value).is_some() {
            return false;
        }
        return (value).as_ref().unwrap().n == self.n;
    }

    fn own(&self, other: Item) -> bool {
        return other.n == self.n;
    }

    fn copies(&self) -> Vec<Item> {
        return vec![(*self).clone()];
    }
}

impl Small {
    fn optional(&self, other: Option<Small>) -> bool {
        let value: Option<Small> = other;
        if !(value).is_some() {
            return false;
        }
        return (value).as_ref().unwrap().n == self.n;
    }
}

impl Batch for Item {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Batch> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Batch { self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Batch { self }
    fn test(&self, xs: &[Self]) -> bool { Item::test(self, xs) }
    fn optional(&self, other: &Option<Self>) -> bool { Item::optional(self, other) }
    fn own(&self, other: Self) -> bool { Item::own(self, other) }
    fn copies(&self) -> Vec<Item> { Item::copies(self) }
    fn __zr_self_result(&self) -> Vec<::std::boxed::Box<dyn Batch>> { (Item::copies(self)).into_iter().map(|__zr_tmp_8| (::std::boxed::Box::new(__zr_tmp_8) as ::std::boxed::Box<dyn Batch>)).collect::<Vec<_>>() }
}

impl MaybeSmall for Small {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn MaybeSmall> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_6(&self) -> &dyn MaybeSmall { self }
    fn __zr_tmp_7(&mut self) -> &mut dyn MaybeSmall { self }
    fn optional(&self, other: &Option<Self>) -> bool { Small::optional(self, *other) }
}

fn staticBatch<__zr_tmp_9: Batch>(x: &__zr_tmp_9) -> bool {
    return Batch::test(x, &(vec![Batch::__zr_tmp_1(x)])) && Batch::test(x, &(vec![Batch::__zr_tmp_1(x)]));
}

fn staticOptional<__zr_tmp_10: Batch>(x: &__zr_tmp_10) -> bool {
    return Batch::optional(x, &Some(Batch::__zr_tmp_1(x))) && !Batch::optional(x, &None);
}

fn staticOwn<__zr_tmp_11: Batch>(x: &__zr_tmp_11) -> bool {
    return Batch::own(x, Batch::__zr_tmp_1(x)) && Batch::own(x, Batch::__zr_tmp_1(x));
}

fn staticCopies<__zr_tmp_12: Batch + ?Sized>(x: &__zr_tmp_12) -> Vec<::std::boxed::Box<dyn Batch>> {
    return Batch::__zr_self_result(x);
}

fn smallOptional<__zr_tmp_13: MaybeSmall>(x: &__zr_tmp_13) -> bool {
    return MaybeSmall::optional(x, &Some(MaybeSmall::__zr_tmp_5(x))) && !MaybeSmall::optional(x, &None);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let item: Item = Item { n: 7, name: String::from("kept") };
    println!("{}", staticBatch(&item));
    println!("{}", staticOptional(&item));
    println!("{}", staticOwn(&item));
    println!("{}", item.name);
    let copies: Vec<::std::boxed::Box<dyn Batch>> = staticCopies(&item);
    println!("{}", ((copies).len()));
    println!("{}", smallOptional(&(Small { n: 4 })));
}
