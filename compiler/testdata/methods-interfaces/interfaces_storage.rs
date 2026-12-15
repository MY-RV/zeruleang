#![forbid(unsafe_code)]
// Generado por zer desde interfaces_storage.zr. No editar.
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
    fn name<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Named> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Named for ::std::boxed::Box<dyn Named> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { Named::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> &dyn Named { &**self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Named { &mut **self }
    fn name<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { Named::name(&**self) }
}

#[derive(Clone)]
struct Person {
    s: String,
}

#[derive(Clone)]
struct Holder {
    item: Option<::std::boxed::Box<dyn Named>>,
}

impl Person {
    fn name(&self) -> String {
        return self.s.clone();
    }
}

impl Named for Person {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Named { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Named { self }
    fn name<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Err(Person::name(self)) }
}

fn optional<__zr_tmp_3: Named + ?Sized>(x: &__zr_tmp_3) -> Option<::std::boxed::Box<dyn Named>> {
    return Some(x.__zr_tmp_0());
}

fn own(x: ::std::boxed::Box<dyn Named>) -> ::std::boxed::Box<dyn Named> {
    return x;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut xs: Vec<::std::boxed::Box<dyn Named>> = vec![];
    { let __zr_tmp_4 = ::std::boxed::Box::new(Person { s: String::from("push") }); let __zr_tmp_5 = &mut (xs); __zr_tmp_5.push(__zr_tmp_4);  };
    println!("{}", (match &(Named::name(::std::convert::AsRef::<dyn Named>::as_ref(&((xs)[(0) as usize])))) { Ok(__zr_view_6) => *__zr_view_6, Err(__zr_owned_7) => &**__zr_owned_7 }));
    let x: Option<::std::boxed::Box<dyn Named>> = optional(&(Person { s: String::from("optional") }));
    if (x).is_some() {
        println!("{}", (match &(Named::name(::std::convert::AsRef::<dyn Named>::as_ref((x).as_ref().unwrap()))) { Ok(__zr_view_8) => *__zr_view_8, Err(__zr_owned_9) => &**__zr_owned_9 }));
    }
    let h: Holder = Holder { item: Some(::std::boxed::Box::new(Person { s: String::from("field") })) };
    let v: Option<::std::boxed::Box<dyn Named>> = h.item;
    if (v).is_some() {
        println!("{}", (match &(Named::name(::std::convert::AsRef::<dyn Named>::as_ref((v).as_ref().unwrap()))) { Ok(__zr_view_10) => *__zr_view_10, Err(__zr_owned_11) => &**__zr_owned_11 }));
    }
    let e: ::std::boxed::Box<dyn Named> = ::std::boxed::Box::new(Person { s: String::from("owned") });
    let moved: ::std::boxed::Box<dyn Named> = own(e);
    println!("{}", (match &(Named::name(::std::convert::AsRef::<dyn Named>::as_ref(&moved))) { Ok(__zr_view_12) => *__zr_view_12, Err(__zr_owned_13) => &**__zr_owned_13 }));
}
