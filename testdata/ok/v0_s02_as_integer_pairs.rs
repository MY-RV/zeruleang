#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_as_integer_pairs.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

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

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let n_i8: i8 = 7i8;
    let (value_1, err_1) = (match <i8 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_0) => (Some(__zr_tmp_0), None), ::std::result::Result::Err(__zr_tmp_1) => (None, Some(ZrError { msg: __zr_tmp_1.to_string() })) });
    if !(err_1).is_some() {
        println!("{}", (value_1).unwrap());
    } else {
        println!("{}", (err_1).as_ref().unwrap());
    }
    let (value_2, err_2) = (match <i16 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_2) => (Some(__zr_tmp_2), None), ::std::result::Result::Err(__zr_tmp_3) => (None, Some(ZrError { msg: __zr_tmp_3.to_string() })) });
    if !(err_2).is_some() {
        println!("{}", (value_2).unwrap());
    } else {
        println!("{}", (err_2).as_ref().unwrap());
    }
    let (value_3, err_3) = (match <i32 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_4) => (Some(__zr_tmp_4), None), ::std::result::Result::Err(__zr_tmp_5) => (None, Some(ZrError { msg: __zr_tmp_5.to_string() })) });
    if !(err_3).is_some() {
        println!("{}", (value_3).unwrap());
    } else {
        println!("{}", (err_3).as_ref().unwrap());
    }
    let (value_4, err_4) = (match <i64 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_6) => (Some(__zr_tmp_6), None), ::std::result::Result::Err(__zr_tmp_7) => (None, Some(ZrError { msg: __zr_tmp_7.to_string() })) });
    if !(err_4).is_some() {
        println!("{}", (value_4).unwrap());
    } else {
        println!("{}", (err_4).as_ref().unwrap());
    }
    let (value_5, err_5) = (match <i128 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_8) => (Some(__zr_tmp_8), None), ::std::result::Result::Err(__zr_tmp_9) => (None, Some(ZrError { msg: __zr_tmp_9.to_string() })) });
    if !(err_5).is_some() {
        println!("{}", (value_5).unwrap());
    } else {
        println!("{}", (err_5).as_ref().unwrap());
    }
    let (value_6, err_6) = (match <isize as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_10) => (Some(__zr_tmp_10), None), ::std::result::Result::Err(__zr_tmp_11) => (None, Some(ZrError { msg: __zr_tmp_11.to_string() })) });
    if !(err_6).is_some() {
        println!("{}", (value_6).unwrap());
    } else {
        println!("{}", (err_6).as_ref().unwrap());
    }
    let (value_7, err_7) = (match <u8 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_12) => (Some(__zr_tmp_12), None), ::std::result::Result::Err(__zr_tmp_13) => (None, Some(ZrError { msg: __zr_tmp_13.to_string() })) });
    if !(err_7).is_some() {
        println!("{}", (value_7).unwrap());
    } else {
        println!("{}", (err_7).as_ref().unwrap());
    }
    let (value_8, err_8) = (match <u16 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_14) => (Some(__zr_tmp_14), None), ::std::result::Result::Err(__zr_tmp_15) => (None, Some(ZrError { msg: __zr_tmp_15.to_string() })) });
    if !(err_8).is_some() {
        println!("{}", (value_8).unwrap());
    } else {
        println!("{}", (err_8).as_ref().unwrap());
    }
    let (value_9, err_9) = (match <u32 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_16) => (Some(__zr_tmp_16), None), ::std::result::Result::Err(__zr_tmp_17) => (None, Some(ZrError { msg: __zr_tmp_17.to_string() })) });
    if !(err_9).is_some() {
        println!("{}", (value_9).unwrap());
    } else {
        println!("{}", (err_9).as_ref().unwrap());
    }
    let (value_10, err_10) = (match <u64 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_18) => (Some(__zr_tmp_18), None), ::std::result::Result::Err(__zr_tmp_19) => (None, Some(ZrError { msg: __zr_tmp_19.to_string() })) });
    if !(err_10).is_some() {
        println!("{}", (value_10).unwrap());
    } else {
        println!("{}", (err_10).as_ref().unwrap());
    }
    let (value_11, err_11) = (match <u128 as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_20) => (Some(__zr_tmp_20), None), ::std::result::Result::Err(__zr_tmp_21) => (None, Some(ZrError { msg: __zr_tmp_21.to_string() })) });
    if !(err_11).is_some() {
        println!("{}", (value_11).unwrap());
    } else {
        println!("{}", (err_11).as_ref().unwrap());
    }
    let (value_12, err_12) = (match <usize as ::std::convert::TryFrom<i8>>::try_from(n_i8) { ::std::result::Result::Ok(__zr_tmp_22) => (Some(__zr_tmp_22), None), ::std::result::Result::Err(__zr_tmp_23) => (None, Some(ZrError { msg: __zr_tmp_23.to_string() })) });
    if !(err_12).is_some() {
        println!("{}", (value_12).unwrap());
    } else {
        println!("{}", (err_12).as_ref().unwrap());
    }
    let n_i16: i16 = 7i16;
    let (value_13, err_13) = (match <i8 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_24) => (Some(__zr_tmp_24), None), ::std::result::Result::Err(__zr_tmp_25) => (None, Some(ZrError { msg: __zr_tmp_25.to_string() })) });
    if !(err_13).is_some() {
        println!("{}", (value_13).unwrap());
    } else {
        println!("{}", (err_13).as_ref().unwrap());
    }
    let (value_14, err_14) = (match <i16 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_26) => (Some(__zr_tmp_26), None), ::std::result::Result::Err(__zr_tmp_27) => (None, Some(ZrError { msg: __zr_tmp_27.to_string() })) });
    if !(err_14).is_some() {
        println!("{}", (value_14).unwrap());
    } else {
        println!("{}", (err_14).as_ref().unwrap());
    }
    let (value_15, err_15) = (match <i32 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_28) => (Some(__zr_tmp_28), None), ::std::result::Result::Err(__zr_tmp_29) => (None, Some(ZrError { msg: __zr_tmp_29.to_string() })) });
    if !(err_15).is_some() {
        println!("{}", (value_15).unwrap());
    } else {
        println!("{}", (err_15).as_ref().unwrap());
    }
    let (value_16, err_16) = (match <i64 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_30) => (Some(__zr_tmp_30), None), ::std::result::Result::Err(__zr_tmp_31) => (None, Some(ZrError { msg: __zr_tmp_31.to_string() })) });
    if !(err_16).is_some() {
        println!("{}", (value_16).unwrap());
    } else {
        println!("{}", (err_16).as_ref().unwrap());
    }
    let (value_17, err_17) = (match <i128 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_32) => (Some(__zr_tmp_32), None), ::std::result::Result::Err(__zr_tmp_33) => (None, Some(ZrError { msg: __zr_tmp_33.to_string() })) });
    if !(err_17).is_some() {
        println!("{}", (value_17).unwrap());
    } else {
        println!("{}", (err_17).as_ref().unwrap());
    }
    let (value_18, err_18) = (match <isize as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_34) => (Some(__zr_tmp_34), None), ::std::result::Result::Err(__zr_tmp_35) => (None, Some(ZrError { msg: __zr_tmp_35.to_string() })) });
    if !(err_18).is_some() {
        println!("{}", (value_18).unwrap());
    } else {
        println!("{}", (err_18).as_ref().unwrap());
    }
    let (value_19, err_19) = (match <u8 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_36) => (Some(__zr_tmp_36), None), ::std::result::Result::Err(__zr_tmp_37) => (None, Some(ZrError { msg: __zr_tmp_37.to_string() })) });
    if !(err_19).is_some() {
        println!("{}", (value_19).unwrap());
    } else {
        println!("{}", (err_19).as_ref().unwrap());
    }
    let (value_20, err_20) = (match <u16 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_38) => (Some(__zr_tmp_38), None), ::std::result::Result::Err(__zr_tmp_39) => (None, Some(ZrError { msg: __zr_tmp_39.to_string() })) });
    if !(err_20).is_some() {
        println!("{}", (value_20).unwrap());
    } else {
        println!("{}", (err_20).as_ref().unwrap());
    }
    let (value_21, err_21) = (match <u32 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_40) => (Some(__zr_tmp_40), None), ::std::result::Result::Err(__zr_tmp_41) => (None, Some(ZrError { msg: __zr_tmp_41.to_string() })) });
    if !(err_21).is_some() {
        println!("{}", (value_21).unwrap());
    } else {
        println!("{}", (err_21).as_ref().unwrap());
    }
    let (value_22, err_22) = (match <u64 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_42) => (Some(__zr_tmp_42), None), ::std::result::Result::Err(__zr_tmp_43) => (None, Some(ZrError { msg: __zr_tmp_43.to_string() })) });
    if !(err_22).is_some() {
        println!("{}", (value_22).unwrap());
    } else {
        println!("{}", (err_22).as_ref().unwrap());
    }
    let (value_23, err_23) = (match <u128 as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_44) => (Some(__zr_tmp_44), None), ::std::result::Result::Err(__zr_tmp_45) => (None, Some(ZrError { msg: __zr_tmp_45.to_string() })) });
    if !(err_23).is_some() {
        println!("{}", (value_23).unwrap());
    } else {
        println!("{}", (err_23).as_ref().unwrap());
    }
    let (value_24, err_24) = (match <usize as ::std::convert::TryFrom<i16>>::try_from(n_i16) { ::std::result::Result::Ok(__zr_tmp_46) => (Some(__zr_tmp_46), None), ::std::result::Result::Err(__zr_tmp_47) => (None, Some(ZrError { msg: __zr_tmp_47.to_string() })) });
    if !(err_24).is_some() {
        println!("{}", (value_24).unwrap());
    } else {
        println!("{}", (err_24).as_ref().unwrap());
    }
    let n_i32: i32 = 7;
    let (value_25, err_25) = (match <i8 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_48) => (Some(__zr_tmp_48), None), ::std::result::Result::Err(__zr_tmp_49) => (None, Some(ZrError { msg: __zr_tmp_49.to_string() })) });
    if !(err_25).is_some() {
        println!("{}", (value_25).unwrap());
    } else {
        println!("{}", (err_25).as_ref().unwrap());
    }
    let (value_26, err_26) = (match <i16 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_50) => (Some(__zr_tmp_50), None), ::std::result::Result::Err(__zr_tmp_51) => (None, Some(ZrError { msg: __zr_tmp_51.to_string() })) });
    if !(err_26).is_some() {
        println!("{}", (value_26).unwrap());
    } else {
        println!("{}", (err_26).as_ref().unwrap());
    }
    let (value_27, err_27) = (match <i32 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_52) => (Some(__zr_tmp_52), None), ::std::result::Result::Err(__zr_tmp_53) => (None, Some(ZrError { msg: __zr_tmp_53.to_string() })) });
    if !(err_27).is_some() {
        println!("{}", (value_27).unwrap());
    } else {
        println!("{}", (err_27).as_ref().unwrap());
    }
    let (value_28, err_28) = (match <i64 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_54) => (Some(__zr_tmp_54), None), ::std::result::Result::Err(__zr_tmp_55) => (None, Some(ZrError { msg: __zr_tmp_55.to_string() })) });
    if !(err_28).is_some() {
        println!("{}", (value_28).unwrap());
    } else {
        println!("{}", (err_28).as_ref().unwrap());
    }
    let (value_29, err_29) = (match <i128 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_56) => (Some(__zr_tmp_56), None), ::std::result::Result::Err(__zr_tmp_57) => (None, Some(ZrError { msg: __zr_tmp_57.to_string() })) });
    if !(err_29).is_some() {
        println!("{}", (value_29).unwrap());
    } else {
        println!("{}", (err_29).as_ref().unwrap());
    }
    let (value_30, err_30) = (match <isize as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_58) => (Some(__zr_tmp_58), None), ::std::result::Result::Err(__zr_tmp_59) => (None, Some(ZrError { msg: __zr_tmp_59.to_string() })) });
    if !(err_30).is_some() {
        println!("{}", (value_30).unwrap());
    } else {
        println!("{}", (err_30).as_ref().unwrap());
    }
    let (value_31, err_31) = (match <u8 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_60) => (Some(__zr_tmp_60), None), ::std::result::Result::Err(__zr_tmp_61) => (None, Some(ZrError { msg: __zr_tmp_61.to_string() })) });
    if !(err_31).is_some() {
        println!("{}", (value_31).unwrap());
    } else {
        println!("{}", (err_31).as_ref().unwrap());
    }
    let (value_32, err_32) = (match <u16 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_62) => (Some(__zr_tmp_62), None), ::std::result::Result::Err(__zr_tmp_63) => (None, Some(ZrError { msg: __zr_tmp_63.to_string() })) });
    if !(err_32).is_some() {
        println!("{}", (value_32).unwrap());
    } else {
        println!("{}", (err_32).as_ref().unwrap());
    }
    let (value_33, err_33) = (match <u32 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_64) => (Some(__zr_tmp_64), None), ::std::result::Result::Err(__zr_tmp_65) => (None, Some(ZrError { msg: __zr_tmp_65.to_string() })) });
    if !(err_33).is_some() {
        println!("{}", (value_33).unwrap());
    } else {
        println!("{}", (err_33).as_ref().unwrap());
    }
    let (value_34, err_34) = (match <u64 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_66) => (Some(__zr_tmp_66), None), ::std::result::Result::Err(__zr_tmp_67) => (None, Some(ZrError { msg: __zr_tmp_67.to_string() })) });
    if !(err_34).is_some() {
        println!("{}", (value_34).unwrap());
    } else {
        println!("{}", (err_34).as_ref().unwrap());
    }
    let (value_35, err_35) = (match <u128 as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_68) => (Some(__zr_tmp_68), None), ::std::result::Result::Err(__zr_tmp_69) => (None, Some(ZrError { msg: __zr_tmp_69.to_string() })) });
    if !(err_35).is_some() {
        println!("{}", (value_35).unwrap());
    } else {
        println!("{}", (err_35).as_ref().unwrap());
    }
    let (value_36, err_36) = (match <usize as ::std::convert::TryFrom<i32>>::try_from(n_i32) { ::std::result::Result::Ok(__zr_tmp_70) => (Some(__zr_tmp_70), None), ::std::result::Result::Err(__zr_tmp_71) => (None, Some(ZrError { msg: __zr_tmp_71.to_string() })) });
    if !(err_36).is_some() {
        println!("{}", (value_36).unwrap());
    } else {
        println!("{}", (err_36).as_ref().unwrap());
    }
    let n_i64: i64 = 7i64;
    let (value_37, err_37) = (match <i8 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_72) => (Some(__zr_tmp_72), None), ::std::result::Result::Err(__zr_tmp_73) => (None, Some(ZrError { msg: __zr_tmp_73.to_string() })) });
    if !(err_37).is_some() {
        println!("{}", (value_37).unwrap());
    } else {
        println!("{}", (err_37).as_ref().unwrap());
    }
    let (value_38, err_38) = (match <i16 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_74) => (Some(__zr_tmp_74), None), ::std::result::Result::Err(__zr_tmp_75) => (None, Some(ZrError { msg: __zr_tmp_75.to_string() })) });
    if !(err_38).is_some() {
        println!("{}", (value_38).unwrap());
    } else {
        println!("{}", (err_38).as_ref().unwrap());
    }
    let (value_39, err_39) = (match <i32 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_76) => (Some(__zr_tmp_76), None), ::std::result::Result::Err(__zr_tmp_77) => (None, Some(ZrError { msg: __zr_tmp_77.to_string() })) });
    if !(err_39).is_some() {
        println!("{}", (value_39).unwrap());
    } else {
        println!("{}", (err_39).as_ref().unwrap());
    }
    let (value_40, err_40) = (match <i64 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_78) => (Some(__zr_tmp_78), None), ::std::result::Result::Err(__zr_tmp_79) => (None, Some(ZrError { msg: __zr_tmp_79.to_string() })) });
    if !(err_40).is_some() {
        println!("{}", (value_40).unwrap());
    } else {
        println!("{}", (err_40).as_ref().unwrap());
    }
    let (value_41, err_41) = (match <i128 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_80) => (Some(__zr_tmp_80), None), ::std::result::Result::Err(__zr_tmp_81) => (None, Some(ZrError { msg: __zr_tmp_81.to_string() })) });
    if !(err_41).is_some() {
        println!("{}", (value_41).unwrap());
    } else {
        println!("{}", (err_41).as_ref().unwrap());
    }
    let (value_42, err_42) = (match <isize as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_82) => (Some(__zr_tmp_82), None), ::std::result::Result::Err(__zr_tmp_83) => (None, Some(ZrError { msg: __zr_tmp_83.to_string() })) });
    if !(err_42).is_some() {
        println!("{}", (value_42).unwrap());
    } else {
        println!("{}", (err_42).as_ref().unwrap());
    }
    let (value_43, err_43) = (match <u8 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_84) => (Some(__zr_tmp_84), None), ::std::result::Result::Err(__zr_tmp_85) => (None, Some(ZrError { msg: __zr_tmp_85.to_string() })) });
    if !(err_43).is_some() {
        println!("{}", (value_43).unwrap());
    } else {
        println!("{}", (err_43).as_ref().unwrap());
    }
    let (value_44, err_44) = (match <u16 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_86) => (Some(__zr_tmp_86), None), ::std::result::Result::Err(__zr_tmp_87) => (None, Some(ZrError { msg: __zr_tmp_87.to_string() })) });
    if !(err_44).is_some() {
        println!("{}", (value_44).unwrap());
    } else {
        println!("{}", (err_44).as_ref().unwrap());
    }
    let (value_45, err_45) = (match <u32 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_88) => (Some(__zr_tmp_88), None), ::std::result::Result::Err(__zr_tmp_89) => (None, Some(ZrError { msg: __zr_tmp_89.to_string() })) });
    if !(err_45).is_some() {
        println!("{}", (value_45).unwrap());
    } else {
        println!("{}", (err_45).as_ref().unwrap());
    }
    let (value_46, err_46) = (match <u64 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_90) => (Some(__zr_tmp_90), None), ::std::result::Result::Err(__zr_tmp_91) => (None, Some(ZrError { msg: __zr_tmp_91.to_string() })) });
    if !(err_46).is_some() {
        println!("{}", (value_46).unwrap());
    } else {
        println!("{}", (err_46).as_ref().unwrap());
    }
    let (value_47, err_47) = (match <u128 as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_92) => (Some(__zr_tmp_92), None), ::std::result::Result::Err(__zr_tmp_93) => (None, Some(ZrError { msg: __zr_tmp_93.to_string() })) });
    if !(err_47).is_some() {
        println!("{}", (value_47).unwrap());
    } else {
        println!("{}", (err_47).as_ref().unwrap());
    }
    let (value_48, err_48) = (match <usize as ::std::convert::TryFrom<i64>>::try_from(n_i64) { ::std::result::Result::Ok(__zr_tmp_94) => (Some(__zr_tmp_94), None), ::std::result::Result::Err(__zr_tmp_95) => (None, Some(ZrError { msg: __zr_tmp_95.to_string() })) });
    if !(err_48).is_some() {
        println!("{}", (value_48).unwrap());
    } else {
        println!("{}", (err_48).as_ref().unwrap());
    }
    let n_i128: i128 = 7i128;
    let (value_49, err_49) = (match <i8 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_96) => (Some(__zr_tmp_96), None), ::std::result::Result::Err(__zr_tmp_97) => (None, Some(ZrError { msg: __zr_tmp_97.to_string() })) });
    if !(err_49).is_some() {
        println!("{}", (value_49).unwrap());
    } else {
        println!("{}", (err_49).as_ref().unwrap());
    }
    let (value_50, err_50) = (match <i16 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_98) => (Some(__zr_tmp_98), None), ::std::result::Result::Err(__zr_tmp_99) => (None, Some(ZrError { msg: __zr_tmp_99.to_string() })) });
    if !(err_50).is_some() {
        println!("{}", (value_50).unwrap());
    } else {
        println!("{}", (err_50).as_ref().unwrap());
    }
    let (value_51, err_51) = (match <i32 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_100) => (Some(__zr_tmp_100), None), ::std::result::Result::Err(__zr_tmp_101) => (None, Some(ZrError { msg: __zr_tmp_101.to_string() })) });
    if !(err_51).is_some() {
        println!("{}", (value_51).unwrap());
    } else {
        println!("{}", (err_51).as_ref().unwrap());
    }
    let (value_52, err_52) = (match <i64 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_102) => (Some(__zr_tmp_102), None), ::std::result::Result::Err(__zr_tmp_103) => (None, Some(ZrError { msg: __zr_tmp_103.to_string() })) });
    if !(err_52).is_some() {
        println!("{}", (value_52).unwrap());
    } else {
        println!("{}", (err_52).as_ref().unwrap());
    }
    let (value_53, err_53) = (match <i128 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_104) => (Some(__zr_tmp_104), None), ::std::result::Result::Err(__zr_tmp_105) => (None, Some(ZrError { msg: __zr_tmp_105.to_string() })) });
    if !(err_53).is_some() {
        println!("{}", (value_53).unwrap());
    } else {
        println!("{}", (err_53).as_ref().unwrap());
    }
    let (value_54, err_54) = (match <isize as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_106) => (Some(__zr_tmp_106), None), ::std::result::Result::Err(__zr_tmp_107) => (None, Some(ZrError { msg: __zr_tmp_107.to_string() })) });
    if !(err_54).is_some() {
        println!("{}", (value_54).unwrap());
    } else {
        println!("{}", (err_54).as_ref().unwrap());
    }
    let (value_55, err_55) = (match <u8 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_108) => (Some(__zr_tmp_108), None), ::std::result::Result::Err(__zr_tmp_109) => (None, Some(ZrError { msg: __zr_tmp_109.to_string() })) });
    if !(err_55).is_some() {
        println!("{}", (value_55).unwrap());
    } else {
        println!("{}", (err_55).as_ref().unwrap());
    }
    let (value_56, err_56) = (match <u16 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_110) => (Some(__zr_tmp_110), None), ::std::result::Result::Err(__zr_tmp_111) => (None, Some(ZrError { msg: __zr_tmp_111.to_string() })) });
    if !(err_56).is_some() {
        println!("{}", (value_56).unwrap());
    } else {
        println!("{}", (err_56).as_ref().unwrap());
    }
    let (value_57, err_57) = (match <u32 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_112) => (Some(__zr_tmp_112), None), ::std::result::Result::Err(__zr_tmp_113) => (None, Some(ZrError { msg: __zr_tmp_113.to_string() })) });
    if !(err_57).is_some() {
        println!("{}", (value_57).unwrap());
    } else {
        println!("{}", (err_57).as_ref().unwrap());
    }
    let (value_58, err_58) = (match <u64 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_114) => (Some(__zr_tmp_114), None), ::std::result::Result::Err(__zr_tmp_115) => (None, Some(ZrError { msg: __zr_tmp_115.to_string() })) });
    if !(err_58).is_some() {
        println!("{}", (value_58).unwrap());
    } else {
        println!("{}", (err_58).as_ref().unwrap());
    }
    let (value_59, err_59) = (match <u128 as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_116) => (Some(__zr_tmp_116), None), ::std::result::Result::Err(__zr_tmp_117) => (None, Some(ZrError { msg: __zr_tmp_117.to_string() })) });
    if !(err_59).is_some() {
        println!("{}", (value_59).unwrap());
    } else {
        println!("{}", (err_59).as_ref().unwrap());
    }
    let (value_60, err_60) = (match <usize as ::std::convert::TryFrom<i128>>::try_from(n_i128) { ::std::result::Result::Ok(__zr_tmp_118) => (Some(__zr_tmp_118), None), ::std::result::Result::Err(__zr_tmp_119) => (None, Some(ZrError { msg: __zr_tmp_119.to_string() })) });
    if !(err_60).is_some() {
        println!("{}", (value_60).unwrap());
    } else {
        println!("{}", (err_60).as_ref().unwrap());
    }
    let n_isize: isize = 7isize;
    let (value_61, err_61) = (match <i8 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_120) => (Some(__zr_tmp_120), None), ::std::result::Result::Err(__zr_tmp_121) => (None, Some(ZrError { msg: __zr_tmp_121.to_string() })) });
    if !(err_61).is_some() {
        println!("{}", (value_61).unwrap());
    } else {
        println!("{}", (err_61).as_ref().unwrap());
    }
    let (value_62, err_62) = (match <i16 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_122) => (Some(__zr_tmp_122), None), ::std::result::Result::Err(__zr_tmp_123) => (None, Some(ZrError { msg: __zr_tmp_123.to_string() })) });
    if !(err_62).is_some() {
        println!("{}", (value_62).unwrap());
    } else {
        println!("{}", (err_62).as_ref().unwrap());
    }
    let (value_63, err_63) = (match <i32 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_124) => (Some(__zr_tmp_124), None), ::std::result::Result::Err(__zr_tmp_125) => (None, Some(ZrError { msg: __zr_tmp_125.to_string() })) });
    if !(err_63).is_some() {
        println!("{}", (value_63).unwrap());
    } else {
        println!("{}", (err_63).as_ref().unwrap());
    }
    let (value_64, err_64) = (match <i64 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_126) => (Some(__zr_tmp_126), None), ::std::result::Result::Err(__zr_tmp_127) => (None, Some(ZrError { msg: __zr_tmp_127.to_string() })) });
    if !(err_64).is_some() {
        println!("{}", (value_64).unwrap());
    } else {
        println!("{}", (err_64).as_ref().unwrap());
    }
    let (value_65, err_65) = (match <i128 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_128) => (Some(__zr_tmp_128), None), ::std::result::Result::Err(__zr_tmp_129) => (None, Some(ZrError { msg: __zr_tmp_129.to_string() })) });
    if !(err_65).is_some() {
        println!("{}", (value_65).unwrap());
    } else {
        println!("{}", (err_65).as_ref().unwrap());
    }
    let (value_66, err_66) = (match <isize as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_130) => (Some(__zr_tmp_130), None), ::std::result::Result::Err(__zr_tmp_131) => (None, Some(ZrError { msg: __zr_tmp_131.to_string() })) });
    if !(err_66).is_some() {
        println!("{}", (value_66).unwrap());
    } else {
        println!("{}", (err_66).as_ref().unwrap());
    }
    let (value_67, err_67) = (match <u8 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_132) => (Some(__zr_tmp_132), None), ::std::result::Result::Err(__zr_tmp_133) => (None, Some(ZrError { msg: __zr_tmp_133.to_string() })) });
    if !(err_67).is_some() {
        println!("{}", (value_67).unwrap());
    } else {
        println!("{}", (err_67).as_ref().unwrap());
    }
    let (value_68, err_68) = (match <u16 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_134) => (Some(__zr_tmp_134), None), ::std::result::Result::Err(__zr_tmp_135) => (None, Some(ZrError { msg: __zr_tmp_135.to_string() })) });
    if !(err_68).is_some() {
        println!("{}", (value_68).unwrap());
    } else {
        println!("{}", (err_68).as_ref().unwrap());
    }
    let (value_69, err_69) = (match <u32 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_136) => (Some(__zr_tmp_136), None), ::std::result::Result::Err(__zr_tmp_137) => (None, Some(ZrError { msg: __zr_tmp_137.to_string() })) });
    if !(err_69).is_some() {
        println!("{}", (value_69).unwrap());
    } else {
        println!("{}", (err_69).as_ref().unwrap());
    }
    let (value_70, err_70) = (match <u64 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_138) => (Some(__zr_tmp_138), None), ::std::result::Result::Err(__zr_tmp_139) => (None, Some(ZrError { msg: __zr_tmp_139.to_string() })) });
    if !(err_70).is_some() {
        println!("{}", (value_70).unwrap());
    } else {
        println!("{}", (err_70).as_ref().unwrap());
    }
    let (value_71, err_71) = (match <u128 as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_140) => (Some(__zr_tmp_140), None), ::std::result::Result::Err(__zr_tmp_141) => (None, Some(ZrError { msg: __zr_tmp_141.to_string() })) });
    if !(err_71).is_some() {
        println!("{}", (value_71).unwrap());
    } else {
        println!("{}", (err_71).as_ref().unwrap());
    }
    let (value_72, err_72) = (match <usize as ::std::convert::TryFrom<isize>>::try_from(n_isize) { ::std::result::Result::Ok(__zr_tmp_142) => (Some(__zr_tmp_142), None), ::std::result::Result::Err(__zr_tmp_143) => (None, Some(ZrError { msg: __zr_tmp_143.to_string() })) });
    if !(err_72).is_some() {
        println!("{}", (value_72).unwrap());
    } else {
        println!("{}", (err_72).as_ref().unwrap());
    }
    let n_u8: u8 = 7u8;
    let (value_73, err_73) = (match <i8 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_144) => (Some(__zr_tmp_144), None), ::std::result::Result::Err(__zr_tmp_145) => (None, Some(ZrError { msg: __zr_tmp_145.to_string() })) });
    if !(err_73).is_some() {
        println!("{}", (value_73).unwrap());
    } else {
        println!("{}", (err_73).as_ref().unwrap());
    }
    let (value_74, err_74) = (match <i16 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_146) => (Some(__zr_tmp_146), None), ::std::result::Result::Err(__zr_tmp_147) => (None, Some(ZrError { msg: __zr_tmp_147.to_string() })) });
    if !(err_74).is_some() {
        println!("{}", (value_74).unwrap());
    } else {
        println!("{}", (err_74).as_ref().unwrap());
    }
    let (value_75, err_75) = (match <i32 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_148) => (Some(__zr_tmp_148), None), ::std::result::Result::Err(__zr_tmp_149) => (None, Some(ZrError { msg: __zr_tmp_149.to_string() })) });
    if !(err_75).is_some() {
        println!("{}", (value_75).unwrap());
    } else {
        println!("{}", (err_75).as_ref().unwrap());
    }
    let (value_76, err_76) = (match <i64 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_150) => (Some(__zr_tmp_150), None), ::std::result::Result::Err(__zr_tmp_151) => (None, Some(ZrError { msg: __zr_tmp_151.to_string() })) });
    if !(err_76).is_some() {
        println!("{}", (value_76).unwrap());
    } else {
        println!("{}", (err_76).as_ref().unwrap());
    }
    let (value_77, err_77) = (match <i128 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_152) => (Some(__zr_tmp_152), None), ::std::result::Result::Err(__zr_tmp_153) => (None, Some(ZrError { msg: __zr_tmp_153.to_string() })) });
    if !(err_77).is_some() {
        println!("{}", (value_77).unwrap());
    } else {
        println!("{}", (err_77).as_ref().unwrap());
    }
    let (value_78, err_78) = (match <isize as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_154) => (Some(__zr_tmp_154), None), ::std::result::Result::Err(__zr_tmp_155) => (None, Some(ZrError { msg: __zr_tmp_155.to_string() })) });
    if !(err_78).is_some() {
        println!("{}", (value_78).unwrap());
    } else {
        println!("{}", (err_78).as_ref().unwrap());
    }
    let (value_79, err_79) = (match <u8 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_156) => (Some(__zr_tmp_156), None), ::std::result::Result::Err(__zr_tmp_157) => (None, Some(ZrError { msg: __zr_tmp_157.to_string() })) });
    if !(err_79).is_some() {
        println!("{}", (value_79).unwrap());
    } else {
        println!("{}", (err_79).as_ref().unwrap());
    }
    let (value_80, err_80) = (match <u16 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_158) => (Some(__zr_tmp_158), None), ::std::result::Result::Err(__zr_tmp_159) => (None, Some(ZrError { msg: __zr_tmp_159.to_string() })) });
    if !(err_80).is_some() {
        println!("{}", (value_80).unwrap());
    } else {
        println!("{}", (err_80).as_ref().unwrap());
    }
    let (value_81, err_81) = (match <u32 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_160) => (Some(__zr_tmp_160), None), ::std::result::Result::Err(__zr_tmp_161) => (None, Some(ZrError { msg: __zr_tmp_161.to_string() })) });
    if !(err_81).is_some() {
        println!("{}", (value_81).unwrap());
    } else {
        println!("{}", (err_81).as_ref().unwrap());
    }
    let (value_82, err_82) = (match <u64 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_162) => (Some(__zr_tmp_162), None), ::std::result::Result::Err(__zr_tmp_163) => (None, Some(ZrError { msg: __zr_tmp_163.to_string() })) });
    if !(err_82).is_some() {
        println!("{}", (value_82).unwrap());
    } else {
        println!("{}", (err_82).as_ref().unwrap());
    }
    let (value_83, err_83) = (match <u128 as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_164) => (Some(__zr_tmp_164), None), ::std::result::Result::Err(__zr_tmp_165) => (None, Some(ZrError { msg: __zr_tmp_165.to_string() })) });
    if !(err_83).is_some() {
        println!("{}", (value_83).unwrap());
    } else {
        println!("{}", (err_83).as_ref().unwrap());
    }
    let (value_84, err_84) = (match <usize as ::std::convert::TryFrom<u8>>::try_from(n_u8) { ::std::result::Result::Ok(__zr_tmp_166) => (Some(__zr_tmp_166), None), ::std::result::Result::Err(__zr_tmp_167) => (None, Some(ZrError { msg: __zr_tmp_167.to_string() })) });
    if !(err_84).is_some() {
        println!("{}", (value_84).unwrap());
    } else {
        println!("{}", (err_84).as_ref().unwrap());
    }
    let n_u16: u16 = 7u16;
    let (value_85, err_85) = (match <i8 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_168) => (Some(__zr_tmp_168), None), ::std::result::Result::Err(__zr_tmp_169) => (None, Some(ZrError { msg: __zr_tmp_169.to_string() })) });
    if !(err_85).is_some() {
        println!("{}", (value_85).unwrap());
    } else {
        println!("{}", (err_85).as_ref().unwrap());
    }
    let (value_86, err_86) = (match <i16 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_170) => (Some(__zr_tmp_170), None), ::std::result::Result::Err(__zr_tmp_171) => (None, Some(ZrError { msg: __zr_tmp_171.to_string() })) });
    if !(err_86).is_some() {
        println!("{}", (value_86).unwrap());
    } else {
        println!("{}", (err_86).as_ref().unwrap());
    }
    let (value_87, err_87) = (match <i32 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_172) => (Some(__zr_tmp_172), None), ::std::result::Result::Err(__zr_tmp_173) => (None, Some(ZrError { msg: __zr_tmp_173.to_string() })) });
    if !(err_87).is_some() {
        println!("{}", (value_87).unwrap());
    } else {
        println!("{}", (err_87).as_ref().unwrap());
    }
    let (value_88, err_88) = (match <i64 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_174) => (Some(__zr_tmp_174), None), ::std::result::Result::Err(__zr_tmp_175) => (None, Some(ZrError { msg: __zr_tmp_175.to_string() })) });
    if !(err_88).is_some() {
        println!("{}", (value_88).unwrap());
    } else {
        println!("{}", (err_88).as_ref().unwrap());
    }
    let (value_89, err_89) = (match <i128 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_176) => (Some(__zr_tmp_176), None), ::std::result::Result::Err(__zr_tmp_177) => (None, Some(ZrError { msg: __zr_tmp_177.to_string() })) });
    if !(err_89).is_some() {
        println!("{}", (value_89).unwrap());
    } else {
        println!("{}", (err_89).as_ref().unwrap());
    }
    let (value_90, err_90) = (match <isize as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_178) => (Some(__zr_tmp_178), None), ::std::result::Result::Err(__zr_tmp_179) => (None, Some(ZrError { msg: __zr_tmp_179.to_string() })) });
    if !(err_90).is_some() {
        println!("{}", (value_90).unwrap());
    } else {
        println!("{}", (err_90).as_ref().unwrap());
    }
    let (value_91, err_91) = (match <u8 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_180) => (Some(__zr_tmp_180), None), ::std::result::Result::Err(__zr_tmp_181) => (None, Some(ZrError { msg: __zr_tmp_181.to_string() })) });
    if !(err_91).is_some() {
        println!("{}", (value_91).unwrap());
    } else {
        println!("{}", (err_91).as_ref().unwrap());
    }
    let (value_92, err_92) = (match <u16 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_182) => (Some(__zr_tmp_182), None), ::std::result::Result::Err(__zr_tmp_183) => (None, Some(ZrError { msg: __zr_tmp_183.to_string() })) });
    if !(err_92).is_some() {
        println!("{}", (value_92).unwrap());
    } else {
        println!("{}", (err_92).as_ref().unwrap());
    }
    let (value_93, err_93) = (match <u32 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_184) => (Some(__zr_tmp_184), None), ::std::result::Result::Err(__zr_tmp_185) => (None, Some(ZrError { msg: __zr_tmp_185.to_string() })) });
    if !(err_93).is_some() {
        println!("{}", (value_93).unwrap());
    } else {
        println!("{}", (err_93).as_ref().unwrap());
    }
    let (value_94, err_94) = (match <u64 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_186) => (Some(__zr_tmp_186), None), ::std::result::Result::Err(__zr_tmp_187) => (None, Some(ZrError { msg: __zr_tmp_187.to_string() })) });
    if !(err_94).is_some() {
        println!("{}", (value_94).unwrap());
    } else {
        println!("{}", (err_94).as_ref().unwrap());
    }
    let (value_95, err_95) = (match <u128 as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_188) => (Some(__zr_tmp_188), None), ::std::result::Result::Err(__zr_tmp_189) => (None, Some(ZrError { msg: __zr_tmp_189.to_string() })) });
    if !(err_95).is_some() {
        println!("{}", (value_95).unwrap());
    } else {
        println!("{}", (err_95).as_ref().unwrap());
    }
    let (value_96, err_96) = (match <usize as ::std::convert::TryFrom<u16>>::try_from(n_u16) { ::std::result::Result::Ok(__zr_tmp_190) => (Some(__zr_tmp_190), None), ::std::result::Result::Err(__zr_tmp_191) => (None, Some(ZrError { msg: __zr_tmp_191.to_string() })) });
    if !(err_96).is_some() {
        println!("{}", (value_96).unwrap());
    } else {
        println!("{}", (err_96).as_ref().unwrap());
    }
    let n_u32: u32 = 7u32;
    let (value_97, err_97) = (match <i8 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_192) => (Some(__zr_tmp_192), None), ::std::result::Result::Err(__zr_tmp_193) => (None, Some(ZrError { msg: __zr_tmp_193.to_string() })) });
    if !(err_97).is_some() {
        println!("{}", (value_97).unwrap());
    } else {
        println!("{}", (err_97).as_ref().unwrap());
    }
    let (value_98, err_98) = (match <i16 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_194) => (Some(__zr_tmp_194), None), ::std::result::Result::Err(__zr_tmp_195) => (None, Some(ZrError { msg: __zr_tmp_195.to_string() })) });
    if !(err_98).is_some() {
        println!("{}", (value_98).unwrap());
    } else {
        println!("{}", (err_98).as_ref().unwrap());
    }
    let (value_99, err_99) = (match <i32 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_196) => (Some(__zr_tmp_196), None), ::std::result::Result::Err(__zr_tmp_197) => (None, Some(ZrError { msg: __zr_tmp_197.to_string() })) });
    if !(err_99).is_some() {
        println!("{}", (value_99).unwrap());
    } else {
        println!("{}", (err_99).as_ref().unwrap());
    }
    let (value_100, err_100) = (match <i64 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_198) => (Some(__zr_tmp_198), None), ::std::result::Result::Err(__zr_tmp_199) => (None, Some(ZrError { msg: __zr_tmp_199.to_string() })) });
    if !(err_100).is_some() {
        println!("{}", (value_100).unwrap());
    } else {
        println!("{}", (err_100).as_ref().unwrap());
    }
    let (value_101, err_101) = (match <i128 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_200) => (Some(__zr_tmp_200), None), ::std::result::Result::Err(__zr_tmp_201) => (None, Some(ZrError { msg: __zr_tmp_201.to_string() })) });
    if !(err_101).is_some() {
        println!("{}", (value_101).unwrap());
    } else {
        println!("{}", (err_101).as_ref().unwrap());
    }
    let (value_102, err_102) = (match <isize as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_202) => (Some(__zr_tmp_202), None), ::std::result::Result::Err(__zr_tmp_203) => (None, Some(ZrError { msg: __zr_tmp_203.to_string() })) });
    if !(err_102).is_some() {
        println!("{}", (value_102).unwrap());
    } else {
        println!("{}", (err_102).as_ref().unwrap());
    }
    let (value_103, err_103) = (match <u8 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_204) => (Some(__zr_tmp_204), None), ::std::result::Result::Err(__zr_tmp_205) => (None, Some(ZrError { msg: __zr_tmp_205.to_string() })) });
    if !(err_103).is_some() {
        println!("{}", (value_103).unwrap());
    } else {
        println!("{}", (err_103).as_ref().unwrap());
    }
    let (value_104, err_104) = (match <u16 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_206) => (Some(__zr_tmp_206), None), ::std::result::Result::Err(__zr_tmp_207) => (None, Some(ZrError { msg: __zr_tmp_207.to_string() })) });
    if !(err_104).is_some() {
        println!("{}", (value_104).unwrap());
    } else {
        println!("{}", (err_104).as_ref().unwrap());
    }
    let (value_105, err_105) = (match <u32 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_208) => (Some(__zr_tmp_208), None), ::std::result::Result::Err(__zr_tmp_209) => (None, Some(ZrError { msg: __zr_tmp_209.to_string() })) });
    if !(err_105).is_some() {
        println!("{}", (value_105).unwrap());
    } else {
        println!("{}", (err_105).as_ref().unwrap());
    }
    let (value_106, err_106) = (match <u64 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_210) => (Some(__zr_tmp_210), None), ::std::result::Result::Err(__zr_tmp_211) => (None, Some(ZrError { msg: __zr_tmp_211.to_string() })) });
    if !(err_106).is_some() {
        println!("{}", (value_106).unwrap());
    } else {
        println!("{}", (err_106).as_ref().unwrap());
    }
    let (value_107, err_107) = (match <u128 as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_212) => (Some(__zr_tmp_212), None), ::std::result::Result::Err(__zr_tmp_213) => (None, Some(ZrError { msg: __zr_tmp_213.to_string() })) });
    if !(err_107).is_some() {
        println!("{}", (value_107).unwrap());
    } else {
        println!("{}", (err_107).as_ref().unwrap());
    }
    let (value_108, err_108) = (match <usize as ::std::convert::TryFrom<u32>>::try_from(n_u32) { ::std::result::Result::Ok(__zr_tmp_214) => (Some(__zr_tmp_214), None), ::std::result::Result::Err(__zr_tmp_215) => (None, Some(ZrError { msg: __zr_tmp_215.to_string() })) });
    if !(err_108).is_some() {
        println!("{}", (value_108).unwrap());
    } else {
        println!("{}", (err_108).as_ref().unwrap());
    }
    let n_u64: u64 = 7u64;
    let (value_109, err_109) = (match <i8 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_216) => (Some(__zr_tmp_216), None), ::std::result::Result::Err(__zr_tmp_217) => (None, Some(ZrError { msg: __zr_tmp_217.to_string() })) });
    if !(err_109).is_some() {
        println!("{}", (value_109).unwrap());
    } else {
        println!("{}", (err_109).as_ref().unwrap());
    }
    let (value_110, err_110) = (match <i16 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_218) => (Some(__zr_tmp_218), None), ::std::result::Result::Err(__zr_tmp_219) => (None, Some(ZrError { msg: __zr_tmp_219.to_string() })) });
    if !(err_110).is_some() {
        println!("{}", (value_110).unwrap());
    } else {
        println!("{}", (err_110).as_ref().unwrap());
    }
    let (value_111, err_111) = (match <i32 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_220) => (Some(__zr_tmp_220), None), ::std::result::Result::Err(__zr_tmp_221) => (None, Some(ZrError { msg: __zr_tmp_221.to_string() })) });
    if !(err_111).is_some() {
        println!("{}", (value_111).unwrap());
    } else {
        println!("{}", (err_111).as_ref().unwrap());
    }
    let (value_112, err_112) = (match <i64 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_222) => (Some(__zr_tmp_222), None), ::std::result::Result::Err(__zr_tmp_223) => (None, Some(ZrError { msg: __zr_tmp_223.to_string() })) });
    if !(err_112).is_some() {
        println!("{}", (value_112).unwrap());
    } else {
        println!("{}", (err_112).as_ref().unwrap());
    }
    let (value_113, err_113) = (match <i128 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_224) => (Some(__zr_tmp_224), None), ::std::result::Result::Err(__zr_tmp_225) => (None, Some(ZrError { msg: __zr_tmp_225.to_string() })) });
    if !(err_113).is_some() {
        println!("{}", (value_113).unwrap());
    } else {
        println!("{}", (err_113).as_ref().unwrap());
    }
    let (value_114, err_114) = (match <isize as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_226) => (Some(__zr_tmp_226), None), ::std::result::Result::Err(__zr_tmp_227) => (None, Some(ZrError { msg: __zr_tmp_227.to_string() })) });
    if !(err_114).is_some() {
        println!("{}", (value_114).unwrap());
    } else {
        println!("{}", (err_114).as_ref().unwrap());
    }
    let (value_115, err_115) = (match <u8 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_228) => (Some(__zr_tmp_228), None), ::std::result::Result::Err(__zr_tmp_229) => (None, Some(ZrError { msg: __zr_tmp_229.to_string() })) });
    if !(err_115).is_some() {
        println!("{}", (value_115).unwrap());
    } else {
        println!("{}", (err_115).as_ref().unwrap());
    }
    let (value_116, err_116) = (match <u16 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_230) => (Some(__zr_tmp_230), None), ::std::result::Result::Err(__zr_tmp_231) => (None, Some(ZrError { msg: __zr_tmp_231.to_string() })) });
    if !(err_116).is_some() {
        println!("{}", (value_116).unwrap());
    } else {
        println!("{}", (err_116).as_ref().unwrap());
    }
    let (value_117, err_117) = (match <u32 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_232) => (Some(__zr_tmp_232), None), ::std::result::Result::Err(__zr_tmp_233) => (None, Some(ZrError { msg: __zr_tmp_233.to_string() })) });
    if !(err_117).is_some() {
        println!("{}", (value_117).unwrap());
    } else {
        println!("{}", (err_117).as_ref().unwrap());
    }
    let (value_118, err_118) = (match <u64 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_234) => (Some(__zr_tmp_234), None), ::std::result::Result::Err(__zr_tmp_235) => (None, Some(ZrError { msg: __zr_tmp_235.to_string() })) });
    if !(err_118).is_some() {
        println!("{}", (value_118).unwrap());
    } else {
        println!("{}", (err_118).as_ref().unwrap());
    }
    let (value_119, err_119) = (match <u128 as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_236) => (Some(__zr_tmp_236), None), ::std::result::Result::Err(__zr_tmp_237) => (None, Some(ZrError { msg: __zr_tmp_237.to_string() })) });
    if !(err_119).is_some() {
        println!("{}", (value_119).unwrap());
    } else {
        println!("{}", (err_119).as_ref().unwrap());
    }
    let (value_120, err_120) = (match <usize as ::std::convert::TryFrom<u64>>::try_from(n_u64) { ::std::result::Result::Ok(__zr_tmp_238) => (Some(__zr_tmp_238), None), ::std::result::Result::Err(__zr_tmp_239) => (None, Some(ZrError { msg: __zr_tmp_239.to_string() })) });
    if !(err_120).is_some() {
        println!("{}", (value_120).unwrap());
    } else {
        println!("{}", (err_120).as_ref().unwrap());
    }
    let n_u128: u128 = 7u128;
    let (value_121, err_121) = (match <i8 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_240) => (Some(__zr_tmp_240), None), ::std::result::Result::Err(__zr_tmp_241) => (None, Some(ZrError { msg: __zr_tmp_241.to_string() })) });
    if !(err_121).is_some() {
        println!("{}", (value_121).unwrap());
    } else {
        println!("{}", (err_121).as_ref().unwrap());
    }
    let (value_122, err_122) = (match <i16 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_242) => (Some(__zr_tmp_242), None), ::std::result::Result::Err(__zr_tmp_243) => (None, Some(ZrError { msg: __zr_tmp_243.to_string() })) });
    if !(err_122).is_some() {
        println!("{}", (value_122).unwrap());
    } else {
        println!("{}", (err_122).as_ref().unwrap());
    }
    let (value_123, err_123) = (match <i32 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_244) => (Some(__zr_tmp_244), None), ::std::result::Result::Err(__zr_tmp_245) => (None, Some(ZrError { msg: __zr_tmp_245.to_string() })) });
    if !(err_123).is_some() {
        println!("{}", (value_123).unwrap());
    } else {
        println!("{}", (err_123).as_ref().unwrap());
    }
    let (value_124, err_124) = (match <i64 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_246) => (Some(__zr_tmp_246), None), ::std::result::Result::Err(__zr_tmp_247) => (None, Some(ZrError { msg: __zr_tmp_247.to_string() })) });
    if !(err_124).is_some() {
        println!("{}", (value_124).unwrap());
    } else {
        println!("{}", (err_124).as_ref().unwrap());
    }
    let (value_125, err_125) = (match <i128 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_248) => (Some(__zr_tmp_248), None), ::std::result::Result::Err(__zr_tmp_249) => (None, Some(ZrError { msg: __zr_tmp_249.to_string() })) });
    if !(err_125).is_some() {
        println!("{}", (value_125).unwrap());
    } else {
        println!("{}", (err_125).as_ref().unwrap());
    }
    let (value_126, err_126) = (match <isize as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_250) => (Some(__zr_tmp_250), None), ::std::result::Result::Err(__zr_tmp_251) => (None, Some(ZrError { msg: __zr_tmp_251.to_string() })) });
    if !(err_126).is_some() {
        println!("{}", (value_126).unwrap());
    } else {
        println!("{}", (err_126).as_ref().unwrap());
    }
    let (value_127, err_127) = (match <u8 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_252) => (Some(__zr_tmp_252), None), ::std::result::Result::Err(__zr_tmp_253) => (None, Some(ZrError { msg: __zr_tmp_253.to_string() })) });
    if !(err_127).is_some() {
        println!("{}", (value_127).unwrap());
    } else {
        println!("{}", (err_127).as_ref().unwrap());
    }
    let (value_128, err_128) = (match <u16 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_254) => (Some(__zr_tmp_254), None), ::std::result::Result::Err(__zr_tmp_255) => (None, Some(ZrError { msg: __zr_tmp_255.to_string() })) });
    if !(err_128).is_some() {
        println!("{}", (value_128).unwrap());
    } else {
        println!("{}", (err_128).as_ref().unwrap());
    }
    let (value_129, err_129) = (match <u32 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_256) => (Some(__zr_tmp_256), None), ::std::result::Result::Err(__zr_tmp_257) => (None, Some(ZrError { msg: __zr_tmp_257.to_string() })) });
    if !(err_129).is_some() {
        println!("{}", (value_129).unwrap());
    } else {
        println!("{}", (err_129).as_ref().unwrap());
    }
    let (value_130, err_130) = (match <u64 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_258) => (Some(__zr_tmp_258), None), ::std::result::Result::Err(__zr_tmp_259) => (None, Some(ZrError { msg: __zr_tmp_259.to_string() })) });
    if !(err_130).is_some() {
        println!("{}", (value_130).unwrap());
    } else {
        println!("{}", (err_130).as_ref().unwrap());
    }
    let (value_131, err_131) = (match <u128 as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_260) => (Some(__zr_tmp_260), None), ::std::result::Result::Err(__zr_tmp_261) => (None, Some(ZrError { msg: __zr_tmp_261.to_string() })) });
    if !(err_131).is_some() {
        println!("{}", (value_131).unwrap());
    } else {
        println!("{}", (err_131).as_ref().unwrap());
    }
    let (value_132, err_132) = (match <usize as ::std::convert::TryFrom<u128>>::try_from(n_u128) { ::std::result::Result::Ok(__zr_tmp_262) => (Some(__zr_tmp_262), None), ::std::result::Result::Err(__zr_tmp_263) => (None, Some(ZrError { msg: __zr_tmp_263.to_string() })) });
    if !(err_132).is_some() {
        println!("{}", (value_132).unwrap());
    } else {
        println!("{}", (err_132).as_ref().unwrap());
    }
    let n_usize: usize = 7usize;
    let (value_133, err_133) = (match <i8 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_264) => (Some(__zr_tmp_264), None), ::std::result::Result::Err(__zr_tmp_265) => (None, Some(ZrError { msg: __zr_tmp_265.to_string() })) });
    if !(err_133).is_some() {
        println!("{}", (value_133).unwrap());
    } else {
        println!("{}", (err_133).as_ref().unwrap());
    }
    let (value_134, err_134) = (match <i16 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_266) => (Some(__zr_tmp_266), None), ::std::result::Result::Err(__zr_tmp_267) => (None, Some(ZrError { msg: __zr_tmp_267.to_string() })) });
    if !(err_134).is_some() {
        println!("{}", (value_134).unwrap());
    } else {
        println!("{}", (err_134).as_ref().unwrap());
    }
    let (value_135, err_135) = (match <i32 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_268) => (Some(__zr_tmp_268), None), ::std::result::Result::Err(__zr_tmp_269) => (None, Some(ZrError { msg: __zr_tmp_269.to_string() })) });
    if !(err_135).is_some() {
        println!("{}", (value_135).unwrap());
    } else {
        println!("{}", (err_135).as_ref().unwrap());
    }
    let (value_136, err_136) = (match <i64 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_270) => (Some(__zr_tmp_270), None), ::std::result::Result::Err(__zr_tmp_271) => (None, Some(ZrError { msg: __zr_tmp_271.to_string() })) });
    if !(err_136).is_some() {
        println!("{}", (value_136).unwrap());
    } else {
        println!("{}", (err_136).as_ref().unwrap());
    }
    let (value_137, err_137) = (match <i128 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_272) => (Some(__zr_tmp_272), None), ::std::result::Result::Err(__zr_tmp_273) => (None, Some(ZrError { msg: __zr_tmp_273.to_string() })) });
    if !(err_137).is_some() {
        println!("{}", (value_137).unwrap());
    } else {
        println!("{}", (err_137).as_ref().unwrap());
    }
    let (value_138, err_138) = (match <isize as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_274) => (Some(__zr_tmp_274), None), ::std::result::Result::Err(__zr_tmp_275) => (None, Some(ZrError { msg: __zr_tmp_275.to_string() })) });
    if !(err_138).is_some() {
        println!("{}", (value_138).unwrap());
    } else {
        println!("{}", (err_138).as_ref().unwrap());
    }
    let (value_139, err_139) = (match <u8 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_276) => (Some(__zr_tmp_276), None), ::std::result::Result::Err(__zr_tmp_277) => (None, Some(ZrError { msg: __zr_tmp_277.to_string() })) });
    if !(err_139).is_some() {
        println!("{}", (value_139).unwrap());
    } else {
        println!("{}", (err_139).as_ref().unwrap());
    }
    let (value_140, err_140) = (match <u16 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_278) => (Some(__zr_tmp_278), None), ::std::result::Result::Err(__zr_tmp_279) => (None, Some(ZrError { msg: __zr_tmp_279.to_string() })) });
    if !(err_140).is_some() {
        println!("{}", (value_140).unwrap());
    } else {
        println!("{}", (err_140).as_ref().unwrap());
    }
    let (value_141, err_141) = (match <u32 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_280) => (Some(__zr_tmp_280), None), ::std::result::Result::Err(__zr_tmp_281) => (None, Some(ZrError { msg: __zr_tmp_281.to_string() })) });
    if !(err_141).is_some() {
        println!("{}", (value_141).unwrap());
    } else {
        println!("{}", (err_141).as_ref().unwrap());
    }
    let (value_142, err_142) = (match <u64 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_282) => (Some(__zr_tmp_282), None), ::std::result::Result::Err(__zr_tmp_283) => (None, Some(ZrError { msg: __zr_tmp_283.to_string() })) });
    if !(err_142).is_some() {
        println!("{}", (value_142).unwrap());
    } else {
        println!("{}", (err_142).as_ref().unwrap());
    }
    let (value_143, err_143) = (match <u128 as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_284) => (Some(__zr_tmp_284), None), ::std::result::Result::Err(__zr_tmp_285) => (None, Some(ZrError { msg: __zr_tmp_285.to_string() })) });
    if !(err_143).is_some() {
        println!("{}", (value_143).unwrap());
    } else {
        println!("{}", (err_143).as_ref().unwrap());
    }
    let (value_144, err_144) = (match <usize as ::std::convert::TryFrom<usize>>::try_from(n_usize) { ::std::result::Result::Ok(__zr_tmp_286) => (Some(__zr_tmp_286), None), ::std::result::Result::Err(__zr_tmp_287) => (None, Some(ZrError { msg: __zr_tmp_287.to_string() })) });
    if !(err_144).is_some() {
        println!("{}", (value_144).unwrap());
    } else {
        println!("{}", (err_144).as_ref().unwrap());
    }
    let (decimal, decimalErr) = (match <f64 as ::std::convert::TryFrom<f32>>::try_from(3.5f32) { ::std::result::Result::Ok(__zr_tmp_288) => (Some(__zr_tmp_288), None), ::std::result::Result::Err(__zr_tmp_289) => (None, Some(ZrError { msg: __zr_tmp_289.to_string() })) });
    if !(decimalErr).is_some() {
        println!("{}", (decimal).unwrap());
    } else {
        println!("{}", (decimalErr).as_ref().unwrap());
    }
    let (same, sameErr) = (match <f64 as ::std::convert::TryFrom<f64>>::try_from(2.5) { ::std::result::Result::Ok(__zr_tmp_290) => (Some(__zr_tmp_290), None), ::std::result::Result::Err(__zr_tmp_291) => (None, Some(ZrError { msg: __zr_tmp_291.to_string() })) });
    if !(sameErr).is_some() {
        println!("{}", (same).unwrap());
    } else {
        println!("{}", (sameErr).as_ref().unwrap());
    }
    let (precise, preciseErr) = (match <f64 as ::std::convert::TryFrom<i32>>::try_from(2147483647) { ::std::result::Result::Ok(__zr_tmp_292) => (Some(__zr_tmp_292), None), ::std::result::Result::Err(__zr_tmp_293) => (None, Some(ZrError { msg: __zr_tmp_293.to_string() })) });
    if !(preciseErr).is_some() {
        println!("{}", (precise).unwrap());
    } else {
        println!("{}", (preciseErr).as_ref().unwrap());
    }
}
