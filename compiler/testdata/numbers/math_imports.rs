#![forbid(unsafe_code)]
// Generado por zer desde math_imports.zr. No editar.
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

pub(crate) trait ZrPrint { fn render(&self, out: &mut ::std::string::String, nested: bool); }
impl crate::ZrPrint for i32 {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        ::std::fmt::Write::write_fmt(out, format_args!("{}", self)).unwrap();
    }
}
impl<T: crate::ZrPrint + ?Sized> crate::ZrPrint for &T {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        crate::ZrPrint::render(&**self, out, nested);
    }
}
impl<T: crate::ZrPrint + ?Sized> crate::ZrPrint for &mut T {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        crate::ZrPrint::render(&**self, out, nested);
    }
}
impl<T: crate::ZrPrint> crate::ZrPrint for ::std::vec::Vec<T> {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push('[');
        for (i, item) in (self).iter().enumerate() {
            if i != 0 { out.push_str(", "); }
            crate::ZrPrint::render(item, out, true);
        }
        out.push(']');
    }
}
impl<T: crate::ZrPrint> crate::ZrPrint for [T] {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push('[');
        for (i, item) in (self).iter().enumerate() {
            if i != 0 { out.push_str(", "); }
            crate::ZrPrint::render(item, out, true);
        }
        out.push(']');
    }
}

fn max(a: &str, b: &str) -> String {
    return format!("{}/{}", a, b);
}

fn pass<T: ::std::clone::Clone + 'static>(xs: Vec<T>) -> Vec<T> {
    return xs;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let decimal: f32 = ::std::primitive::f32::max(4f32, 9.5f32);
    let mixed: i32 = <::std::primitive::i32 as ::std::cmp::Ord>::max(i32::from(4i8), 9);
    println!("{} {} {} {} {}", ::std::primitive::i32::checked_isqrt(81).unwrap_or_else(|| ::std::panic::panic_any(crate::zr_rt::MathLimitation("raíz cuadrada de un entero negativo"))), ::std::primitive::i32::checked_isqrt(25).unwrap_or_else(|| ::std::panic::panic_any(crate::zr_rt::MathLimitation("raíz cuadrada de un entero negativo"))), decimal, mixed, (3.141592653589793));
    println!("{}", max("uno", "dos"));
    let xs: Vec<i32> = vec![-3, 0, 4];
    println!("{}", { let mut __zr_out_0 = String::new(); crate::ZrPrint::render(&(pass::<i32>({ let __zr_tmp_3 = &(xs); let mut __zr_tmp_1 = __zr_tmp_3.iter().copied(); let __zr_tmp_4 = &(::std::boxed::Box::new(move |__zr_arg_4: i32| ::std::primitive::i32::abs(__zr_arg_4))); let mut __zr_tmp_5 = ::std::vec::Vec::new(); while let Some(__zr_tmp_2) = ::std::iter::Iterator::next(&mut __zr_tmp_1) { __zr_tmp_5.push((__zr_tmp_4)(__zr_tmp_2)); } __zr_tmp_5 })), &mut __zr_out_0, false); __zr_out_0 });
    let root: ::std::boxed::Box<dyn Fn(f32) -> f32 + '_> = ::std::boxed::Box::new(|__zr_arg_5: f32| ::std::primitive::f32::sqrt(__zr_arg_5));
    let rootOnMath: ::std::boxed::Box<dyn Fn(i32) -> i32 + '_> = ::std::boxed::Box::new(|__zr_arg_6: i32| ::std::primitive::i32::checked_isqrt(__zr_arg_6).unwrap_or_else(|| ::std::panic::panic_any(crate::zr_rt::MathLimitation("raíz cuadrada de un entero negativo"))));
    println!("{} {}", (root)(16.0f32), (rootOnMath)(25));
    let hyp: f64 = ::std::primitive::f64::hypot(f64::from(3.0f32), 4.0);
    let angle: f32 = ::std::primitive::f32::round(::std::primitive::f32::to_degrees(::std::primitive::f32::atan2(1f32, -1.0f32)));
    let bounded: i32 = ({ let __zr_clamp_7: ::std::primitive::i32 = i32::from(8i8); let __zr_min_8: ::std::primitive::i32 = i32::from(-5i16); let __zr_max_9: ::std::primitive::i32 = 6; if __zr_min_8 > __zr_max_9 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_7 < __zr_min_8 { __zr_min_8 } else if __zr_clamp_7 > __zr_max_9 { __zr_max_9 } else { __zr_clamp_7 } });
    println!("{} {} {} {}", hyp, angle, bounded, ::std::primitive::f32::min(f32::from(1i16), 2.0f32));
    println!("{} {}", ({ let __zr_clamp_10: ::std::primitive::i32 = 1000; let __zr_min_11: ::std::primitive::i32 = i32::from(0i8); let __zr_max_12: ::std::primitive::i32 = 2000; if __zr_min_11 > __zr_max_12 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_10 < __zr_min_11 { __zr_min_11 } else if __zr_clamp_10 > __zr_max_12 { __zr_max_12 } else { __zr_clamp_10 } }), ({ let __zr_clamp_13: ::std::primitive::i32 = i32::from(127i8); let __zr_min_14: ::std::primitive::i32 = 200; let __zr_max_15: ::std::primitive::i32 = 300; if __zr_min_14 > __zr_max_15 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_13 < __zr_min_14 { __zr_min_14 } else if __zr_clamp_13 > __zr_max_15 { __zr_max_15 } else { __zr_clamp_13 } }));
    let exponent: u8 = 3u8;
    println!("{} {}", i32::checked_pow(2, u32::from(exponent)).expect("attempt to calculate with overflow"), ::std::primitive::f64::round(::std::primitive::f64::log(81.0, f64::from(3.0f32))));
}

mod zr_math {
}
