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
    fn __zr_tmp_1(&self) -> &dyn Batch;
    fn __zr_tmp_2(&mut self) -> &mut dyn Batch;
    fn test(&self, xs: &[Item]) -> bool;
    fn optional(&self, other: &Option<Item>) -> bool;
    fn own(&self, other: Item) -> bool;
    fn copies<'zr>(&'zr self) -> ::std::result::Result<&'zr [Item], Vec<Item>>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Batch> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Batch for ::std::boxed::Box<dyn Batch> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Batch> { Batch::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> &dyn Batch { &**self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Batch { &mut **self }
    fn test(&self, xs: &[Item]) -> bool { Batch::test(&**self, xs) }
    fn optional(&self, other: &Option<Item>) -> bool { Batch::optional(&**self, other) }
    fn own(&self, other: Item) -> bool { Batch::own(&**self, other) }
    fn copies<'zr>(&'zr self) -> ::std::result::Result<&'zr [Item], Vec<Item>> { Batch::copies(&**self) }
}

pub(crate) trait MaybeSmall: 'static {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn MaybeSmall>;
    fn __zr_tmp_4(&self) -> &dyn MaybeSmall;
    fn __zr_tmp_5(&mut self) -> &mut dyn MaybeSmall;
    fn optional(&self, other: &Option<Small>) -> bool;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn MaybeSmall> {
    fn clone(&self) -> Self { self.__zr_tmp_3() }
}
impl MaybeSmall for ::std::boxed::Box<dyn MaybeSmall> {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn MaybeSmall> { MaybeSmall::__zr_tmp_3(&**self) }
    fn __zr_tmp_4(&self) -> &dyn MaybeSmall { &**self }
    fn __zr_tmp_5(&mut self) -> &mut dyn MaybeSmall { &mut **self }
    fn optional(&self, other: &Option<Small>) -> bool { MaybeSmall::optional(&**self, other) }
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
    fn optional(&self, other: &Option<Small>) -> bool {
        let value: Option<Small> = (*other).clone();
        if !(value).is_some() {
            return false;
        }
        return (value).as_ref().unwrap().n == self.n;
    }
}

impl Batch for Item {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Batch> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Batch { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Batch { self }
    fn test(&self, xs: &[Item]) -> bool { Item::test(self, xs) }
    fn optional(&self, other: &Option<Item>) -> bool { Item::optional(self, other) }
    fn own(&self, other: Item) -> bool { Item::own(self, other) }
    fn copies<'zr>(&'zr self) -> ::std::result::Result<&'zr [Item], Vec<Item>> { ::std::result::Result::Err(Item::copies(self)) }
}

impl MaybeSmall for Small {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn MaybeSmall> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_4(&self) -> &dyn MaybeSmall { self }
    fn __zr_tmp_5(&mut self) -> &mut dyn MaybeSmall { self }
    fn optional(&self, other: &Option<Small>) -> bool { Small::optional(self, other) }
}

fn staticBatch<__zr_tmp_6: Batch + ?Sized>(x: &__zr_tmp_6, item: &Item) -> bool {
    return Batch::test(x, &(vec![(*item).clone()]));
}

fn staticOptional<__zr_tmp_7: Batch + ?Sized>(x: &__zr_tmp_7, item: &Option<Item>) -> bool {
    return Batch::optional(x, item) && !Batch::optional(x, &None);
}

fn staticOwn<__zr_tmp_8: Batch + ?Sized>(x: &__zr_tmp_8, item: Item) -> bool {
    return Batch::own(x, item);
}

fn staticCopies<'zr, __zr_tmp_9: Batch + ?Sized>(x: &'zr __zr_tmp_9) -> ::std::result::Result<&'zr [Item], Vec<Item>> {
    return Batch::copies(x);
}

fn smallOptional<__zr_tmp_10: MaybeSmall + ?Sized>(x: &__zr_tmp_10, other: &Option<Small>) -> bool {
    return MaybeSmall::optional(x, other) && !MaybeSmall::optional(x, &None);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let item: Item = Item { n: 7, name: String::from("kept") };
    println!("{}", staticBatch(&item, &item));
    println!("{}", staticOptional(&item, &(Some((*(&item)).clone()))));
    println!("{}", staticOwn(&item, item.clone()));
    println!("{}", item.name);
    let copies = staticCopies(&item);
    println!("{}", (((match &(copies) { Ok(__zr_view_11) => *__zr_view_11, Err(__zr_owned_12) => &**__zr_owned_12 })).len()));
    println!("{}", smallOptional(&(Small { n: 4 }), &Some(Small { n: 4 })));
}
