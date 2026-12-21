#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_as_text.zr. No editar.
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

fn inspect(pair: &(Option<i32>, Option<ZrError>)) {
    println!("pair passed");
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let (n_0, err_0) = (match (match (("42").to_string()).parse::<i32>() { ::std::result::Result::Ok(__zr_tmp_0) => ::std::result::Result::Ok(__zr_tmp_0), ::std::result::Result::Err(__zr_tmp_1) => ::std::result::Result::Err(ZrError::from(__zr_tmp_1.to_string())) }) { ::std::result::Result::Ok(__zr_value_2) => (Some(__zr_value_2), None), ::std::result::Result::Err(__zr_error_3) => (None, Some(__zr_error_3)) });
    if !(err_0).is_some() {
        println!("{}", (n_0).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_0).as_ref().unwrap())));
    }
    let (n_1, err_1) = (match (match (("-42").to_string()).parse::<i32>() { ::std::result::Result::Ok(__zr_tmp_4) => ::std::result::Result::Ok(__zr_tmp_4), ::std::result::Result::Err(__zr_tmp_5) => ::std::result::Result::Err(ZrError::from(__zr_tmp_5.to_string())) }) { ::std::result::Result::Ok(__zr_value_6) => (Some(__zr_value_6), None), ::std::result::Result::Err(__zr_error_7) => (None, Some(__zr_error_7)) });
    if !(err_1).is_some() {
        println!("{}", (n_1).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_1).as_ref().unwrap())));
    }
    let (n_2, err_2) = (match (match (("255").to_string()).parse::<u8>() { ::std::result::Result::Ok(__zr_tmp_8) => ::std::result::Result::Ok(__zr_tmp_8), ::std::result::Result::Err(__zr_tmp_9) => ::std::result::Result::Err(ZrError::from(__zr_tmp_9.to_string())) }) { ::std::result::Result::Ok(__zr_value_10) => (Some(__zr_value_10), None), ::std::result::Result::Err(__zr_error_11) => (None, Some(__zr_error_11)) });
    if !(err_2).is_some() {
        println!("{}", (n_2).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_2).as_ref().unwrap())));
    }
    let (n_3, err_3) = (match (match (("3.5").to_string()).parse::<f64>() { ::std::result::Result::Ok(__zr_tmp_12) => if __zr_tmp_12.is_finite() { ::std::result::Result::Ok(__zr_tmp_12) } else { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) }, ::std::result::Result::Err(__zr_tmp_13) => ::std::result::Result::Err(ZrError::from(__zr_tmp_13.to_string())) }) { ::std::result::Result::Ok(__zr_value_14) => (Some(__zr_value_14), None), ::std::result::Result::Err(__zr_error_15) => (None, Some(__zr_error_15)) });
    if !(err_3).is_some() {
        println!("{}", (n_3).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_3).as_ref().unwrap())));
    }
    let (n_4, err_4) = (match (match (("3.5").to_string()).parse::<f32>() { ::std::result::Result::Ok(__zr_tmp_16) => if __zr_tmp_16.is_finite() { ::std::result::Result::Ok(__zr_tmp_16) } else { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) }, ::std::result::Result::Err(__zr_tmp_17) => ::std::result::Result::Err(ZrError::from(__zr_tmp_17.to_string())) }) { ::std::result::Result::Ok(__zr_value_18) => (Some(__zr_value_18), None), ::std::result::Result::Err(__zr_error_19) => (None, Some(__zr_error_19)) });
    if !(err_4).is_some() {
        println!("{}", (n_4).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_4).as_ref().unwrap())));
    }
    let (n_5, err_5) = (match (match (("nope").to_string()).parse::<i32>() { ::std::result::Result::Ok(__zr_tmp_20) => ::std::result::Result::Ok(__zr_tmp_20), ::std::result::Result::Err(__zr_tmp_21) => ::std::result::Result::Err(ZrError::from(__zr_tmp_21.to_string())) }) { ::std::result::Result::Ok(__zr_value_22) => (Some(__zr_value_22), None), ::std::result::Result::Err(__zr_error_23) => (None, Some(__zr_error_23)) });
    if !(err_5).is_some() {
        println!("{}", (n_5).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_5).as_ref().unwrap())));
    }
    let (n_6, err_6) = (match (match (("256").to_string()).parse::<u8>() { ::std::result::Result::Ok(__zr_tmp_24) => ::std::result::Result::Ok(__zr_tmp_24), ::std::result::Result::Err(__zr_tmp_25) => ::std::result::Result::Err(ZrError::from(__zr_tmp_25.to_string())) }) { ::std::result::Result::Ok(__zr_value_26) => (Some(__zr_value_26), None), ::std::result::Result::Err(__zr_error_27) => (None, Some(__zr_error_27)) });
    if !(err_6).is_some() {
        println!("{}", (n_6).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_6).as_ref().unwrap())));
    }
    let (n_7, err_7) = (match (match (("-1").to_string()).parse::<u8>() { ::std::result::Result::Ok(__zr_tmp_28) => ::std::result::Result::Ok(__zr_tmp_28), ::std::result::Result::Err(__zr_tmp_29) => ::std::result::Result::Err(ZrError::from(__zr_tmp_29.to_string())) }) { ::std::result::Result::Ok(__zr_value_30) => (Some(__zr_value_30), None), ::std::result::Result::Err(__zr_error_31) => (None, Some(__zr_error_31)) });
    if !(err_7).is_some() {
        println!("{}", (n_7).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_7).as_ref().unwrap())));
    }
    let (n_8, err_8) = (match (match (("99999999999999999999999999999999999999999999").to_string()).parse::<i128>() { ::std::result::Result::Ok(__zr_tmp_32) => ::std::result::Result::Ok(__zr_tmp_32), ::std::result::Result::Err(__zr_tmp_33) => ::std::result::Result::Err(ZrError::from(__zr_tmp_33.to_string())) }) { ::std::result::Result::Ok(__zr_value_34) => (Some(__zr_value_34), None), ::std::result::Result::Err(__zr_error_35) => (None, Some(__zr_error_35)) });
    if !(err_8).is_some() {
        println!("{}", (n_8).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_8).as_ref().unwrap())));
    }
    let (n_9, err_9) = (match (match (("").to_string()).parse::<i32>() { ::std::result::Result::Ok(__zr_tmp_36) => ::std::result::Result::Ok(__zr_tmp_36), ::std::result::Result::Err(__zr_tmp_37) => ::std::result::Result::Err(ZrError::from(__zr_tmp_37.to_string())) }) { ::std::result::Result::Ok(__zr_value_38) => (Some(__zr_value_38), None), ::std::result::Result::Err(__zr_error_39) => (None, Some(__zr_error_39)) });
    if !(err_9).is_some() {
        println!("{}", (n_9).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_9).as_ref().unwrap())));
    }
    let (n_10, err_10) = (match (match (("x").to_string()).parse::<f64>() { ::std::result::Result::Ok(__zr_tmp_40) => if __zr_tmp_40.is_finite() { ::std::result::Result::Ok(__zr_tmp_40) } else { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) }, ::std::result::Result::Err(__zr_tmp_41) => ::std::result::Result::Err(ZrError::from(__zr_tmp_41.to_string())) }) { ::std::result::Result::Ok(__zr_value_42) => (Some(__zr_value_42), None), ::std::result::Result::Err(__zr_error_43) => (None, Some(__zr_error_43)) });
    if !(err_10).is_some() {
        println!("{}", (n_10).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_10).as_ref().unwrap())));
    }
    let (n_11, err_11) = (match (match (("1e400").to_string()).parse::<f64>() { ::std::result::Result::Ok(__zr_tmp_44) => if __zr_tmp_44.is_finite() { ::std::result::Result::Ok(__zr_tmp_44) } else { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) }, ::std::result::Result::Err(__zr_tmp_45) => ::std::result::Result::Err(ZrError::from(__zr_tmp_45.to_string())) }) { ::std::result::Result::Ok(__zr_value_46) => (Some(__zr_value_46), None), ::std::result::Result::Err(__zr_error_47) => (None, Some(__zr_error_47)) });
    if !(err_11).is_some() {
        println!("{}", (n_11).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_11).as_ref().unwrap())));
    }
    let (n_12, err_12) = (match (match (("3.5e38").to_string()).parse::<f32>() { ::std::result::Result::Ok(__zr_tmp_48) => if __zr_tmp_48.is_finite() { ::std::result::Result::Ok(__zr_tmp_48) } else { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) }, ::std::result::Result::Err(__zr_tmp_49) => ::std::result::Result::Err(ZrError::from(__zr_tmp_49.to_string())) }) { ::std::result::Result::Ok(__zr_value_50) => (Some(__zr_value_50), None), ::std::result::Result::Err(__zr_error_51) => (None, Some(__zr_error_51)) });
    if !(err_12).is_some() {
        println!("{}", (n_12).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_12).as_ref().unwrap())));
    }
    let (n_13, err_13) = (match (match (("NaN").to_string()).parse::<f64>() { ::std::result::Result::Ok(__zr_tmp_52) => if __zr_tmp_52.is_finite() { ::std::result::Result::Ok(__zr_tmp_52) } else { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) }, ::std::result::Result::Err(__zr_tmp_53) => ::std::result::Result::Err(ZrError::from(__zr_tmp_53.to_string())) }) { ::std::result::Result::Ok(__zr_value_54) => (Some(__zr_value_54), None), ::std::result::Result::Err(__zr_error_55) => (None, Some(__zr_error_55)) });
    if !(err_13).is_some() {
        println!("{}", (n_13).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_13).as_ref().unwrap())));
    }
    let (n_14, err_14) = (match (match (("inf").to_string()).parse::<f32>() { ::std::result::Result::Ok(__zr_tmp_56) => if __zr_tmp_56.is_finite() { ::std::result::Result::Ok(__zr_tmp_56) } else { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) }, ::std::result::Result::Err(__zr_tmp_57) => ::std::result::Result::Err(ZrError::from(__zr_tmp_57.to_string())) }) { ::std::result::Result::Ok(__zr_value_58) => (Some(__zr_value_58), None), ::std::result::Result::Err(__zr_error_59) => (None, Some(__zr_error_59)) });
    if !(err_14).is_some() {
        println!("{}", (n_14).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_14).as_ref().unwrap())));
    }
    let (inspected, inspectErr) = (match (match (("42").to_string()).parse::<i32>() { ::std::result::Result::Ok(__zr_tmp_60) => ::std::result::Result::Ok(__zr_tmp_60), ::std::result::Result::Err(__zr_tmp_61) => ::std::result::Result::Err(ZrError::from(__zr_tmp_61.to_string())) }) { ::std::result::Result::Ok(__zr_value_62) => (Some(__zr_value_62), None), ::std::result::Result::Err(__zr_error_63) => (None, Some(__zr_error_63)) });
    inspect(&((*(&inspected)).clone(), (*(&inspectErr)).clone()));
    let original: String = String::from("17");
    let (parsed, parseErr) = (match (match ((&original).to_string()).parse::<i16>() { ::std::result::Result::Ok(__zr_tmp_64) => ::std::result::Result::Ok(__zr_tmp_64), ::std::result::Result::Err(__zr_tmp_65) => ::std::result::Result::Err(ZrError::from(__zr_tmp_65.to_string())) }) { ::std::result::Result::Ok(__zr_value_66) => (Some(__zr_value_66), None), ::std::result::Result::Err(__zr_error_67) => (None, Some(__zr_error_67)) });
    if !(parseErr).is_some() {
        println!("{}", (parsed).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((parseErr).as_ref().unwrap())));
    }
    println!("{}", original);
}
