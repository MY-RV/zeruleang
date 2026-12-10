#![forbid(unsafe_code)]
// Generado por zer desde interfaces_enums.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

pub(crate) trait Named: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named>;
    fn __zr_tmp_1(&self) -> Self where Self: Sized;
    fn __zr_tmp_2(&self) -> &dyn Named;
    fn __zr_tmp_3(&mut self) -> &mut dyn Named;
    fn name(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Named> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Named for ::std::boxed::Box<dyn Named> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { Named::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Named { &**self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Named { &mut **self }
    fn name(&self) -> String { Named::name(&**self) }
}

pub(crate) trait Match: 'static {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Match>;
    fn __zr_tmp_5(&self) -> Self where Self: Sized;
    fn __zr_tmp_6(&self) -> &dyn Match;
    fn __zr_tmp_7(&mut self) -> &mut dyn Match;
    fn same(&self, other: &Self) -> bool where Self: Sized;
    fn optional(&self, other: &Option<Self>) -> bool where Self: Sized;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Match> {
    fn clone(&self) -> Self { self.__zr_tmp_4() }
}

#[derive(Clone)]
struct Label {
    text: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Rating {
    Good,
    Bad,
}
impl Rating {
    fn __zr_values_9() -> &'static [Self; 2] {
        &[Self::Good, Self::Bad]
    }
    fn __zr_from_key_10(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Good" => (Some(Self::Good), None),
            "Bad" => (Some(Self::Bad), None),
            _ => (None, Some(ZrError { msg: String::from("key inválida para Rating") })),
        }
    }

    fn name(self) -> String {
        return format!("{}", self);
    }

    fn same(self, other: Rating) -> bool {
        return self == other;
    }

    fn optional(self, other: Option<Rating>) -> bool {
        return (other).is_some();
    }
}
impl ::std::fmt::Display for Rating {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::Good => "Good",
            Self::Bad => "Bad",
        })
    }
}

impl Label {
    fn name(&self) -> String {
        return self.text.clone();
    }
}

impl Named for Rating {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Named { self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Named { self }
    fn name(&self) -> String { Rating::name(*self) }
}

impl Named for Label {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Named { self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Named { self }
    fn name(&self) -> String { Label::name(self) }
}

impl Match for Rating {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Match> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_6(&self) -> &dyn Match { self }
    fn __zr_tmp_7(&mut self) -> &mut dyn Match { self }
    fn same(&self, other: &Self) -> bool { Rating::same(*self, *other) }
    fn optional(&self, other: &Option<Self>) -> bool { Rating::optional(*self, *other) }
}

fn show<__zr_tmp_12: Named + ?Sized>(x: &__zr_tmp_12) -> String {
    return Named::name(x);
}

fn same<__zr_tmp_13: Match>(x: &__zr_tmp_13) -> bool {
    return Match::same(x, x);
}

fn optional<__zr_tmp_14: Match>(x: &__zr_tmp_14) -> bool {
    return Match::optional(x, &Some(Match::__zr_tmp_5(x))) && !Match::optional(x, &None);
}

fn main() {
    println!("{}", show(&(Rating::Good)));
    let values: Vec<::std::boxed::Box<dyn Named>> = vec![::std::boxed::Box::new(Rating::Bad), ::std::boxed::Box::new(Label { text: String::from("label") })];
    for value in (&(values)).iter() {
        println!("{}", Named::name(::std::convert::AsRef::<dyn Named>::as_ref(value)));
    }
    println!("{}", same(&(Rating::Good)));
    println!("{}", optional(&(Rating::Bad)));
}
