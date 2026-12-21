#![forbid(unsafe_code)]
// Generado por zer desde interfaces_enums.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

pub(crate) trait ZrErrorTrait: 'static {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait>;
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait;
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait;
    fn errmsg(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn clone(&self) -> Self { self.__zr_clone_error() }
}
impl ZrErrorTrait for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait> { ZrErrorTrait::__zr_clone_error(&**self) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { &**self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { &mut **self }
    fn errmsg(&self) -> String { ZrErrorTrait::errmsg(&**self) }
}
pub(crate) type ZrError = ::std::boxed::Box<dyn ZrErrorTrait>;
#[derive(Clone)]
struct ZrBasicError(String);
impl ZrErrorTrait for ZrBasicError {
    fn __zr_clone_error(&self) -> ZrError { ::std::boxed::Box::new(self.clone()) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { self }
    fn errmsg(&self) -> String { self.0.clone() }
}
impl ::std::convert::From<String> for ZrError {
    fn from(message: String) -> Self { ::std::boxed::Box::new(ZrBasicError(message)) }
}
impl ::std::fmt::Display for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { f.write_str(&self.errmsg()) }
}
impl ::std::fmt::Debug for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { ::std::fmt::Display::fmt(self, f) }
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

pub(crate) trait Match: 'static {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Match>;
    fn __zr_tmp_4(&self) -> &dyn Match;
    fn __zr_tmp_5(&mut self) -> &mut dyn Match;
    fn same(&self, other: Rating) -> bool;
    fn optional(&self, other: &Option<Rating>) -> bool;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Match> {
    fn clone(&self) -> Self { self.__zr_tmp_3() }
}
impl Match for ::std::boxed::Box<dyn Match> {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Match> { Match::__zr_tmp_3(&**self) }
    fn __zr_tmp_4(&self) -> &dyn Match { &**self }
    fn __zr_tmp_5(&mut self) -> &mut dyn Match { &mut **self }
    fn same(&self, other: Rating) -> bool { Match::same(&**self, other) }
    fn optional(&self, other: &Option<Rating>) -> bool { Match::optional(&**self, other) }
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
    fn __zr_values_7() -> &'static [Self; 2] {
        &[Self::Good, Self::Bad]
    }
    fn __zr_from_key_8(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Good" => (Some(Self::Good), None),
            "Bad" => (Some(Self::Bad), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Rating")))),
        }
    }

    fn name(self) -> String {
        return format!("{}", self);
    }

    fn same(self, other: Rating) -> bool {
        return self == other;
    }

    fn optional(self, other: &Option<Rating>) -> bool {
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
    fn __zr_tmp_1(&self) -> &dyn Named { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Named { self }
    fn name<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Err(Rating::name(*self)) }
}

impl Named for Label {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Named { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Named { self }
    fn name<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Err(Label::name(self)) }
}

impl Match for Rating {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Match> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_4(&self) -> &dyn Match { self }
    fn __zr_tmp_5(&mut self) -> &mut dyn Match { self }
    fn same(&self, other: Rating) -> bool { Rating::same(*self, other) }
    fn optional(&self, other: &Option<Rating>) -> bool { Rating::optional(*self, other) }
}

fn show<'zr, __zr_tmp_10: Named + ?Sized>(x: &'zr __zr_tmp_10) -> ::std::result::Result<&'zr str, String> {
    return Named::name(x);
}

fn same<__zr_tmp_11: Match + ?Sized>(x: &__zr_tmp_11, other: Rating) -> bool {
    return Match::same(x, other);
}

fn optional<__zr_tmp_12: Match + ?Sized>(x: &__zr_tmp_12, other: Rating) -> bool {
    return Match::optional(x, &Some(other)) && !Match::optional(x, &None);
}

fn main() {
    println!("{}", (match &(show(&(Rating::Good))) { Ok(__zr_view_13) => *__zr_view_13, Err(__zr_owned_14) => &**__zr_owned_14 }));
    let values: Vec<::std::boxed::Box<dyn Named>> = vec![::std::boxed::Box::new(Rating::Bad), ::std::boxed::Box::new(Label { text: String::from("label") })];
    for value in (&(values)).iter() {
        println!("{}", (match &(Named::name(::std::convert::AsRef::<dyn Named>::as_ref(value))) { Ok(__zr_view_15) => *__zr_view_15, Err(__zr_owned_16) => &**__zr_owned_16 }));
    }
    println!("{}", same(&(Rating::Good), Rating::Good));
    println!("{}", optional(&(Rating::Bad), Rating::Bad));
}
