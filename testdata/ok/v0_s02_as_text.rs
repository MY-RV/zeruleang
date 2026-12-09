#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_as_text.zr. No editar.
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

fn inspect(pair: &(Option<i32>, Option<ZrError>)) {
    println!("pair passed");
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let (n_0, err_0) = (match (("42").to_string()).parse::<i32>() { ::std::result::Result::Ok(__zr_tmp_0) => (Some(__zr_tmp_0), None), ::std::result::Result::Err(__zr_tmp_1) => (None, Some(ZrError { msg: __zr_tmp_1.to_string() })) });
    if !(err_0).is_some() {
        println!("{}", (n_0).unwrap());
    } else {
        println!("{}", (err_0).as_ref().unwrap());
    }
    let (n_1, err_1) = (match (("-42").to_string()).parse::<i32>() { ::std::result::Result::Ok(__zr_tmp_2) => (Some(__zr_tmp_2), None), ::std::result::Result::Err(__zr_tmp_3) => (None, Some(ZrError { msg: __zr_tmp_3.to_string() })) });
    if !(err_1).is_some() {
        println!("{}", (n_1).unwrap());
    } else {
        println!("{}", (err_1).as_ref().unwrap());
    }
    let (n_2, err_2) = (match (("255").to_string()).parse::<u8>() { ::std::result::Result::Ok(__zr_tmp_4) => (Some(__zr_tmp_4), None), ::std::result::Result::Err(__zr_tmp_5) => (None, Some(ZrError { msg: __zr_tmp_5.to_string() })) });
    if !(err_2).is_some() {
        println!("{}", (n_2).unwrap());
    } else {
        println!("{}", (err_2).as_ref().unwrap());
    }
    let (n_3, err_3) = (match (("3.5").to_string()).parse::<f64>() { ::std::result::Result::Ok(__zr_tmp_6) => if __zr_tmp_6.is_finite() { (Some(__zr_tmp_6), None) } else { (None, Some(ZrError { msg: String::from("número fuera de rango") })) }, ::std::result::Result::Err(__zr_tmp_7) => (None, Some(ZrError { msg: __zr_tmp_7.to_string() })) });
    if !(err_3).is_some() {
        println!("{}", (n_3).unwrap());
    } else {
        println!("{}", (err_3).as_ref().unwrap());
    }
    let (n_4, err_4) = (match (("3.5").to_string()).parse::<f32>() { ::std::result::Result::Ok(__zr_tmp_8) => if __zr_tmp_8.is_finite() { (Some(__zr_tmp_8), None) } else { (None, Some(ZrError { msg: String::from("número fuera de rango") })) }, ::std::result::Result::Err(__zr_tmp_9) => (None, Some(ZrError { msg: __zr_tmp_9.to_string() })) });
    if !(err_4).is_some() {
        println!("{}", (n_4).unwrap());
    } else {
        println!("{}", (err_4).as_ref().unwrap());
    }
    let (n_5, err_5) = (match (("nope").to_string()).parse::<i32>() { ::std::result::Result::Ok(__zr_tmp_10) => (Some(__zr_tmp_10), None), ::std::result::Result::Err(__zr_tmp_11) => (None, Some(ZrError { msg: __zr_tmp_11.to_string() })) });
    if !(err_5).is_some() {
        println!("{}", (n_5).unwrap());
    } else {
        println!("{}", (err_5).as_ref().unwrap());
    }
    let (n_6, err_6) = (match (("256").to_string()).parse::<u8>() { ::std::result::Result::Ok(__zr_tmp_12) => (Some(__zr_tmp_12), None), ::std::result::Result::Err(__zr_tmp_13) => (None, Some(ZrError { msg: __zr_tmp_13.to_string() })) });
    if !(err_6).is_some() {
        println!("{}", (n_6).unwrap());
    } else {
        println!("{}", (err_6).as_ref().unwrap());
    }
    let (n_7, err_7) = (match (("-1").to_string()).parse::<u8>() { ::std::result::Result::Ok(__zr_tmp_14) => (Some(__zr_tmp_14), None), ::std::result::Result::Err(__zr_tmp_15) => (None, Some(ZrError { msg: __zr_tmp_15.to_string() })) });
    if !(err_7).is_some() {
        println!("{}", (n_7).unwrap());
    } else {
        println!("{}", (err_7).as_ref().unwrap());
    }
    let (n_8, err_8) = (match (("99999999999999999999999999999999999999999999").to_string()).parse::<i128>() { ::std::result::Result::Ok(__zr_tmp_16) => (Some(__zr_tmp_16), None), ::std::result::Result::Err(__zr_tmp_17) => (None, Some(ZrError { msg: __zr_tmp_17.to_string() })) });
    if !(err_8).is_some() {
        println!("{}", (n_8).unwrap());
    } else {
        println!("{}", (err_8).as_ref().unwrap());
    }
    let (n_9, err_9) = (match (("").to_string()).parse::<i32>() { ::std::result::Result::Ok(__zr_tmp_18) => (Some(__zr_tmp_18), None), ::std::result::Result::Err(__zr_tmp_19) => (None, Some(ZrError { msg: __zr_tmp_19.to_string() })) });
    if !(err_9).is_some() {
        println!("{}", (n_9).unwrap());
    } else {
        println!("{}", (err_9).as_ref().unwrap());
    }
    let (n_10, err_10) = (match (("x").to_string()).parse::<f64>() { ::std::result::Result::Ok(__zr_tmp_20) => if __zr_tmp_20.is_finite() { (Some(__zr_tmp_20), None) } else { (None, Some(ZrError { msg: String::from("número fuera de rango") })) }, ::std::result::Result::Err(__zr_tmp_21) => (None, Some(ZrError { msg: __zr_tmp_21.to_string() })) });
    if !(err_10).is_some() {
        println!("{}", (n_10).unwrap());
    } else {
        println!("{}", (err_10).as_ref().unwrap());
    }
    let (n_11, err_11) = (match (("1e400").to_string()).parse::<f64>() { ::std::result::Result::Ok(__zr_tmp_22) => if __zr_tmp_22.is_finite() { (Some(__zr_tmp_22), None) } else { (None, Some(ZrError { msg: String::from("número fuera de rango") })) }, ::std::result::Result::Err(__zr_tmp_23) => (None, Some(ZrError { msg: __zr_tmp_23.to_string() })) });
    if !(err_11).is_some() {
        println!("{}", (n_11).unwrap());
    } else {
        println!("{}", (err_11).as_ref().unwrap());
    }
    let (n_12, err_12) = (match (("3.5e38").to_string()).parse::<f32>() { ::std::result::Result::Ok(__zr_tmp_24) => if __zr_tmp_24.is_finite() { (Some(__zr_tmp_24), None) } else { (None, Some(ZrError { msg: String::from("número fuera de rango") })) }, ::std::result::Result::Err(__zr_tmp_25) => (None, Some(ZrError { msg: __zr_tmp_25.to_string() })) });
    if !(err_12).is_some() {
        println!("{}", (n_12).unwrap());
    } else {
        println!("{}", (err_12).as_ref().unwrap());
    }
    let (n_13, err_13) = (match (("NaN").to_string()).parse::<f64>() { ::std::result::Result::Ok(__zr_tmp_26) => if __zr_tmp_26.is_finite() { (Some(__zr_tmp_26), None) } else { (None, Some(ZrError { msg: String::from("número fuera de rango") })) }, ::std::result::Result::Err(__zr_tmp_27) => (None, Some(ZrError { msg: __zr_tmp_27.to_string() })) });
    if !(err_13).is_some() {
        println!("{}", (n_13).unwrap());
    } else {
        println!("{}", (err_13).as_ref().unwrap());
    }
    let (n_14, err_14) = (match (("inf").to_string()).parse::<f32>() { ::std::result::Result::Ok(__zr_tmp_28) => if __zr_tmp_28.is_finite() { (Some(__zr_tmp_28), None) } else { (None, Some(ZrError { msg: String::from("número fuera de rango") })) }, ::std::result::Result::Err(__zr_tmp_29) => (None, Some(ZrError { msg: __zr_tmp_29.to_string() })) });
    if !(err_14).is_some() {
        println!("{}", (n_14).unwrap());
    } else {
        println!("{}", (err_14).as_ref().unwrap());
    }
    inspect(&((match (("42").to_string()).parse::<i32>() { ::std::result::Result::Ok(__zr_tmp_30) => (Some(__zr_tmp_30), None), ::std::result::Result::Err(__zr_tmp_31) => (None, Some(ZrError { msg: __zr_tmp_31.to_string() })) })));
    let original: String = String::from("17");
    let (parsed, parseErr) = (match ((&original).to_string()).parse::<i16>() { ::std::result::Result::Ok(__zr_tmp_32) => (Some(__zr_tmp_32), None), ::std::result::Result::Err(__zr_tmp_33) => (None, Some(ZrError { msg: __zr_tmp_33.to_string() })) });
    if !(parseErr).is_some() {
        println!("{}", (parsed).unwrap());
    } else {
        println!("{}", (parseErr).as_ref().unwrap());
    }
    println!("{}", original);
}
