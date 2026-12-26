#![forbid(unsafe_code)]
// Generado por zer desde math_decimals.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

mod zr_rt {
    pub(super) struct MathLimitation(pub(super) &'static str);
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        if let Some(e) = payload.downcast_ref::<MathLimitation>() { return e.0.to_string(); }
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
    println!("{} {}", ::std::primitive::f32::sqrt(9.0f32), ::std::primitive::f64::sqrt(9.0));
    println!("{} {}", ::std::primitive::f32::round(::std::primitive::f32::cbrt(-8.0f32)), ::std::primitive::f64::round(::std::primitive::f64::cbrt(-8.0)));
    let x: f32 = 2.0f32;
    let y: f64 = 2.0;
    println!("{} {} {} {}", ::std::primitive::f32::powf(x, 3f32), ::std::primitive::f64::powf(y, 3f64), ::std::primitive::f32::powf(9.0f32, 0.5f32), ::std::primitive::f64::powf(9.0, 0.5));
    println!("{} {}", ::std::primitive::f32::round(::std::primitive::f32::exp(1.0f32)), ::std::primitive::f64::round(::std::primitive::f64::exp(1.0)));
    println!("{} {}", ::std::primitive::f32::round(::std::primitive::f32::ln(54.59815f32)), ::std::primitive::f64::round(::std::primitive::f64::ln(54.59815)));
    println!("{} {} {} {}", ::std::primitive::f32::log2(8.0f32), ::std::primitive::f64::log2(8.0), ::std::primitive::f32::log10(100.0f32), ::std::primitive::f64::log10(100.0));
    println!("{} {}", ::std::primitive::f32::round(::std::primitive::f32::log(81.0f32, 3.0f32)), ::std::primitive::f64::round(::std::primitive::f64::log(81.0, 3.0)));
    println!("{} {}", ::std::primitive::f32::round(::std::primitive::f32::sin(1.5707963f32)), ::std::primitive::f64::round(::std::primitive::f64::sin(1.5707963)));
    println!("{} {}", ::std::primitive::f32::round(::std::primitive::f32::cos(3.1415927f32)), ::std::primitive::f64::round(::std::primitive::f64::cos(3.1415927)));
    println!("{} {}", ::std::primitive::f32::round(::std::primitive::f32::tan(0.7853982f32)), ::std::primitive::f64::round(::std::primitive::f64::tan(0.7853982)));
    println!("{} {}", ::std::primitive::f32::round(::std::primitive::f32::to_degrees(::std::primitive::f32::asin(1.0f32))), ::std::primitive::f64::round(::std::primitive::f64::to_degrees(::std::primitive::f64::asin(1.0))));
    println!("{} {}", ::std::primitive::f32::round(::std::primitive::f32::to_degrees(::std::primitive::f32::acos(-1.0f32))), ::std::primitive::f64::round(::std::primitive::f64::to_degrees(::std::primitive::f64::acos(-1.0))));
    println!("{} {}", ::std::primitive::f32::round(::std::primitive::f32::to_degrees(::std::primitive::f32::atan(1.0f32))), ::std::primitive::f64::round(::std::primitive::f64::to_degrees(::std::primitive::f64::atan(1.0))));
    println!("{} {}", ::std::primitive::f32::round(::std::primitive::f32::to_degrees(::std::primitive::f32::atan2(1.0f32, -1.0f32))), ::std::primitive::f64::round(::std::primitive::f64::to_degrees(::std::primitive::f64::atan2(1.0, -1.0))));
    println!("{} {}", ::std::primitive::f32::round(::std::primitive::f32::sinh(1.0f32)), ::std::primitive::f64::round(::std::primitive::f64::sinh(1.0)));
    println!("{} {}", ::std::primitive::f32::round(::std::primitive::f32::cosh(2.0f32)), ::std::primitive::f64::round(::std::primitive::f64::cosh(2.0)));
    println!("{} {}", ::std::primitive::f32::round(::std::primitive::f32::tanh(1.0f32) * 10f32), ::std::primitive::f64::round(::std::primitive::f64::tanh(1.0) * 10f64));
    println!("{} {}", ::std::primitive::f32::hypot(3.0f32, 4.0f32), ::std::primitive::f64::hypot(3.0, 4.0));
    println!("{} {}", ::std::primitive::f32::round(::std::primitive::f32::to_radians(60.0f32) * 100f32), ::std::primitive::f64::round(::std::primitive::f64::to_radians(60.0) * 100f64));
    println!("{} {} {} {}", ::std::primitive::f32::floor(-1.25f32), ::std::primitive::f64::floor(-1.25), ::std::primitive::f32::ceil(-1.25f32), ::std::primitive::f64::ceil(-1.25));
    println!("{} {} {} {} {} {}", ({ let __zr_sign_0: ::std::primitive::f32 = x; if __zr_sign_0 == 0.0 { 0.0 } else { __zr_sign_0.signum() } }), ({ let __zr_sign_1: ::std::primitive::f64 = y; if __zr_sign_1 == 0.0 { 0.0 } else { __zr_sign_1.signum() } }), ({ let __zr_sign_2: ::std::primitive::f32 = -x; if __zr_sign_2 == 0.0 { 0.0 } else { __zr_sign_2.signum() } }), ({ let __zr_sign_3: ::std::primitive::f64 = -y; if __zr_sign_3 == 0.0 { 0.0 } else { __zr_sign_3.signum() } }), ({ let __zr_sign_4: ::std::primitive::f32 = 0.0f32; if __zr_sign_4 == 0.0 { 0.0 } else { __zr_sign_4.signum() } }), ({ let __zr_sign_5: ::std::primitive::f64 = 0.0; if __zr_sign_5 == 0.0 { 0.0 } else { __zr_sign_5.signum() } }));
    println!("{} {}", ({ let __zr_sign_6: ::std::primitive::f32 = -0.0f32; if __zr_sign_6 == 0.0 { 0.0 } else { __zr_sign_6.signum() } }) == 0.0f32, ({ let __zr_sign_7: ::std::primitive::f64 = -0.0; if __zr_sign_7 == 0.0 { 0.0 } else { __zr_sign_7.signum() } }) == 0.0);
    println!("{} {}", ({ let __zr_clamp_8: ::std::primitive::f32 = 0.5f32; let __zr_min_9: ::std::primitive::f32 = 1.0f32; let __zr_max_10: ::std::primitive::f32 = 3.0f32; if __zr_min_9 > __zr_max_10 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_8 < __zr_min_9 { __zr_min_9 } else if __zr_clamp_8 > __zr_max_10 { __zr_max_10 } else { __zr_clamp_8 } }), ({ let __zr_clamp_11: ::std::primitive::f64 = 0.5; let __zr_min_12: ::std::primitive::f64 = 1.0; let __zr_max_13: ::std::primitive::f64 = 3.0; if __zr_min_12 > __zr_max_13 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_11 < __zr_min_12 { __zr_min_12 } else if __zr_clamp_11 > __zr_max_13 { __zr_max_13 } else { __zr_clamp_11 } }));
    println!("{} {}", ({ let __zr_clamp_14: ::std::primitive::f32 = x; let __zr_min_15: ::std::primitive::f32 = 1.0f32; let __zr_max_16: ::std::primitive::f32 = 3.0f32; if __zr_min_15 > __zr_max_16 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_14 < __zr_min_15 { __zr_min_15 } else if __zr_clamp_14 > __zr_max_16 { __zr_max_16 } else { __zr_clamp_14 } }), ({ let __zr_clamp_17: ::std::primitive::f64 = y; let __zr_min_18: ::std::primitive::f64 = 1.0; let __zr_max_19: ::std::primitive::f64 = 3.0; if __zr_min_18 > __zr_max_19 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_17 < __zr_min_18 { __zr_min_18 } else if __zr_clamp_17 > __zr_max_19 { __zr_max_19 } else { __zr_clamp_17 } }));
    println!("{} {}", ({ let __zr_clamp_20: ::std::primitive::f32 = 4.5f32; let __zr_min_21: ::std::primitive::f32 = 1.0f32; let __zr_max_22: ::std::primitive::f32 = 3.0f32; if __zr_min_21 > __zr_max_22 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_20 < __zr_min_21 { __zr_min_21 } else if __zr_clamp_20 > __zr_max_22 { __zr_max_22 } else { __zr_clamp_20 } }), ({ let __zr_clamp_23: ::std::primitive::f64 = 4.5; let __zr_min_24: ::std::primitive::f64 = 1.0; let __zr_max_25: ::std::primitive::f64 = 3.0; if __zr_min_24 > __zr_max_25 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_23 < __zr_min_24 { __zr_min_24 } else if __zr_clamp_23 > __zr_max_25 { __zr_max_25 } else { __zr_clamp_23 } }));
    let zero32: f32 = 0.0f32;
    let zero64: f64 = 0.0;
    let nan32: f32 = zero32 / zero32;
    let nan64: f64 = zero64 / zero64;
    let inf32: f32 = 1.0f32 / zero32;
    let inf64: f64 = -1.0 / zero64;
    println!("{} {} {} {}", ::std::primitive::f32::is_nan(nan32), ::std::primitive::f64::is_nan(nan64), ::std::primitive::f32::is_nan(({ let __zr_sign_26: ::std::primitive::f32 = nan32; if __zr_sign_26 == 0.0 { 0.0 } else { __zr_sign_26.signum() } })), ::std::primitive::f64::is_nan(({ let __zr_sign_27: ::std::primitive::f64 = nan64; if __zr_sign_27 == 0.0 { 0.0 } else { __zr_sign_27.signum() } })));
    println!("{} {} {} {}", ::std::primitive::f32::is_infinite(inf32), ::std::primitive::f64::is_infinite(inf64), ::std::primitive::f32::is_infinite(nan32), ::std::primitive::f64::is_infinite(nan64));
    println!("{} {} {} {} {} {}", ::std::primitive::f32::is_finite(x), ::std::primitive::f64::is_finite(y), ::std::primitive::f32::is_finite(inf32), ::std::primitive::f64::is_finite(inf64), ::std::primitive::f32::is_finite(nan32), ::std::primitive::f64::is_finite(nan64));
    println!("{} {}", ::std::primitive::f32::is_nan(({ let __zr_clamp_28: ::std::primitive::f32 = nan32; let __zr_min_29: ::std::primitive::f32 = 1.0f32; let __zr_max_30: ::std::primitive::f32 = 3.0f32; if __zr_min_29 > __zr_max_30 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_28 < __zr_min_29 { __zr_min_29 } else if __zr_clamp_28 > __zr_max_30 { __zr_max_30 } else { __zr_clamp_28 } })), ::std::primitive::f64::is_nan(({ let __zr_clamp_31: ::std::primitive::f64 = nan64; let __zr_min_32: ::std::primitive::f64 = 1.0; let __zr_max_33: ::std::primitive::f64 = 3.0; if __zr_min_32 > __zr_max_33 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_31 < __zr_min_32 { __zr_min_32 } else if __zr_clamp_31 > __zr_max_33 { __zr_max_33 } else { __zr_clamp_31 } })));
    println!("{} {}", ({ let __zr_clamp_34: ::std::primitive::f32 = x; let __zr_min_35: ::std::primitive::f32 = nan32; let __zr_max_36: ::std::primitive::f32 = 1.5f32; if __zr_min_35 > __zr_max_36 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_34 < __zr_min_35 { __zr_min_35 } else if __zr_clamp_34 > __zr_max_36 { __zr_max_36 } else { __zr_clamp_34 } }), ({ let __zr_clamp_37: ::std::primitive::f64 = y; let __zr_min_38: ::std::primitive::f64 = nan64; let __zr_max_39: ::std::primitive::f64 = 1.5; if __zr_min_38 > __zr_max_39 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_37 < __zr_min_38 { __zr_min_38 } else if __zr_clamp_37 > __zr_max_39 { __zr_max_39 } else { __zr_clamp_37 } }));
    println!("{} {}", ({ let __zr_clamp_40: ::std::primitive::f32 = x; let __zr_min_41: ::std::primitive::f32 = 2.5f32; let __zr_max_42: ::std::primitive::f32 = nan32; if __zr_min_41 > __zr_max_42 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_40 < __zr_min_41 { __zr_min_41 } else if __zr_clamp_40 > __zr_max_42 { __zr_max_42 } else { __zr_clamp_40 } }), ({ let __zr_clamp_43: ::std::primitive::f64 = y; let __zr_min_44: ::std::primitive::f64 = 2.5; let __zr_max_45: ::std::primitive::f64 = nan64; if __zr_min_44 > __zr_max_45 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_43 < __zr_min_44 { __zr_min_44 } else if __zr_clamp_43 > __zr_max_45 { __zr_max_45 } else { __zr_clamp_43 } }));
}

mod zr_math {
}
