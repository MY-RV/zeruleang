#![forbid(unsafe_code)]
// Generado por zer desde fixed_mutable_read.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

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

mod zr_rt {
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        super::ZrError::from(message(payload.as_ref()))
    }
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

fn fijo(xs: &mut [i32; 1]) {
    let mapped: [i32; 1] = { let __zr_tmp_0 = &*(xs); let __zr_tmp_1 = &(::std::boxed::Box::new(|n: i32| n + 1)); ::std::array::from_fn::<_, 1, _>(|__zr_tmp_2| { let __zr_tmp_3 = &__zr_tmp_0[__zr_tmp_2]; (__zr_tmp_1)((*__zr_tmp_3)) }) };
    {
        let __zr_tmp_4 = 3;
        let __zr_tmp_5 = (0) as usize;
        let _ = &((xs)[__zr_tmp_5]);
        (xs)[__zr_tmp_5] = __zr_tmp_4;
    }
    let mut __zr_found_2: bool = false;
    let first: Option<i32> = (&*(xs)).get(0usize).inspect(|_| __zr_found_2 = true).copied();
    let _: Option<ZrError> = (if __zr_found_2 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    {
        let __zr_tmp_6 = 4;
        let __zr_tmp_7 = (0) as usize;
        let _ = &((xs)[__zr_tmp_7]);
        (xs)[__zr_tmp_7] = __zr_tmp_6;
    }
    let found: bool = { let __zr_tmp_10 = &*(xs); let mut __zr_tmp_8 = __zr_tmp_10.iter().copied(); let __zr_tmp_11 = 4; let mut __zr_tmp_12 = false; while let Some(__zr_tmp_9) = ::std::iter::Iterator::next(&mut __zr_tmp_8) { if __zr_tmp_9 == __zr_tmp_11 { __zr_tmp_12 = true; break; } } __zr_tmp_12 };
    {
        let __zr_tmp_14 = 5;
        let __zr_tmp_15 = (0) as usize;
        let _ = &((xs)[__zr_tmp_15]);
        (xs)[__zr_tmp_15] = __zr_tmp_14;
    }
    println!("{} {} {} {}", (mapped)[(0) as usize], (first).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), found, (xs)[(0) as usize]);
}

fn dinamico(xs: &mut Vec<i32>) {
    let mapped: Vec<i32> = { let __zr_tmp_18 = &*(xs); let mut __zr_tmp_16 = __zr_tmp_18.iter().copied(); let __zr_tmp_19 = &(::std::boxed::Box::new(|n: i32| n + 1)); let mut __zr_tmp_20 = ::std::vec::Vec::new(); while let Some(__zr_tmp_17) = ::std::iter::Iterator::next(&mut __zr_tmp_16) { __zr_tmp_20.push((__zr_tmp_19)(__zr_tmp_17)); } __zr_tmp_20 };
    {
        let __zr_tmp_22 = 3;
        let __zr_tmp_23 = (0) as usize;
        let _ = &((xs)[__zr_tmp_23]);
        (xs)[__zr_tmp_23] = __zr_tmp_22;
    }
    let mut __zr_found_4: bool = false;
    let first: Option<i32> = (&*(xs)).get(0usize).inspect(|_| __zr_found_4 = true).copied();
    let _: Option<ZrError> = (if __zr_found_4 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    {
        let __zr_tmp_24 = 4;
        let __zr_tmp_25 = (0) as usize;
        let _ = &((xs)[__zr_tmp_25]);
        (xs)[__zr_tmp_25] = __zr_tmp_24;
    }
    let found: bool = { let __zr_tmp_28 = &*(xs); let mut __zr_tmp_26 = __zr_tmp_28.iter().copied(); let __zr_tmp_29 = 4; let mut __zr_tmp_30 = false; while let Some(__zr_tmp_27) = ::std::iter::Iterator::next(&mut __zr_tmp_26) { if __zr_tmp_27 == __zr_tmp_29 { __zr_tmp_30 = true; break; } } __zr_tmp_30 };
    {
        let __zr_tmp_32 = 5;
        let __zr_tmp_33 = (0) as usize;
        let _ = &((xs)[__zr_tmp_33]);
        (xs)[__zr_tmp_33] = __zr_tmp_32;
    }
    println!("{} {} {} {}", (mapped)[(0) as usize], (first).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), found, (xs)[(0) as usize]);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut xs: [i32; 1] = [1];
    let mut ys: Vec<i32> = vec![1];
    fijo(&mut xs);
    dinamico(&mut ys);
}
