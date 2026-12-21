#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_as_integer_pairs.zr. No editar.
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

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let n_i8: i8 = 7i8;
    let (value_1, err_1) = (match (match <i8 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_0) => ::std::result::Result::Ok(__zr_tmp_0), ::std::result::Result::Err(__zr_tmp_1) => ::std::result::Result::Err(ZrError::from(__zr_tmp_1.to_string())) }) { ::std::result::Result::Ok(__zr_value_2) => (Some(__zr_value_2), None), ::std::result::Result::Err(__zr_error_3) => (None, Some(__zr_error_3)) });
    if !(err_1).is_some() {
        println!("{}", (value_1).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_1).as_ref().unwrap())));
    }
    let (value_2, err_2) = (match (match <i16 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_4) => ::std::result::Result::Ok(__zr_tmp_4), ::std::result::Result::Err(__zr_tmp_5) => ::std::result::Result::Err(ZrError::from(__zr_tmp_5.to_string())) }) { ::std::result::Result::Ok(__zr_value_6) => (Some(__zr_value_6), None), ::std::result::Result::Err(__zr_error_7) => (None, Some(__zr_error_7)) });
    if !(err_2).is_some() {
        println!("{}", (value_2).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_2).as_ref().unwrap())));
    }
    let (value_3, err_3) = (match (match <i32 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_8) => ::std::result::Result::Ok(__zr_tmp_8), ::std::result::Result::Err(__zr_tmp_9) => ::std::result::Result::Err(ZrError::from(__zr_tmp_9.to_string())) }) { ::std::result::Result::Ok(__zr_value_10) => (Some(__zr_value_10), None), ::std::result::Result::Err(__zr_error_11) => (None, Some(__zr_error_11)) });
    if !(err_3).is_some() {
        println!("{}", (value_3).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_3).as_ref().unwrap())));
    }
    let (value_4, err_4) = (match (match <i64 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_12) => ::std::result::Result::Ok(__zr_tmp_12), ::std::result::Result::Err(__zr_tmp_13) => ::std::result::Result::Err(ZrError::from(__zr_tmp_13.to_string())) }) { ::std::result::Result::Ok(__zr_value_14) => (Some(__zr_value_14), None), ::std::result::Result::Err(__zr_error_15) => (None, Some(__zr_error_15)) });
    if !(err_4).is_some() {
        println!("{}", (value_4).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_4).as_ref().unwrap())));
    }
    let (value_5, err_5) = (match (match <i128 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_16) => ::std::result::Result::Ok(__zr_tmp_16), ::std::result::Result::Err(__zr_tmp_17) => ::std::result::Result::Err(ZrError::from(__zr_tmp_17.to_string())) }) { ::std::result::Result::Ok(__zr_value_18) => (Some(__zr_value_18), None), ::std::result::Result::Err(__zr_error_19) => (None, Some(__zr_error_19)) });
    if !(err_5).is_some() {
        println!("{}", (value_5).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_5).as_ref().unwrap())));
    }
    let (value_6, err_6) = (match (match <isize as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_20) => ::std::result::Result::Ok(__zr_tmp_20), ::std::result::Result::Err(__zr_tmp_21) => ::std::result::Result::Err(ZrError::from(__zr_tmp_21.to_string())) }) { ::std::result::Result::Ok(__zr_value_22) => (Some(__zr_value_22), None), ::std::result::Result::Err(__zr_error_23) => (None, Some(__zr_error_23)) });
    if !(err_6).is_some() {
        println!("{}", (value_6).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_6).as_ref().unwrap())));
    }
    let (value_7, err_7) = (match (match <u8 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_24) => ::std::result::Result::Ok(__zr_tmp_24), ::std::result::Result::Err(__zr_tmp_25) => ::std::result::Result::Err(ZrError::from(__zr_tmp_25.to_string())) }) { ::std::result::Result::Ok(__zr_value_26) => (Some(__zr_value_26), None), ::std::result::Result::Err(__zr_error_27) => (None, Some(__zr_error_27)) });
    if !(err_7).is_some() {
        println!("{}", (value_7).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_7).as_ref().unwrap())));
    }
    let (value_8, err_8) = (match (match <u16 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_28) => ::std::result::Result::Ok(__zr_tmp_28), ::std::result::Result::Err(__zr_tmp_29) => ::std::result::Result::Err(ZrError::from(__zr_tmp_29.to_string())) }) { ::std::result::Result::Ok(__zr_value_30) => (Some(__zr_value_30), None), ::std::result::Result::Err(__zr_error_31) => (None, Some(__zr_error_31)) });
    if !(err_8).is_some() {
        println!("{}", (value_8).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_8).as_ref().unwrap())));
    }
    let (value_9, err_9) = (match (match <u32 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_32) => ::std::result::Result::Ok(__zr_tmp_32), ::std::result::Result::Err(__zr_tmp_33) => ::std::result::Result::Err(ZrError::from(__zr_tmp_33.to_string())) }) { ::std::result::Result::Ok(__zr_value_34) => (Some(__zr_value_34), None), ::std::result::Result::Err(__zr_error_35) => (None, Some(__zr_error_35)) });
    if !(err_9).is_some() {
        println!("{}", (value_9).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_9).as_ref().unwrap())));
    }
    let (value_10, err_10) = (match (match <u64 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_36) => ::std::result::Result::Ok(__zr_tmp_36), ::std::result::Result::Err(__zr_tmp_37) => ::std::result::Result::Err(ZrError::from(__zr_tmp_37.to_string())) }) { ::std::result::Result::Ok(__zr_value_38) => (Some(__zr_value_38), None), ::std::result::Result::Err(__zr_error_39) => (None, Some(__zr_error_39)) });
    if !(err_10).is_some() {
        println!("{}", (value_10).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_10).as_ref().unwrap())));
    }
    let (value_11, err_11) = (match (match <u128 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_40) => ::std::result::Result::Ok(__zr_tmp_40), ::std::result::Result::Err(__zr_tmp_41) => ::std::result::Result::Err(ZrError::from(__zr_tmp_41.to_string())) }) { ::std::result::Result::Ok(__zr_value_42) => (Some(__zr_value_42), None), ::std::result::Result::Err(__zr_error_43) => (None, Some(__zr_error_43)) });
    if !(err_11).is_some() {
        println!("{}", (value_11).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_11).as_ref().unwrap())));
    }
    let (value_12, err_12) = (match (match <usize as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_44) => ::std::result::Result::Ok(__zr_tmp_44), ::std::result::Result::Err(__zr_tmp_45) => ::std::result::Result::Err(ZrError::from(__zr_tmp_45.to_string())) }) { ::std::result::Result::Ok(__zr_value_46) => (Some(__zr_value_46), None), ::std::result::Result::Err(__zr_error_47) => (None, Some(__zr_error_47)) });
    if !(err_12).is_some() {
        println!("{}", (value_12).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_12).as_ref().unwrap())));
    }
    let n_i16: i16 = 7i16;
    let (value_13, err_13) = (match (match <i8 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_48) => ::std::result::Result::Ok(__zr_tmp_48), ::std::result::Result::Err(__zr_tmp_49) => ::std::result::Result::Err(ZrError::from(__zr_tmp_49.to_string())) }) { ::std::result::Result::Ok(__zr_value_50) => (Some(__zr_value_50), None), ::std::result::Result::Err(__zr_error_51) => (None, Some(__zr_error_51)) });
    if !(err_13).is_some() {
        println!("{}", (value_13).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_13).as_ref().unwrap())));
    }
    let (value_14, err_14) = (match (match <i16 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_52) => ::std::result::Result::Ok(__zr_tmp_52), ::std::result::Result::Err(__zr_tmp_53) => ::std::result::Result::Err(ZrError::from(__zr_tmp_53.to_string())) }) { ::std::result::Result::Ok(__zr_value_54) => (Some(__zr_value_54), None), ::std::result::Result::Err(__zr_error_55) => (None, Some(__zr_error_55)) });
    if !(err_14).is_some() {
        println!("{}", (value_14).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_14).as_ref().unwrap())));
    }
    let (value_15, err_15) = (match (match <i32 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_56) => ::std::result::Result::Ok(__zr_tmp_56), ::std::result::Result::Err(__zr_tmp_57) => ::std::result::Result::Err(ZrError::from(__zr_tmp_57.to_string())) }) { ::std::result::Result::Ok(__zr_value_58) => (Some(__zr_value_58), None), ::std::result::Result::Err(__zr_error_59) => (None, Some(__zr_error_59)) });
    if !(err_15).is_some() {
        println!("{}", (value_15).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_15).as_ref().unwrap())));
    }
    let (value_16, err_16) = (match (match <i64 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_60) => ::std::result::Result::Ok(__zr_tmp_60), ::std::result::Result::Err(__zr_tmp_61) => ::std::result::Result::Err(ZrError::from(__zr_tmp_61.to_string())) }) { ::std::result::Result::Ok(__zr_value_62) => (Some(__zr_value_62), None), ::std::result::Result::Err(__zr_error_63) => (None, Some(__zr_error_63)) });
    if !(err_16).is_some() {
        println!("{}", (value_16).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_16).as_ref().unwrap())));
    }
    let (value_17, err_17) = (match (match <i128 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_64) => ::std::result::Result::Ok(__zr_tmp_64), ::std::result::Result::Err(__zr_tmp_65) => ::std::result::Result::Err(ZrError::from(__zr_tmp_65.to_string())) }) { ::std::result::Result::Ok(__zr_value_66) => (Some(__zr_value_66), None), ::std::result::Result::Err(__zr_error_67) => (None, Some(__zr_error_67)) });
    if !(err_17).is_some() {
        println!("{}", (value_17).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_17).as_ref().unwrap())));
    }
    let (value_18, err_18) = (match (match <isize as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_68) => ::std::result::Result::Ok(__zr_tmp_68), ::std::result::Result::Err(__zr_tmp_69) => ::std::result::Result::Err(ZrError::from(__zr_tmp_69.to_string())) }) { ::std::result::Result::Ok(__zr_value_70) => (Some(__zr_value_70), None), ::std::result::Result::Err(__zr_error_71) => (None, Some(__zr_error_71)) });
    if !(err_18).is_some() {
        println!("{}", (value_18).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_18).as_ref().unwrap())));
    }
    let (value_19, err_19) = (match (match <u8 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_72) => ::std::result::Result::Ok(__zr_tmp_72), ::std::result::Result::Err(__zr_tmp_73) => ::std::result::Result::Err(ZrError::from(__zr_tmp_73.to_string())) }) { ::std::result::Result::Ok(__zr_value_74) => (Some(__zr_value_74), None), ::std::result::Result::Err(__zr_error_75) => (None, Some(__zr_error_75)) });
    if !(err_19).is_some() {
        println!("{}", (value_19).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_19).as_ref().unwrap())));
    }
    let (value_20, err_20) = (match (match <u16 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_76) => ::std::result::Result::Ok(__zr_tmp_76), ::std::result::Result::Err(__zr_tmp_77) => ::std::result::Result::Err(ZrError::from(__zr_tmp_77.to_string())) }) { ::std::result::Result::Ok(__zr_value_78) => (Some(__zr_value_78), None), ::std::result::Result::Err(__zr_error_79) => (None, Some(__zr_error_79)) });
    if !(err_20).is_some() {
        println!("{}", (value_20).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_20).as_ref().unwrap())));
    }
    let (value_21, err_21) = (match (match <u32 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_80) => ::std::result::Result::Ok(__zr_tmp_80), ::std::result::Result::Err(__zr_tmp_81) => ::std::result::Result::Err(ZrError::from(__zr_tmp_81.to_string())) }) { ::std::result::Result::Ok(__zr_value_82) => (Some(__zr_value_82), None), ::std::result::Result::Err(__zr_error_83) => (None, Some(__zr_error_83)) });
    if !(err_21).is_some() {
        println!("{}", (value_21).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_21).as_ref().unwrap())));
    }
    let (value_22, err_22) = (match (match <u64 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_84) => ::std::result::Result::Ok(__zr_tmp_84), ::std::result::Result::Err(__zr_tmp_85) => ::std::result::Result::Err(ZrError::from(__zr_tmp_85.to_string())) }) { ::std::result::Result::Ok(__zr_value_86) => (Some(__zr_value_86), None), ::std::result::Result::Err(__zr_error_87) => (None, Some(__zr_error_87)) });
    if !(err_22).is_some() {
        println!("{}", (value_22).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_22).as_ref().unwrap())));
    }
    let (value_23, err_23) = (match (match <u128 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_88) => ::std::result::Result::Ok(__zr_tmp_88), ::std::result::Result::Err(__zr_tmp_89) => ::std::result::Result::Err(ZrError::from(__zr_tmp_89.to_string())) }) { ::std::result::Result::Ok(__zr_value_90) => (Some(__zr_value_90), None), ::std::result::Result::Err(__zr_error_91) => (None, Some(__zr_error_91)) });
    if !(err_23).is_some() {
        println!("{}", (value_23).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_23).as_ref().unwrap())));
    }
    let (value_24, err_24) = (match (match <usize as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_92) => ::std::result::Result::Ok(__zr_tmp_92), ::std::result::Result::Err(__zr_tmp_93) => ::std::result::Result::Err(ZrError::from(__zr_tmp_93.to_string())) }) { ::std::result::Result::Ok(__zr_value_94) => (Some(__zr_value_94), None), ::std::result::Result::Err(__zr_error_95) => (None, Some(__zr_error_95)) });
    if !(err_24).is_some() {
        println!("{}", (value_24).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_24).as_ref().unwrap())));
    }
    let n_i32: i32 = 7;
    let (value_25, err_25) = (match (match <i8 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_96) => ::std::result::Result::Ok(__zr_tmp_96), ::std::result::Result::Err(__zr_tmp_97) => ::std::result::Result::Err(ZrError::from(__zr_tmp_97.to_string())) }) { ::std::result::Result::Ok(__zr_value_98) => (Some(__zr_value_98), None), ::std::result::Result::Err(__zr_error_99) => (None, Some(__zr_error_99)) });
    if !(err_25).is_some() {
        println!("{}", (value_25).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_25).as_ref().unwrap())));
    }
    let (value_26, err_26) = (match (match <i16 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_100) => ::std::result::Result::Ok(__zr_tmp_100), ::std::result::Result::Err(__zr_tmp_101) => ::std::result::Result::Err(ZrError::from(__zr_tmp_101.to_string())) }) { ::std::result::Result::Ok(__zr_value_102) => (Some(__zr_value_102), None), ::std::result::Result::Err(__zr_error_103) => (None, Some(__zr_error_103)) });
    if !(err_26).is_some() {
        println!("{}", (value_26).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_26).as_ref().unwrap())));
    }
    let (value_27, err_27) = (match (match <i32 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_104) => ::std::result::Result::Ok(__zr_tmp_104), ::std::result::Result::Err(__zr_tmp_105) => ::std::result::Result::Err(ZrError::from(__zr_tmp_105.to_string())) }) { ::std::result::Result::Ok(__zr_value_106) => (Some(__zr_value_106), None), ::std::result::Result::Err(__zr_error_107) => (None, Some(__zr_error_107)) });
    if !(err_27).is_some() {
        println!("{}", (value_27).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_27).as_ref().unwrap())));
    }
    let (value_28, err_28) = (match (match <i64 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_108) => ::std::result::Result::Ok(__zr_tmp_108), ::std::result::Result::Err(__zr_tmp_109) => ::std::result::Result::Err(ZrError::from(__zr_tmp_109.to_string())) }) { ::std::result::Result::Ok(__zr_value_110) => (Some(__zr_value_110), None), ::std::result::Result::Err(__zr_error_111) => (None, Some(__zr_error_111)) });
    if !(err_28).is_some() {
        println!("{}", (value_28).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_28).as_ref().unwrap())));
    }
    let (value_29, err_29) = (match (match <i128 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_112) => ::std::result::Result::Ok(__zr_tmp_112), ::std::result::Result::Err(__zr_tmp_113) => ::std::result::Result::Err(ZrError::from(__zr_tmp_113.to_string())) }) { ::std::result::Result::Ok(__zr_value_114) => (Some(__zr_value_114), None), ::std::result::Result::Err(__zr_error_115) => (None, Some(__zr_error_115)) });
    if !(err_29).is_some() {
        println!("{}", (value_29).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_29).as_ref().unwrap())));
    }
    let (value_30, err_30) = (match (match <isize as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_116) => ::std::result::Result::Ok(__zr_tmp_116), ::std::result::Result::Err(__zr_tmp_117) => ::std::result::Result::Err(ZrError::from(__zr_tmp_117.to_string())) }) { ::std::result::Result::Ok(__zr_value_118) => (Some(__zr_value_118), None), ::std::result::Result::Err(__zr_error_119) => (None, Some(__zr_error_119)) });
    if !(err_30).is_some() {
        println!("{}", (value_30).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_30).as_ref().unwrap())));
    }
    let (value_31, err_31) = (match (match <u8 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_120) => ::std::result::Result::Ok(__zr_tmp_120), ::std::result::Result::Err(__zr_tmp_121) => ::std::result::Result::Err(ZrError::from(__zr_tmp_121.to_string())) }) { ::std::result::Result::Ok(__zr_value_122) => (Some(__zr_value_122), None), ::std::result::Result::Err(__zr_error_123) => (None, Some(__zr_error_123)) });
    if !(err_31).is_some() {
        println!("{}", (value_31).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_31).as_ref().unwrap())));
    }
    let (value_32, err_32) = (match (match <u16 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_124) => ::std::result::Result::Ok(__zr_tmp_124), ::std::result::Result::Err(__zr_tmp_125) => ::std::result::Result::Err(ZrError::from(__zr_tmp_125.to_string())) }) { ::std::result::Result::Ok(__zr_value_126) => (Some(__zr_value_126), None), ::std::result::Result::Err(__zr_error_127) => (None, Some(__zr_error_127)) });
    if !(err_32).is_some() {
        println!("{}", (value_32).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_32).as_ref().unwrap())));
    }
    let (value_33, err_33) = (match (match <u32 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_128) => ::std::result::Result::Ok(__zr_tmp_128), ::std::result::Result::Err(__zr_tmp_129) => ::std::result::Result::Err(ZrError::from(__zr_tmp_129.to_string())) }) { ::std::result::Result::Ok(__zr_value_130) => (Some(__zr_value_130), None), ::std::result::Result::Err(__zr_error_131) => (None, Some(__zr_error_131)) });
    if !(err_33).is_some() {
        println!("{}", (value_33).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_33).as_ref().unwrap())));
    }
    let (value_34, err_34) = (match (match <u64 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_132) => ::std::result::Result::Ok(__zr_tmp_132), ::std::result::Result::Err(__zr_tmp_133) => ::std::result::Result::Err(ZrError::from(__zr_tmp_133.to_string())) }) { ::std::result::Result::Ok(__zr_value_134) => (Some(__zr_value_134), None), ::std::result::Result::Err(__zr_error_135) => (None, Some(__zr_error_135)) });
    if !(err_34).is_some() {
        println!("{}", (value_34).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_34).as_ref().unwrap())));
    }
    let (value_35, err_35) = (match (match <u128 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_136) => ::std::result::Result::Ok(__zr_tmp_136), ::std::result::Result::Err(__zr_tmp_137) => ::std::result::Result::Err(ZrError::from(__zr_tmp_137.to_string())) }) { ::std::result::Result::Ok(__zr_value_138) => (Some(__zr_value_138), None), ::std::result::Result::Err(__zr_error_139) => (None, Some(__zr_error_139)) });
    if !(err_35).is_some() {
        println!("{}", (value_35).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_35).as_ref().unwrap())));
    }
    let (value_36, err_36) = (match (match <usize as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_140) => ::std::result::Result::Ok(__zr_tmp_140), ::std::result::Result::Err(__zr_tmp_141) => ::std::result::Result::Err(ZrError::from(__zr_tmp_141.to_string())) }) { ::std::result::Result::Ok(__zr_value_142) => (Some(__zr_value_142), None), ::std::result::Result::Err(__zr_error_143) => (None, Some(__zr_error_143)) });
    if !(err_36).is_some() {
        println!("{}", (value_36).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_36).as_ref().unwrap())));
    }
    let n_i64: i64 = 7i64;
    let (value_37, err_37) = (match (match <i8 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_144) => ::std::result::Result::Ok(__zr_tmp_144), ::std::result::Result::Err(__zr_tmp_145) => ::std::result::Result::Err(ZrError::from(__zr_tmp_145.to_string())) }) { ::std::result::Result::Ok(__zr_value_146) => (Some(__zr_value_146), None), ::std::result::Result::Err(__zr_error_147) => (None, Some(__zr_error_147)) });
    if !(err_37).is_some() {
        println!("{}", (value_37).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_37).as_ref().unwrap())));
    }
    let (value_38, err_38) = (match (match <i16 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_148) => ::std::result::Result::Ok(__zr_tmp_148), ::std::result::Result::Err(__zr_tmp_149) => ::std::result::Result::Err(ZrError::from(__zr_tmp_149.to_string())) }) { ::std::result::Result::Ok(__zr_value_150) => (Some(__zr_value_150), None), ::std::result::Result::Err(__zr_error_151) => (None, Some(__zr_error_151)) });
    if !(err_38).is_some() {
        println!("{}", (value_38).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_38).as_ref().unwrap())));
    }
    let (value_39, err_39) = (match (match <i32 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_152) => ::std::result::Result::Ok(__zr_tmp_152), ::std::result::Result::Err(__zr_tmp_153) => ::std::result::Result::Err(ZrError::from(__zr_tmp_153.to_string())) }) { ::std::result::Result::Ok(__zr_value_154) => (Some(__zr_value_154), None), ::std::result::Result::Err(__zr_error_155) => (None, Some(__zr_error_155)) });
    if !(err_39).is_some() {
        println!("{}", (value_39).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_39).as_ref().unwrap())));
    }
    let (value_40, err_40) = (match (match <i64 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_156) => ::std::result::Result::Ok(__zr_tmp_156), ::std::result::Result::Err(__zr_tmp_157) => ::std::result::Result::Err(ZrError::from(__zr_tmp_157.to_string())) }) { ::std::result::Result::Ok(__zr_value_158) => (Some(__zr_value_158), None), ::std::result::Result::Err(__zr_error_159) => (None, Some(__zr_error_159)) });
    if !(err_40).is_some() {
        println!("{}", (value_40).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_40).as_ref().unwrap())));
    }
    let (value_41, err_41) = (match (match <i128 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_160) => ::std::result::Result::Ok(__zr_tmp_160), ::std::result::Result::Err(__zr_tmp_161) => ::std::result::Result::Err(ZrError::from(__zr_tmp_161.to_string())) }) { ::std::result::Result::Ok(__zr_value_162) => (Some(__zr_value_162), None), ::std::result::Result::Err(__zr_error_163) => (None, Some(__zr_error_163)) });
    if !(err_41).is_some() {
        println!("{}", (value_41).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_41).as_ref().unwrap())));
    }
    let (value_42, err_42) = (match (match <isize as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_164) => ::std::result::Result::Ok(__zr_tmp_164), ::std::result::Result::Err(__zr_tmp_165) => ::std::result::Result::Err(ZrError::from(__zr_tmp_165.to_string())) }) { ::std::result::Result::Ok(__zr_value_166) => (Some(__zr_value_166), None), ::std::result::Result::Err(__zr_error_167) => (None, Some(__zr_error_167)) });
    if !(err_42).is_some() {
        println!("{}", (value_42).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_42).as_ref().unwrap())));
    }
    let (value_43, err_43) = (match (match <u8 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_168) => ::std::result::Result::Ok(__zr_tmp_168), ::std::result::Result::Err(__zr_tmp_169) => ::std::result::Result::Err(ZrError::from(__zr_tmp_169.to_string())) }) { ::std::result::Result::Ok(__zr_value_170) => (Some(__zr_value_170), None), ::std::result::Result::Err(__zr_error_171) => (None, Some(__zr_error_171)) });
    if !(err_43).is_some() {
        println!("{}", (value_43).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_43).as_ref().unwrap())));
    }
    let (value_44, err_44) = (match (match <u16 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_172) => ::std::result::Result::Ok(__zr_tmp_172), ::std::result::Result::Err(__zr_tmp_173) => ::std::result::Result::Err(ZrError::from(__zr_tmp_173.to_string())) }) { ::std::result::Result::Ok(__zr_value_174) => (Some(__zr_value_174), None), ::std::result::Result::Err(__zr_error_175) => (None, Some(__zr_error_175)) });
    if !(err_44).is_some() {
        println!("{}", (value_44).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_44).as_ref().unwrap())));
    }
    let (value_45, err_45) = (match (match <u32 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_176) => ::std::result::Result::Ok(__zr_tmp_176), ::std::result::Result::Err(__zr_tmp_177) => ::std::result::Result::Err(ZrError::from(__zr_tmp_177.to_string())) }) { ::std::result::Result::Ok(__zr_value_178) => (Some(__zr_value_178), None), ::std::result::Result::Err(__zr_error_179) => (None, Some(__zr_error_179)) });
    if !(err_45).is_some() {
        println!("{}", (value_45).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_45).as_ref().unwrap())));
    }
    let (value_46, err_46) = (match (match <u64 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_180) => ::std::result::Result::Ok(__zr_tmp_180), ::std::result::Result::Err(__zr_tmp_181) => ::std::result::Result::Err(ZrError::from(__zr_tmp_181.to_string())) }) { ::std::result::Result::Ok(__zr_value_182) => (Some(__zr_value_182), None), ::std::result::Result::Err(__zr_error_183) => (None, Some(__zr_error_183)) });
    if !(err_46).is_some() {
        println!("{}", (value_46).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_46).as_ref().unwrap())));
    }
    let (value_47, err_47) = (match (match <u128 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_184) => ::std::result::Result::Ok(__zr_tmp_184), ::std::result::Result::Err(__zr_tmp_185) => ::std::result::Result::Err(ZrError::from(__zr_tmp_185.to_string())) }) { ::std::result::Result::Ok(__zr_value_186) => (Some(__zr_value_186), None), ::std::result::Result::Err(__zr_error_187) => (None, Some(__zr_error_187)) });
    if !(err_47).is_some() {
        println!("{}", (value_47).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_47).as_ref().unwrap())));
    }
    let (value_48, err_48) = (match (match <usize as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_188) => ::std::result::Result::Ok(__zr_tmp_188), ::std::result::Result::Err(__zr_tmp_189) => ::std::result::Result::Err(ZrError::from(__zr_tmp_189.to_string())) }) { ::std::result::Result::Ok(__zr_value_190) => (Some(__zr_value_190), None), ::std::result::Result::Err(__zr_error_191) => (None, Some(__zr_error_191)) });
    if !(err_48).is_some() {
        println!("{}", (value_48).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_48).as_ref().unwrap())));
    }
    let n_i128: i128 = 7i128;
    let (value_49, err_49) = (match (match <i8 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_192) => ::std::result::Result::Ok(__zr_tmp_192), ::std::result::Result::Err(__zr_tmp_193) => ::std::result::Result::Err(ZrError::from(__zr_tmp_193.to_string())) }) { ::std::result::Result::Ok(__zr_value_194) => (Some(__zr_value_194), None), ::std::result::Result::Err(__zr_error_195) => (None, Some(__zr_error_195)) });
    if !(err_49).is_some() {
        println!("{}", (value_49).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_49).as_ref().unwrap())));
    }
    let (value_50, err_50) = (match (match <i16 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_196) => ::std::result::Result::Ok(__zr_tmp_196), ::std::result::Result::Err(__zr_tmp_197) => ::std::result::Result::Err(ZrError::from(__zr_tmp_197.to_string())) }) { ::std::result::Result::Ok(__zr_value_198) => (Some(__zr_value_198), None), ::std::result::Result::Err(__zr_error_199) => (None, Some(__zr_error_199)) });
    if !(err_50).is_some() {
        println!("{}", (value_50).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_50).as_ref().unwrap())));
    }
    let (value_51, err_51) = (match (match <i32 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_200) => ::std::result::Result::Ok(__zr_tmp_200), ::std::result::Result::Err(__zr_tmp_201) => ::std::result::Result::Err(ZrError::from(__zr_tmp_201.to_string())) }) { ::std::result::Result::Ok(__zr_value_202) => (Some(__zr_value_202), None), ::std::result::Result::Err(__zr_error_203) => (None, Some(__zr_error_203)) });
    if !(err_51).is_some() {
        println!("{}", (value_51).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_51).as_ref().unwrap())));
    }
    let (value_52, err_52) = (match (match <i64 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_204) => ::std::result::Result::Ok(__zr_tmp_204), ::std::result::Result::Err(__zr_tmp_205) => ::std::result::Result::Err(ZrError::from(__zr_tmp_205.to_string())) }) { ::std::result::Result::Ok(__zr_value_206) => (Some(__zr_value_206), None), ::std::result::Result::Err(__zr_error_207) => (None, Some(__zr_error_207)) });
    if !(err_52).is_some() {
        println!("{}", (value_52).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_52).as_ref().unwrap())));
    }
    let (value_53, err_53) = (match (match <i128 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_208) => ::std::result::Result::Ok(__zr_tmp_208), ::std::result::Result::Err(__zr_tmp_209) => ::std::result::Result::Err(ZrError::from(__zr_tmp_209.to_string())) }) { ::std::result::Result::Ok(__zr_value_210) => (Some(__zr_value_210), None), ::std::result::Result::Err(__zr_error_211) => (None, Some(__zr_error_211)) });
    if !(err_53).is_some() {
        println!("{}", (value_53).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_53).as_ref().unwrap())));
    }
    let (value_54, err_54) = (match (match <isize as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_212) => ::std::result::Result::Ok(__zr_tmp_212), ::std::result::Result::Err(__zr_tmp_213) => ::std::result::Result::Err(ZrError::from(__zr_tmp_213.to_string())) }) { ::std::result::Result::Ok(__zr_value_214) => (Some(__zr_value_214), None), ::std::result::Result::Err(__zr_error_215) => (None, Some(__zr_error_215)) });
    if !(err_54).is_some() {
        println!("{}", (value_54).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_54).as_ref().unwrap())));
    }
    let (value_55, err_55) = (match (match <u8 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_216) => ::std::result::Result::Ok(__zr_tmp_216), ::std::result::Result::Err(__zr_tmp_217) => ::std::result::Result::Err(ZrError::from(__zr_tmp_217.to_string())) }) { ::std::result::Result::Ok(__zr_value_218) => (Some(__zr_value_218), None), ::std::result::Result::Err(__zr_error_219) => (None, Some(__zr_error_219)) });
    if !(err_55).is_some() {
        println!("{}", (value_55).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_55).as_ref().unwrap())));
    }
    let (value_56, err_56) = (match (match <u16 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_220) => ::std::result::Result::Ok(__zr_tmp_220), ::std::result::Result::Err(__zr_tmp_221) => ::std::result::Result::Err(ZrError::from(__zr_tmp_221.to_string())) }) { ::std::result::Result::Ok(__zr_value_222) => (Some(__zr_value_222), None), ::std::result::Result::Err(__zr_error_223) => (None, Some(__zr_error_223)) });
    if !(err_56).is_some() {
        println!("{}", (value_56).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_56).as_ref().unwrap())));
    }
    let (value_57, err_57) = (match (match <u32 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_224) => ::std::result::Result::Ok(__zr_tmp_224), ::std::result::Result::Err(__zr_tmp_225) => ::std::result::Result::Err(ZrError::from(__zr_tmp_225.to_string())) }) { ::std::result::Result::Ok(__zr_value_226) => (Some(__zr_value_226), None), ::std::result::Result::Err(__zr_error_227) => (None, Some(__zr_error_227)) });
    if !(err_57).is_some() {
        println!("{}", (value_57).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_57).as_ref().unwrap())));
    }
    let (value_58, err_58) = (match (match <u64 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_228) => ::std::result::Result::Ok(__zr_tmp_228), ::std::result::Result::Err(__zr_tmp_229) => ::std::result::Result::Err(ZrError::from(__zr_tmp_229.to_string())) }) { ::std::result::Result::Ok(__zr_value_230) => (Some(__zr_value_230), None), ::std::result::Result::Err(__zr_error_231) => (None, Some(__zr_error_231)) });
    if !(err_58).is_some() {
        println!("{}", (value_58).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_58).as_ref().unwrap())));
    }
    let (value_59, err_59) = (match (match <u128 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_232) => ::std::result::Result::Ok(__zr_tmp_232), ::std::result::Result::Err(__zr_tmp_233) => ::std::result::Result::Err(ZrError::from(__zr_tmp_233.to_string())) }) { ::std::result::Result::Ok(__zr_value_234) => (Some(__zr_value_234), None), ::std::result::Result::Err(__zr_error_235) => (None, Some(__zr_error_235)) });
    if !(err_59).is_some() {
        println!("{}", (value_59).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_59).as_ref().unwrap())));
    }
    let (value_60, err_60) = (match (match <usize as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_236) => ::std::result::Result::Ok(__zr_tmp_236), ::std::result::Result::Err(__zr_tmp_237) => ::std::result::Result::Err(ZrError::from(__zr_tmp_237.to_string())) }) { ::std::result::Result::Ok(__zr_value_238) => (Some(__zr_value_238), None), ::std::result::Result::Err(__zr_error_239) => (None, Some(__zr_error_239)) });
    if !(err_60).is_some() {
        println!("{}", (value_60).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_60).as_ref().unwrap())));
    }
    let n_isize: isize = 7isize;
    let (value_61, err_61) = (match (match <i8 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_240) => ::std::result::Result::Ok(__zr_tmp_240), ::std::result::Result::Err(__zr_tmp_241) => ::std::result::Result::Err(ZrError::from(__zr_tmp_241.to_string())) }) { ::std::result::Result::Ok(__zr_value_242) => (Some(__zr_value_242), None), ::std::result::Result::Err(__zr_error_243) => (None, Some(__zr_error_243)) });
    if !(err_61).is_some() {
        println!("{}", (value_61).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_61).as_ref().unwrap())));
    }
    let (value_62, err_62) = (match (match <i16 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_244) => ::std::result::Result::Ok(__zr_tmp_244), ::std::result::Result::Err(__zr_tmp_245) => ::std::result::Result::Err(ZrError::from(__zr_tmp_245.to_string())) }) { ::std::result::Result::Ok(__zr_value_246) => (Some(__zr_value_246), None), ::std::result::Result::Err(__zr_error_247) => (None, Some(__zr_error_247)) });
    if !(err_62).is_some() {
        println!("{}", (value_62).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_62).as_ref().unwrap())));
    }
    let (value_63, err_63) = (match (match <i32 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_248) => ::std::result::Result::Ok(__zr_tmp_248), ::std::result::Result::Err(__zr_tmp_249) => ::std::result::Result::Err(ZrError::from(__zr_tmp_249.to_string())) }) { ::std::result::Result::Ok(__zr_value_250) => (Some(__zr_value_250), None), ::std::result::Result::Err(__zr_error_251) => (None, Some(__zr_error_251)) });
    if !(err_63).is_some() {
        println!("{}", (value_63).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_63).as_ref().unwrap())));
    }
    let (value_64, err_64) = (match (match <i64 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_252) => ::std::result::Result::Ok(__zr_tmp_252), ::std::result::Result::Err(__zr_tmp_253) => ::std::result::Result::Err(ZrError::from(__zr_tmp_253.to_string())) }) { ::std::result::Result::Ok(__zr_value_254) => (Some(__zr_value_254), None), ::std::result::Result::Err(__zr_error_255) => (None, Some(__zr_error_255)) });
    if !(err_64).is_some() {
        println!("{}", (value_64).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_64).as_ref().unwrap())));
    }
    let (value_65, err_65) = (match (match <i128 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_256) => ::std::result::Result::Ok(__zr_tmp_256), ::std::result::Result::Err(__zr_tmp_257) => ::std::result::Result::Err(ZrError::from(__zr_tmp_257.to_string())) }) { ::std::result::Result::Ok(__zr_value_258) => (Some(__zr_value_258), None), ::std::result::Result::Err(__zr_error_259) => (None, Some(__zr_error_259)) });
    if !(err_65).is_some() {
        println!("{}", (value_65).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_65).as_ref().unwrap())));
    }
    let (value_66, err_66) = (match (match <isize as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_260) => ::std::result::Result::Ok(__zr_tmp_260), ::std::result::Result::Err(__zr_tmp_261) => ::std::result::Result::Err(ZrError::from(__zr_tmp_261.to_string())) }) { ::std::result::Result::Ok(__zr_value_262) => (Some(__zr_value_262), None), ::std::result::Result::Err(__zr_error_263) => (None, Some(__zr_error_263)) });
    if !(err_66).is_some() {
        println!("{}", (value_66).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_66).as_ref().unwrap())));
    }
    let (value_67, err_67) = (match (match <u8 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_264) => ::std::result::Result::Ok(__zr_tmp_264), ::std::result::Result::Err(__zr_tmp_265) => ::std::result::Result::Err(ZrError::from(__zr_tmp_265.to_string())) }) { ::std::result::Result::Ok(__zr_value_266) => (Some(__zr_value_266), None), ::std::result::Result::Err(__zr_error_267) => (None, Some(__zr_error_267)) });
    if !(err_67).is_some() {
        println!("{}", (value_67).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_67).as_ref().unwrap())));
    }
    let (value_68, err_68) = (match (match <u16 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_268) => ::std::result::Result::Ok(__zr_tmp_268), ::std::result::Result::Err(__zr_tmp_269) => ::std::result::Result::Err(ZrError::from(__zr_tmp_269.to_string())) }) { ::std::result::Result::Ok(__zr_value_270) => (Some(__zr_value_270), None), ::std::result::Result::Err(__zr_error_271) => (None, Some(__zr_error_271)) });
    if !(err_68).is_some() {
        println!("{}", (value_68).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_68).as_ref().unwrap())));
    }
    let (value_69, err_69) = (match (match <u32 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_272) => ::std::result::Result::Ok(__zr_tmp_272), ::std::result::Result::Err(__zr_tmp_273) => ::std::result::Result::Err(ZrError::from(__zr_tmp_273.to_string())) }) { ::std::result::Result::Ok(__zr_value_274) => (Some(__zr_value_274), None), ::std::result::Result::Err(__zr_error_275) => (None, Some(__zr_error_275)) });
    if !(err_69).is_some() {
        println!("{}", (value_69).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_69).as_ref().unwrap())));
    }
    let (value_70, err_70) = (match (match <u64 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_276) => ::std::result::Result::Ok(__zr_tmp_276), ::std::result::Result::Err(__zr_tmp_277) => ::std::result::Result::Err(ZrError::from(__zr_tmp_277.to_string())) }) { ::std::result::Result::Ok(__zr_value_278) => (Some(__zr_value_278), None), ::std::result::Result::Err(__zr_error_279) => (None, Some(__zr_error_279)) });
    if !(err_70).is_some() {
        println!("{}", (value_70).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_70).as_ref().unwrap())));
    }
    let (value_71, err_71) = (match (match <u128 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_280) => ::std::result::Result::Ok(__zr_tmp_280), ::std::result::Result::Err(__zr_tmp_281) => ::std::result::Result::Err(ZrError::from(__zr_tmp_281.to_string())) }) { ::std::result::Result::Ok(__zr_value_282) => (Some(__zr_value_282), None), ::std::result::Result::Err(__zr_error_283) => (None, Some(__zr_error_283)) });
    if !(err_71).is_some() {
        println!("{}", (value_71).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_71).as_ref().unwrap())));
    }
    let (value_72, err_72) = (match (match <usize as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_284) => ::std::result::Result::Ok(__zr_tmp_284), ::std::result::Result::Err(__zr_tmp_285) => ::std::result::Result::Err(ZrError::from(__zr_tmp_285.to_string())) }) { ::std::result::Result::Ok(__zr_value_286) => (Some(__zr_value_286), None), ::std::result::Result::Err(__zr_error_287) => (None, Some(__zr_error_287)) });
    if !(err_72).is_some() {
        println!("{}", (value_72).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_72).as_ref().unwrap())));
    }
    let n_u8: u8 = 7u8;
    let (value_73, err_73) = (match (match <i8 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_288) => ::std::result::Result::Ok(__zr_tmp_288), ::std::result::Result::Err(__zr_tmp_289) => ::std::result::Result::Err(ZrError::from(__zr_tmp_289.to_string())) }) { ::std::result::Result::Ok(__zr_value_290) => (Some(__zr_value_290), None), ::std::result::Result::Err(__zr_error_291) => (None, Some(__zr_error_291)) });
    if !(err_73).is_some() {
        println!("{}", (value_73).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_73).as_ref().unwrap())));
    }
    let (value_74, err_74) = (match (match <i16 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_292) => ::std::result::Result::Ok(__zr_tmp_292), ::std::result::Result::Err(__zr_tmp_293) => ::std::result::Result::Err(ZrError::from(__zr_tmp_293.to_string())) }) { ::std::result::Result::Ok(__zr_value_294) => (Some(__zr_value_294), None), ::std::result::Result::Err(__zr_error_295) => (None, Some(__zr_error_295)) });
    if !(err_74).is_some() {
        println!("{}", (value_74).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_74).as_ref().unwrap())));
    }
    let (value_75, err_75) = (match (match <i32 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_296) => ::std::result::Result::Ok(__zr_tmp_296), ::std::result::Result::Err(__zr_tmp_297) => ::std::result::Result::Err(ZrError::from(__zr_tmp_297.to_string())) }) { ::std::result::Result::Ok(__zr_value_298) => (Some(__zr_value_298), None), ::std::result::Result::Err(__zr_error_299) => (None, Some(__zr_error_299)) });
    if !(err_75).is_some() {
        println!("{}", (value_75).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_75).as_ref().unwrap())));
    }
    let (value_76, err_76) = (match (match <i64 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_300) => ::std::result::Result::Ok(__zr_tmp_300), ::std::result::Result::Err(__zr_tmp_301) => ::std::result::Result::Err(ZrError::from(__zr_tmp_301.to_string())) }) { ::std::result::Result::Ok(__zr_value_302) => (Some(__zr_value_302), None), ::std::result::Result::Err(__zr_error_303) => (None, Some(__zr_error_303)) });
    if !(err_76).is_some() {
        println!("{}", (value_76).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_76).as_ref().unwrap())));
    }
    let (value_77, err_77) = (match (match <i128 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_304) => ::std::result::Result::Ok(__zr_tmp_304), ::std::result::Result::Err(__zr_tmp_305) => ::std::result::Result::Err(ZrError::from(__zr_tmp_305.to_string())) }) { ::std::result::Result::Ok(__zr_value_306) => (Some(__zr_value_306), None), ::std::result::Result::Err(__zr_error_307) => (None, Some(__zr_error_307)) });
    if !(err_77).is_some() {
        println!("{}", (value_77).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_77).as_ref().unwrap())));
    }
    let (value_78, err_78) = (match (match <isize as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_308) => ::std::result::Result::Ok(__zr_tmp_308), ::std::result::Result::Err(__zr_tmp_309) => ::std::result::Result::Err(ZrError::from(__zr_tmp_309.to_string())) }) { ::std::result::Result::Ok(__zr_value_310) => (Some(__zr_value_310), None), ::std::result::Result::Err(__zr_error_311) => (None, Some(__zr_error_311)) });
    if !(err_78).is_some() {
        println!("{}", (value_78).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_78).as_ref().unwrap())));
    }
    let (value_79, err_79) = (match (match <u8 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_312) => ::std::result::Result::Ok(__zr_tmp_312), ::std::result::Result::Err(__zr_tmp_313) => ::std::result::Result::Err(ZrError::from(__zr_tmp_313.to_string())) }) { ::std::result::Result::Ok(__zr_value_314) => (Some(__zr_value_314), None), ::std::result::Result::Err(__zr_error_315) => (None, Some(__zr_error_315)) });
    if !(err_79).is_some() {
        println!("{}", (value_79).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_79).as_ref().unwrap())));
    }
    let (value_80, err_80) = (match (match <u16 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_316) => ::std::result::Result::Ok(__zr_tmp_316), ::std::result::Result::Err(__zr_tmp_317) => ::std::result::Result::Err(ZrError::from(__zr_tmp_317.to_string())) }) { ::std::result::Result::Ok(__zr_value_318) => (Some(__zr_value_318), None), ::std::result::Result::Err(__zr_error_319) => (None, Some(__zr_error_319)) });
    if !(err_80).is_some() {
        println!("{}", (value_80).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_80).as_ref().unwrap())));
    }
    let (value_81, err_81) = (match (match <u32 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_320) => ::std::result::Result::Ok(__zr_tmp_320), ::std::result::Result::Err(__zr_tmp_321) => ::std::result::Result::Err(ZrError::from(__zr_tmp_321.to_string())) }) { ::std::result::Result::Ok(__zr_value_322) => (Some(__zr_value_322), None), ::std::result::Result::Err(__zr_error_323) => (None, Some(__zr_error_323)) });
    if !(err_81).is_some() {
        println!("{}", (value_81).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_81).as_ref().unwrap())));
    }
    let (value_82, err_82) = (match (match <u64 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_324) => ::std::result::Result::Ok(__zr_tmp_324), ::std::result::Result::Err(__zr_tmp_325) => ::std::result::Result::Err(ZrError::from(__zr_tmp_325.to_string())) }) { ::std::result::Result::Ok(__zr_value_326) => (Some(__zr_value_326), None), ::std::result::Result::Err(__zr_error_327) => (None, Some(__zr_error_327)) });
    if !(err_82).is_some() {
        println!("{}", (value_82).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_82).as_ref().unwrap())));
    }
    let (value_83, err_83) = (match (match <u128 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_328) => ::std::result::Result::Ok(__zr_tmp_328), ::std::result::Result::Err(__zr_tmp_329) => ::std::result::Result::Err(ZrError::from(__zr_tmp_329.to_string())) }) { ::std::result::Result::Ok(__zr_value_330) => (Some(__zr_value_330), None), ::std::result::Result::Err(__zr_error_331) => (None, Some(__zr_error_331)) });
    if !(err_83).is_some() {
        println!("{}", (value_83).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_83).as_ref().unwrap())));
    }
    let (value_84, err_84) = (match (match <usize as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_332) => ::std::result::Result::Ok(__zr_tmp_332), ::std::result::Result::Err(__zr_tmp_333) => ::std::result::Result::Err(ZrError::from(__zr_tmp_333.to_string())) }) { ::std::result::Result::Ok(__zr_value_334) => (Some(__zr_value_334), None), ::std::result::Result::Err(__zr_error_335) => (None, Some(__zr_error_335)) });
    if !(err_84).is_some() {
        println!("{}", (value_84).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_84).as_ref().unwrap())));
    }
    let n_u16: u16 = 7u16;
    let (value_85, err_85) = (match (match <i8 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_336) => ::std::result::Result::Ok(__zr_tmp_336), ::std::result::Result::Err(__zr_tmp_337) => ::std::result::Result::Err(ZrError::from(__zr_tmp_337.to_string())) }) { ::std::result::Result::Ok(__zr_value_338) => (Some(__zr_value_338), None), ::std::result::Result::Err(__zr_error_339) => (None, Some(__zr_error_339)) });
    if !(err_85).is_some() {
        println!("{}", (value_85).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_85).as_ref().unwrap())));
    }
    let (value_86, err_86) = (match (match <i16 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_340) => ::std::result::Result::Ok(__zr_tmp_340), ::std::result::Result::Err(__zr_tmp_341) => ::std::result::Result::Err(ZrError::from(__zr_tmp_341.to_string())) }) { ::std::result::Result::Ok(__zr_value_342) => (Some(__zr_value_342), None), ::std::result::Result::Err(__zr_error_343) => (None, Some(__zr_error_343)) });
    if !(err_86).is_some() {
        println!("{}", (value_86).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_86).as_ref().unwrap())));
    }
    let (value_87, err_87) = (match (match <i32 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_344) => ::std::result::Result::Ok(__zr_tmp_344), ::std::result::Result::Err(__zr_tmp_345) => ::std::result::Result::Err(ZrError::from(__zr_tmp_345.to_string())) }) { ::std::result::Result::Ok(__zr_value_346) => (Some(__zr_value_346), None), ::std::result::Result::Err(__zr_error_347) => (None, Some(__zr_error_347)) });
    if !(err_87).is_some() {
        println!("{}", (value_87).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_87).as_ref().unwrap())));
    }
    let (value_88, err_88) = (match (match <i64 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_348) => ::std::result::Result::Ok(__zr_tmp_348), ::std::result::Result::Err(__zr_tmp_349) => ::std::result::Result::Err(ZrError::from(__zr_tmp_349.to_string())) }) { ::std::result::Result::Ok(__zr_value_350) => (Some(__zr_value_350), None), ::std::result::Result::Err(__zr_error_351) => (None, Some(__zr_error_351)) });
    if !(err_88).is_some() {
        println!("{}", (value_88).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_88).as_ref().unwrap())));
    }
    let (value_89, err_89) = (match (match <i128 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_352) => ::std::result::Result::Ok(__zr_tmp_352), ::std::result::Result::Err(__zr_tmp_353) => ::std::result::Result::Err(ZrError::from(__zr_tmp_353.to_string())) }) { ::std::result::Result::Ok(__zr_value_354) => (Some(__zr_value_354), None), ::std::result::Result::Err(__zr_error_355) => (None, Some(__zr_error_355)) });
    if !(err_89).is_some() {
        println!("{}", (value_89).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_89).as_ref().unwrap())));
    }
    let (value_90, err_90) = (match (match <isize as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_356) => ::std::result::Result::Ok(__zr_tmp_356), ::std::result::Result::Err(__zr_tmp_357) => ::std::result::Result::Err(ZrError::from(__zr_tmp_357.to_string())) }) { ::std::result::Result::Ok(__zr_value_358) => (Some(__zr_value_358), None), ::std::result::Result::Err(__zr_error_359) => (None, Some(__zr_error_359)) });
    if !(err_90).is_some() {
        println!("{}", (value_90).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_90).as_ref().unwrap())));
    }
    let (value_91, err_91) = (match (match <u8 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_360) => ::std::result::Result::Ok(__zr_tmp_360), ::std::result::Result::Err(__zr_tmp_361) => ::std::result::Result::Err(ZrError::from(__zr_tmp_361.to_string())) }) { ::std::result::Result::Ok(__zr_value_362) => (Some(__zr_value_362), None), ::std::result::Result::Err(__zr_error_363) => (None, Some(__zr_error_363)) });
    if !(err_91).is_some() {
        println!("{}", (value_91).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_91).as_ref().unwrap())));
    }
    let (value_92, err_92) = (match (match <u16 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_364) => ::std::result::Result::Ok(__zr_tmp_364), ::std::result::Result::Err(__zr_tmp_365) => ::std::result::Result::Err(ZrError::from(__zr_tmp_365.to_string())) }) { ::std::result::Result::Ok(__zr_value_366) => (Some(__zr_value_366), None), ::std::result::Result::Err(__zr_error_367) => (None, Some(__zr_error_367)) });
    if !(err_92).is_some() {
        println!("{}", (value_92).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_92).as_ref().unwrap())));
    }
    let (value_93, err_93) = (match (match <u32 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_368) => ::std::result::Result::Ok(__zr_tmp_368), ::std::result::Result::Err(__zr_tmp_369) => ::std::result::Result::Err(ZrError::from(__zr_tmp_369.to_string())) }) { ::std::result::Result::Ok(__zr_value_370) => (Some(__zr_value_370), None), ::std::result::Result::Err(__zr_error_371) => (None, Some(__zr_error_371)) });
    if !(err_93).is_some() {
        println!("{}", (value_93).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_93).as_ref().unwrap())));
    }
    let (value_94, err_94) = (match (match <u64 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_372) => ::std::result::Result::Ok(__zr_tmp_372), ::std::result::Result::Err(__zr_tmp_373) => ::std::result::Result::Err(ZrError::from(__zr_tmp_373.to_string())) }) { ::std::result::Result::Ok(__zr_value_374) => (Some(__zr_value_374), None), ::std::result::Result::Err(__zr_error_375) => (None, Some(__zr_error_375)) });
    if !(err_94).is_some() {
        println!("{}", (value_94).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_94).as_ref().unwrap())));
    }
    let (value_95, err_95) = (match (match <u128 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_376) => ::std::result::Result::Ok(__zr_tmp_376), ::std::result::Result::Err(__zr_tmp_377) => ::std::result::Result::Err(ZrError::from(__zr_tmp_377.to_string())) }) { ::std::result::Result::Ok(__zr_value_378) => (Some(__zr_value_378), None), ::std::result::Result::Err(__zr_error_379) => (None, Some(__zr_error_379)) });
    if !(err_95).is_some() {
        println!("{}", (value_95).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_95).as_ref().unwrap())));
    }
    let (value_96, err_96) = (match (match <usize as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_380) => ::std::result::Result::Ok(__zr_tmp_380), ::std::result::Result::Err(__zr_tmp_381) => ::std::result::Result::Err(ZrError::from(__zr_tmp_381.to_string())) }) { ::std::result::Result::Ok(__zr_value_382) => (Some(__zr_value_382), None), ::std::result::Result::Err(__zr_error_383) => (None, Some(__zr_error_383)) });
    if !(err_96).is_some() {
        println!("{}", (value_96).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_96).as_ref().unwrap())));
    }
    let n_u32: u32 = 7u32;
    let (value_97, err_97) = (match (match <i8 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_384) => ::std::result::Result::Ok(__zr_tmp_384), ::std::result::Result::Err(__zr_tmp_385) => ::std::result::Result::Err(ZrError::from(__zr_tmp_385.to_string())) }) { ::std::result::Result::Ok(__zr_value_386) => (Some(__zr_value_386), None), ::std::result::Result::Err(__zr_error_387) => (None, Some(__zr_error_387)) });
    if !(err_97).is_some() {
        println!("{}", (value_97).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_97).as_ref().unwrap())));
    }
    let (value_98, err_98) = (match (match <i16 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_388) => ::std::result::Result::Ok(__zr_tmp_388), ::std::result::Result::Err(__zr_tmp_389) => ::std::result::Result::Err(ZrError::from(__zr_tmp_389.to_string())) }) { ::std::result::Result::Ok(__zr_value_390) => (Some(__zr_value_390), None), ::std::result::Result::Err(__zr_error_391) => (None, Some(__zr_error_391)) });
    if !(err_98).is_some() {
        println!("{}", (value_98).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_98).as_ref().unwrap())));
    }
    let (value_99, err_99) = (match (match <i32 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_392) => ::std::result::Result::Ok(__zr_tmp_392), ::std::result::Result::Err(__zr_tmp_393) => ::std::result::Result::Err(ZrError::from(__zr_tmp_393.to_string())) }) { ::std::result::Result::Ok(__zr_value_394) => (Some(__zr_value_394), None), ::std::result::Result::Err(__zr_error_395) => (None, Some(__zr_error_395)) });
    if !(err_99).is_some() {
        println!("{}", (value_99).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_99).as_ref().unwrap())));
    }
    let (value_100, err_100) = (match (match <i64 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_396) => ::std::result::Result::Ok(__zr_tmp_396), ::std::result::Result::Err(__zr_tmp_397) => ::std::result::Result::Err(ZrError::from(__zr_tmp_397.to_string())) }) { ::std::result::Result::Ok(__zr_value_398) => (Some(__zr_value_398), None), ::std::result::Result::Err(__zr_error_399) => (None, Some(__zr_error_399)) });
    if !(err_100).is_some() {
        println!("{}", (value_100).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_100).as_ref().unwrap())));
    }
    let (value_101, err_101) = (match (match <i128 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_400) => ::std::result::Result::Ok(__zr_tmp_400), ::std::result::Result::Err(__zr_tmp_401) => ::std::result::Result::Err(ZrError::from(__zr_tmp_401.to_string())) }) { ::std::result::Result::Ok(__zr_value_402) => (Some(__zr_value_402), None), ::std::result::Result::Err(__zr_error_403) => (None, Some(__zr_error_403)) });
    if !(err_101).is_some() {
        println!("{}", (value_101).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_101).as_ref().unwrap())));
    }
    let (value_102, err_102) = (match (match <isize as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_404) => ::std::result::Result::Ok(__zr_tmp_404), ::std::result::Result::Err(__zr_tmp_405) => ::std::result::Result::Err(ZrError::from(__zr_tmp_405.to_string())) }) { ::std::result::Result::Ok(__zr_value_406) => (Some(__zr_value_406), None), ::std::result::Result::Err(__zr_error_407) => (None, Some(__zr_error_407)) });
    if !(err_102).is_some() {
        println!("{}", (value_102).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_102).as_ref().unwrap())));
    }
    let (value_103, err_103) = (match (match <u8 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_408) => ::std::result::Result::Ok(__zr_tmp_408), ::std::result::Result::Err(__zr_tmp_409) => ::std::result::Result::Err(ZrError::from(__zr_tmp_409.to_string())) }) { ::std::result::Result::Ok(__zr_value_410) => (Some(__zr_value_410), None), ::std::result::Result::Err(__zr_error_411) => (None, Some(__zr_error_411)) });
    if !(err_103).is_some() {
        println!("{}", (value_103).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_103).as_ref().unwrap())));
    }
    let (value_104, err_104) = (match (match <u16 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_412) => ::std::result::Result::Ok(__zr_tmp_412), ::std::result::Result::Err(__zr_tmp_413) => ::std::result::Result::Err(ZrError::from(__zr_tmp_413.to_string())) }) { ::std::result::Result::Ok(__zr_value_414) => (Some(__zr_value_414), None), ::std::result::Result::Err(__zr_error_415) => (None, Some(__zr_error_415)) });
    if !(err_104).is_some() {
        println!("{}", (value_104).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_104).as_ref().unwrap())));
    }
    let (value_105, err_105) = (match (match <u32 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_416) => ::std::result::Result::Ok(__zr_tmp_416), ::std::result::Result::Err(__zr_tmp_417) => ::std::result::Result::Err(ZrError::from(__zr_tmp_417.to_string())) }) { ::std::result::Result::Ok(__zr_value_418) => (Some(__zr_value_418), None), ::std::result::Result::Err(__zr_error_419) => (None, Some(__zr_error_419)) });
    if !(err_105).is_some() {
        println!("{}", (value_105).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_105).as_ref().unwrap())));
    }
    let (value_106, err_106) = (match (match <u64 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_420) => ::std::result::Result::Ok(__zr_tmp_420), ::std::result::Result::Err(__zr_tmp_421) => ::std::result::Result::Err(ZrError::from(__zr_tmp_421.to_string())) }) { ::std::result::Result::Ok(__zr_value_422) => (Some(__zr_value_422), None), ::std::result::Result::Err(__zr_error_423) => (None, Some(__zr_error_423)) });
    if !(err_106).is_some() {
        println!("{}", (value_106).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_106).as_ref().unwrap())));
    }
    let (value_107, err_107) = (match (match <u128 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_424) => ::std::result::Result::Ok(__zr_tmp_424), ::std::result::Result::Err(__zr_tmp_425) => ::std::result::Result::Err(ZrError::from(__zr_tmp_425.to_string())) }) { ::std::result::Result::Ok(__zr_value_426) => (Some(__zr_value_426), None), ::std::result::Result::Err(__zr_error_427) => (None, Some(__zr_error_427)) });
    if !(err_107).is_some() {
        println!("{}", (value_107).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_107).as_ref().unwrap())));
    }
    let (value_108, err_108) = (match (match <usize as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_428) => ::std::result::Result::Ok(__zr_tmp_428), ::std::result::Result::Err(__zr_tmp_429) => ::std::result::Result::Err(ZrError::from(__zr_tmp_429.to_string())) }) { ::std::result::Result::Ok(__zr_value_430) => (Some(__zr_value_430), None), ::std::result::Result::Err(__zr_error_431) => (None, Some(__zr_error_431)) });
    if !(err_108).is_some() {
        println!("{}", (value_108).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_108).as_ref().unwrap())));
    }
    let n_u64: u64 = 7u64;
    let (value_109, err_109) = (match (match <i8 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_432) => ::std::result::Result::Ok(__zr_tmp_432), ::std::result::Result::Err(__zr_tmp_433) => ::std::result::Result::Err(ZrError::from(__zr_tmp_433.to_string())) }) { ::std::result::Result::Ok(__zr_value_434) => (Some(__zr_value_434), None), ::std::result::Result::Err(__zr_error_435) => (None, Some(__zr_error_435)) });
    if !(err_109).is_some() {
        println!("{}", (value_109).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_109).as_ref().unwrap())));
    }
    let (value_110, err_110) = (match (match <i16 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_436) => ::std::result::Result::Ok(__zr_tmp_436), ::std::result::Result::Err(__zr_tmp_437) => ::std::result::Result::Err(ZrError::from(__zr_tmp_437.to_string())) }) { ::std::result::Result::Ok(__zr_value_438) => (Some(__zr_value_438), None), ::std::result::Result::Err(__zr_error_439) => (None, Some(__zr_error_439)) });
    if !(err_110).is_some() {
        println!("{}", (value_110).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_110).as_ref().unwrap())));
    }
    let (value_111, err_111) = (match (match <i32 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_440) => ::std::result::Result::Ok(__zr_tmp_440), ::std::result::Result::Err(__zr_tmp_441) => ::std::result::Result::Err(ZrError::from(__zr_tmp_441.to_string())) }) { ::std::result::Result::Ok(__zr_value_442) => (Some(__zr_value_442), None), ::std::result::Result::Err(__zr_error_443) => (None, Some(__zr_error_443)) });
    if !(err_111).is_some() {
        println!("{}", (value_111).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_111).as_ref().unwrap())));
    }
    let (value_112, err_112) = (match (match <i64 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_444) => ::std::result::Result::Ok(__zr_tmp_444), ::std::result::Result::Err(__zr_tmp_445) => ::std::result::Result::Err(ZrError::from(__zr_tmp_445.to_string())) }) { ::std::result::Result::Ok(__zr_value_446) => (Some(__zr_value_446), None), ::std::result::Result::Err(__zr_error_447) => (None, Some(__zr_error_447)) });
    if !(err_112).is_some() {
        println!("{}", (value_112).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_112).as_ref().unwrap())));
    }
    let (value_113, err_113) = (match (match <i128 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_448) => ::std::result::Result::Ok(__zr_tmp_448), ::std::result::Result::Err(__zr_tmp_449) => ::std::result::Result::Err(ZrError::from(__zr_tmp_449.to_string())) }) { ::std::result::Result::Ok(__zr_value_450) => (Some(__zr_value_450), None), ::std::result::Result::Err(__zr_error_451) => (None, Some(__zr_error_451)) });
    if !(err_113).is_some() {
        println!("{}", (value_113).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_113).as_ref().unwrap())));
    }
    let (value_114, err_114) = (match (match <isize as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_452) => ::std::result::Result::Ok(__zr_tmp_452), ::std::result::Result::Err(__zr_tmp_453) => ::std::result::Result::Err(ZrError::from(__zr_tmp_453.to_string())) }) { ::std::result::Result::Ok(__zr_value_454) => (Some(__zr_value_454), None), ::std::result::Result::Err(__zr_error_455) => (None, Some(__zr_error_455)) });
    if !(err_114).is_some() {
        println!("{}", (value_114).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_114).as_ref().unwrap())));
    }
    let (value_115, err_115) = (match (match <u8 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_456) => ::std::result::Result::Ok(__zr_tmp_456), ::std::result::Result::Err(__zr_tmp_457) => ::std::result::Result::Err(ZrError::from(__zr_tmp_457.to_string())) }) { ::std::result::Result::Ok(__zr_value_458) => (Some(__zr_value_458), None), ::std::result::Result::Err(__zr_error_459) => (None, Some(__zr_error_459)) });
    if !(err_115).is_some() {
        println!("{}", (value_115).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_115).as_ref().unwrap())));
    }
    let (value_116, err_116) = (match (match <u16 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_460) => ::std::result::Result::Ok(__zr_tmp_460), ::std::result::Result::Err(__zr_tmp_461) => ::std::result::Result::Err(ZrError::from(__zr_tmp_461.to_string())) }) { ::std::result::Result::Ok(__zr_value_462) => (Some(__zr_value_462), None), ::std::result::Result::Err(__zr_error_463) => (None, Some(__zr_error_463)) });
    if !(err_116).is_some() {
        println!("{}", (value_116).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_116).as_ref().unwrap())));
    }
    let (value_117, err_117) = (match (match <u32 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_464) => ::std::result::Result::Ok(__zr_tmp_464), ::std::result::Result::Err(__zr_tmp_465) => ::std::result::Result::Err(ZrError::from(__zr_tmp_465.to_string())) }) { ::std::result::Result::Ok(__zr_value_466) => (Some(__zr_value_466), None), ::std::result::Result::Err(__zr_error_467) => (None, Some(__zr_error_467)) });
    if !(err_117).is_some() {
        println!("{}", (value_117).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_117).as_ref().unwrap())));
    }
    let (value_118, err_118) = (match (match <u64 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_468) => ::std::result::Result::Ok(__zr_tmp_468), ::std::result::Result::Err(__zr_tmp_469) => ::std::result::Result::Err(ZrError::from(__zr_tmp_469.to_string())) }) { ::std::result::Result::Ok(__zr_value_470) => (Some(__zr_value_470), None), ::std::result::Result::Err(__zr_error_471) => (None, Some(__zr_error_471)) });
    if !(err_118).is_some() {
        println!("{}", (value_118).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_118).as_ref().unwrap())));
    }
    let (value_119, err_119) = (match (match <u128 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_472) => ::std::result::Result::Ok(__zr_tmp_472), ::std::result::Result::Err(__zr_tmp_473) => ::std::result::Result::Err(ZrError::from(__zr_tmp_473.to_string())) }) { ::std::result::Result::Ok(__zr_value_474) => (Some(__zr_value_474), None), ::std::result::Result::Err(__zr_error_475) => (None, Some(__zr_error_475)) });
    if !(err_119).is_some() {
        println!("{}", (value_119).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_119).as_ref().unwrap())));
    }
    let (value_120, err_120) = (match (match <usize as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_476) => ::std::result::Result::Ok(__zr_tmp_476), ::std::result::Result::Err(__zr_tmp_477) => ::std::result::Result::Err(ZrError::from(__zr_tmp_477.to_string())) }) { ::std::result::Result::Ok(__zr_value_478) => (Some(__zr_value_478), None), ::std::result::Result::Err(__zr_error_479) => (None, Some(__zr_error_479)) });
    if !(err_120).is_some() {
        println!("{}", (value_120).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_120).as_ref().unwrap())));
    }
    let n_u128: u128 = 7u128;
    let (value_121, err_121) = (match (match <i8 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_480) => ::std::result::Result::Ok(__zr_tmp_480), ::std::result::Result::Err(__zr_tmp_481) => ::std::result::Result::Err(ZrError::from(__zr_tmp_481.to_string())) }) { ::std::result::Result::Ok(__zr_value_482) => (Some(__zr_value_482), None), ::std::result::Result::Err(__zr_error_483) => (None, Some(__zr_error_483)) });
    if !(err_121).is_some() {
        println!("{}", (value_121).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_121).as_ref().unwrap())));
    }
    let (value_122, err_122) = (match (match <i16 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_484) => ::std::result::Result::Ok(__zr_tmp_484), ::std::result::Result::Err(__zr_tmp_485) => ::std::result::Result::Err(ZrError::from(__zr_tmp_485.to_string())) }) { ::std::result::Result::Ok(__zr_value_486) => (Some(__zr_value_486), None), ::std::result::Result::Err(__zr_error_487) => (None, Some(__zr_error_487)) });
    if !(err_122).is_some() {
        println!("{}", (value_122).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_122).as_ref().unwrap())));
    }
    let (value_123, err_123) = (match (match <i32 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_488) => ::std::result::Result::Ok(__zr_tmp_488), ::std::result::Result::Err(__zr_tmp_489) => ::std::result::Result::Err(ZrError::from(__zr_tmp_489.to_string())) }) { ::std::result::Result::Ok(__zr_value_490) => (Some(__zr_value_490), None), ::std::result::Result::Err(__zr_error_491) => (None, Some(__zr_error_491)) });
    if !(err_123).is_some() {
        println!("{}", (value_123).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_123).as_ref().unwrap())));
    }
    let (value_124, err_124) = (match (match <i64 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_492) => ::std::result::Result::Ok(__zr_tmp_492), ::std::result::Result::Err(__zr_tmp_493) => ::std::result::Result::Err(ZrError::from(__zr_tmp_493.to_string())) }) { ::std::result::Result::Ok(__zr_value_494) => (Some(__zr_value_494), None), ::std::result::Result::Err(__zr_error_495) => (None, Some(__zr_error_495)) });
    if !(err_124).is_some() {
        println!("{}", (value_124).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_124).as_ref().unwrap())));
    }
    let (value_125, err_125) = (match (match <i128 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_496) => ::std::result::Result::Ok(__zr_tmp_496), ::std::result::Result::Err(__zr_tmp_497) => ::std::result::Result::Err(ZrError::from(__zr_tmp_497.to_string())) }) { ::std::result::Result::Ok(__zr_value_498) => (Some(__zr_value_498), None), ::std::result::Result::Err(__zr_error_499) => (None, Some(__zr_error_499)) });
    if !(err_125).is_some() {
        println!("{}", (value_125).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_125).as_ref().unwrap())));
    }
    let (value_126, err_126) = (match (match <isize as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_500) => ::std::result::Result::Ok(__zr_tmp_500), ::std::result::Result::Err(__zr_tmp_501) => ::std::result::Result::Err(ZrError::from(__zr_tmp_501.to_string())) }) { ::std::result::Result::Ok(__zr_value_502) => (Some(__zr_value_502), None), ::std::result::Result::Err(__zr_error_503) => (None, Some(__zr_error_503)) });
    if !(err_126).is_some() {
        println!("{}", (value_126).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_126).as_ref().unwrap())));
    }
    let (value_127, err_127) = (match (match <u8 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_504) => ::std::result::Result::Ok(__zr_tmp_504), ::std::result::Result::Err(__zr_tmp_505) => ::std::result::Result::Err(ZrError::from(__zr_tmp_505.to_string())) }) { ::std::result::Result::Ok(__zr_value_506) => (Some(__zr_value_506), None), ::std::result::Result::Err(__zr_error_507) => (None, Some(__zr_error_507)) });
    if !(err_127).is_some() {
        println!("{}", (value_127).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_127).as_ref().unwrap())));
    }
    let (value_128, err_128) = (match (match <u16 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_508) => ::std::result::Result::Ok(__zr_tmp_508), ::std::result::Result::Err(__zr_tmp_509) => ::std::result::Result::Err(ZrError::from(__zr_tmp_509.to_string())) }) { ::std::result::Result::Ok(__zr_value_510) => (Some(__zr_value_510), None), ::std::result::Result::Err(__zr_error_511) => (None, Some(__zr_error_511)) });
    if !(err_128).is_some() {
        println!("{}", (value_128).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_128).as_ref().unwrap())));
    }
    let (value_129, err_129) = (match (match <u32 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_512) => ::std::result::Result::Ok(__zr_tmp_512), ::std::result::Result::Err(__zr_tmp_513) => ::std::result::Result::Err(ZrError::from(__zr_tmp_513.to_string())) }) { ::std::result::Result::Ok(__zr_value_514) => (Some(__zr_value_514), None), ::std::result::Result::Err(__zr_error_515) => (None, Some(__zr_error_515)) });
    if !(err_129).is_some() {
        println!("{}", (value_129).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_129).as_ref().unwrap())));
    }
    let (value_130, err_130) = (match (match <u64 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_516) => ::std::result::Result::Ok(__zr_tmp_516), ::std::result::Result::Err(__zr_tmp_517) => ::std::result::Result::Err(ZrError::from(__zr_tmp_517.to_string())) }) { ::std::result::Result::Ok(__zr_value_518) => (Some(__zr_value_518), None), ::std::result::Result::Err(__zr_error_519) => (None, Some(__zr_error_519)) });
    if !(err_130).is_some() {
        println!("{}", (value_130).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_130).as_ref().unwrap())));
    }
    let (value_131, err_131) = (match (match <u128 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_520) => ::std::result::Result::Ok(__zr_tmp_520), ::std::result::Result::Err(__zr_tmp_521) => ::std::result::Result::Err(ZrError::from(__zr_tmp_521.to_string())) }) { ::std::result::Result::Ok(__zr_value_522) => (Some(__zr_value_522), None), ::std::result::Result::Err(__zr_error_523) => (None, Some(__zr_error_523)) });
    if !(err_131).is_some() {
        println!("{}", (value_131).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_131).as_ref().unwrap())));
    }
    let (value_132, err_132) = (match (match <usize as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_524) => ::std::result::Result::Ok(__zr_tmp_524), ::std::result::Result::Err(__zr_tmp_525) => ::std::result::Result::Err(ZrError::from(__zr_tmp_525.to_string())) }) { ::std::result::Result::Ok(__zr_value_526) => (Some(__zr_value_526), None), ::std::result::Result::Err(__zr_error_527) => (None, Some(__zr_error_527)) });
    if !(err_132).is_some() {
        println!("{}", (value_132).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_132).as_ref().unwrap())));
    }
    let n_usize: usize = 7usize;
    let (value_133, err_133) = (match (match <i8 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_528) => ::std::result::Result::Ok(__zr_tmp_528), ::std::result::Result::Err(__zr_tmp_529) => ::std::result::Result::Err(ZrError::from(__zr_tmp_529.to_string())) }) { ::std::result::Result::Ok(__zr_value_530) => (Some(__zr_value_530), None), ::std::result::Result::Err(__zr_error_531) => (None, Some(__zr_error_531)) });
    if !(err_133).is_some() {
        println!("{}", (value_133).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_133).as_ref().unwrap())));
    }
    let (value_134, err_134) = (match (match <i16 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_532) => ::std::result::Result::Ok(__zr_tmp_532), ::std::result::Result::Err(__zr_tmp_533) => ::std::result::Result::Err(ZrError::from(__zr_tmp_533.to_string())) }) { ::std::result::Result::Ok(__zr_value_534) => (Some(__zr_value_534), None), ::std::result::Result::Err(__zr_error_535) => (None, Some(__zr_error_535)) });
    if !(err_134).is_some() {
        println!("{}", (value_134).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_134).as_ref().unwrap())));
    }
    let (value_135, err_135) = (match (match <i32 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_536) => ::std::result::Result::Ok(__zr_tmp_536), ::std::result::Result::Err(__zr_tmp_537) => ::std::result::Result::Err(ZrError::from(__zr_tmp_537.to_string())) }) { ::std::result::Result::Ok(__zr_value_538) => (Some(__zr_value_538), None), ::std::result::Result::Err(__zr_error_539) => (None, Some(__zr_error_539)) });
    if !(err_135).is_some() {
        println!("{}", (value_135).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_135).as_ref().unwrap())));
    }
    let (value_136, err_136) = (match (match <i64 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_540) => ::std::result::Result::Ok(__zr_tmp_540), ::std::result::Result::Err(__zr_tmp_541) => ::std::result::Result::Err(ZrError::from(__zr_tmp_541.to_string())) }) { ::std::result::Result::Ok(__zr_value_542) => (Some(__zr_value_542), None), ::std::result::Result::Err(__zr_error_543) => (None, Some(__zr_error_543)) });
    if !(err_136).is_some() {
        println!("{}", (value_136).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_136).as_ref().unwrap())));
    }
    let (value_137, err_137) = (match (match <i128 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_544) => ::std::result::Result::Ok(__zr_tmp_544), ::std::result::Result::Err(__zr_tmp_545) => ::std::result::Result::Err(ZrError::from(__zr_tmp_545.to_string())) }) { ::std::result::Result::Ok(__zr_value_546) => (Some(__zr_value_546), None), ::std::result::Result::Err(__zr_error_547) => (None, Some(__zr_error_547)) });
    if !(err_137).is_some() {
        println!("{}", (value_137).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_137).as_ref().unwrap())));
    }
    let (value_138, err_138) = (match (match <isize as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_548) => ::std::result::Result::Ok(__zr_tmp_548), ::std::result::Result::Err(__zr_tmp_549) => ::std::result::Result::Err(ZrError::from(__zr_tmp_549.to_string())) }) { ::std::result::Result::Ok(__zr_value_550) => (Some(__zr_value_550), None), ::std::result::Result::Err(__zr_error_551) => (None, Some(__zr_error_551)) });
    if !(err_138).is_some() {
        println!("{}", (value_138).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_138).as_ref().unwrap())));
    }
    let (value_139, err_139) = (match (match <u8 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_552) => ::std::result::Result::Ok(__zr_tmp_552), ::std::result::Result::Err(__zr_tmp_553) => ::std::result::Result::Err(ZrError::from(__zr_tmp_553.to_string())) }) { ::std::result::Result::Ok(__zr_value_554) => (Some(__zr_value_554), None), ::std::result::Result::Err(__zr_error_555) => (None, Some(__zr_error_555)) });
    if !(err_139).is_some() {
        println!("{}", (value_139).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_139).as_ref().unwrap())));
    }
    let (value_140, err_140) = (match (match <u16 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_556) => ::std::result::Result::Ok(__zr_tmp_556), ::std::result::Result::Err(__zr_tmp_557) => ::std::result::Result::Err(ZrError::from(__zr_tmp_557.to_string())) }) { ::std::result::Result::Ok(__zr_value_558) => (Some(__zr_value_558), None), ::std::result::Result::Err(__zr_error_559) => (None, Some(__zr_error_559)) });
    if !(err_140).is_some() {
        println!("{}", (value_140).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_140).as_ref().unwrap())));
    }
    let (value_141, err_141) = (match (match <u32 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_560) => ::std::result::Result::Ok(__zr_tmp_560), ::std::result::Result::Err(__zr_tmp_561) => ::std::result::Result::Err(ZrError::from(__zr_tmp_561.to_string())) }) { ::std::result::Result::Ok(__zr_value_562) => (Some(__zr_value_562), None), ::std::result::Result::Err(__zr_error_563) => (None, Some(__zr_error_563)) });
    if !(err_141).is_some() {
        println!("{}", (value_141).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_141).as_ref().unwrap())));
    }
    let (value_142, err_142) = (match (match <u64 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_564) => ::std::result::Result::Ok(__zr_tmp_564), ::std::result::Result::Err(__zr_tmp_565) => ::std::result::Result::Err(ZrError::from(__zr_tmp_565.to_string())) }) { ::std::result::Result::Ok(__zr_value_566) => (Some(__zr_value_566), None), ::std::result::Result::Err(__zr_error_567) => (None, Some(__zr_error_567)) });
    if !(err_142).is_some() {
        println!("{}", (value_142).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_142).as_ref().unwrap())));
    }
    let (value_143, err_143) = (match (match <u128 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_568) => ::std::result::Result::Ok(__zr_tmp_568), ::std::result::Result::Err(__zr_tmp_569) => ::std::result::Result::Err(ZrError::from(__zr_tmp_569.to_string())) }) { ::std::result::Result::Ok(__zr_value_570) => (Some(__zr_value_570), None), ::std::result::Result::Err(__zr_error_571) => (None, Some(__zr_error_571)) });
    if !(err_143).is_some() {
        println!("{}", (value_143).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_143).as_ref().unwrap())));
    }
    let (value_144, err_144) = (match (match <usize as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_572) => ::std::result::Result::Ok(__zr_tmp_572), ::std::result::Result::Err(__zr_tmp_573) => ::std::result::Result::Err(ZrError::from(__zr_tmp_573.to_string())) }) { ::std::result::Result::Ok(__zr_value_574) => (Some(__zr_value_574), None), ::std::result::Result::Err(__zr_error_575) => (None, Some(__zr_error_575)) });
    if !(err_144).is_some() {
        println!("{}", (value_144).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err_144).as_ref().unwrap())));
    }
    let (decimal, decimalErr) = (match (match <f64 as ::std::convert::TryFrom<f32>>::try_from(3.5f32) { ::std::result::Result::Ok(__zr_tmp_576) => ::std::result::Result::Ok(__zr_tmp_576), ::std::result::Result::Err(__zr_tmp_577) => ::std::result::Result::Err(ZrError::from(__zr_tmp_577.to_string())) }) { ::std::result::Result::Ok(__zr_value_578) => (Some(__zr_value_578), None), ::std::result::Result::Err(__zr_error_579) => (None, Some(__zr_error_579)) });
    if !(decimalErr).is_some() {
        println!("{}", (decimal).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((decimalErr).as_ref().unwrap())));
    }
    let (same, sameErr) = (match (match <f64 as ::std::convert::TryFrom<f64>>::try_from(2.5) { ::std::result::Result::Ok(__zr_tmp_580) => ::std::result::Result::Ok(__zr_tmp_580), ::std::result::Result::Err(__zr_tmp_581) => ::std::result::Result::Err(ZrError::from(__zr_tmp_581.to_string())) }) { ::std::result::Result::Ok(__zr_value_582) => (Some(__zr_value_582), None), ::std::result::Result::Err(__zr_error_583) => (None, Some(__zr_error_583)) });
    if !(sameErr).is_some() {
        println!("{}", (same).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((sameErr).as_ref().unwrap())));
    }
    let (precise, preciseErr) = (match (match <f64 as ::std::convert::TryFrom<i32>>::try_from(2147483647) { ::std::result::Result::Ok(__zr_tmp_584) => ::std::result::Result::Ok(__zr_tmp_584), ::std::result::Result::Err(__zr_tmp_585) => ::std::result::Result::Err(ZrError::from(__zr_tmp_585.to_string())) }) { ::std::result::Result::Ok(__zr_value_586) => (Some(__zr_value_586), None), ::std::result::Result::Err(__zr_error_587) => (None, Some(__zr_error_587)) });
    if !(preciseErr).is_some() {
        println!("{}", (precise).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((preciseErr).as_ref().unwrap())));
    }
}
