#![forbid(unsafe_code)]
// Generado por zer desde fixed.zr. No editar.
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

fn sumar<const N: usize>(xs: [i32; N]) -> i32 {
    let mut total: i32 = 0;
    for x in (&(xs)).iter() {
        total += (*x);
    }
    return total;
}

fn resumir<const N: usize>(xs: [i32; N]) -> i32 {
    return sumar::<N>((&(xs)).clone());
}

fn primero(xs: &[i32]) -> i32 {
    return (xs)[(0) as usize];
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut xs: [i32; 4] = [1, 2, 3, 4];
    {
        let __zr_tmp_0 = 10;
        let __zr_tmp_1 = (0) as usize;
        let _ = &((xs)[__zr_tmp_1]);
        (xs)[__zr_tmp_1] = __zr_tmp_0;
    }
    println!("vista {} {}", primero(&(&(xs))[..]), ((xs).len()));
    let mut lista: Vec<i32> = (&(xs)).to_vec();
    { let __zr_tmp_2 = 5; let __zr_tmp_3 = &mut (lista); __zr_tmp_3.push(__zr_tmp_2);  };
    let (ys, err) = (match { let __zr_tmp_4 = &(&(lista))[..]; <&[i32; 4] as ::std::convert::TryFrom<&[i32]>>::try_from(__zr_tmp_4).cloned().map_err(|_| ZrError::from(format!("largo de arreglo incorrecto: se esperaba {}, llegó {}", 4, __zr_tmp_4.len()))) } { ::std::result::Result::Ok(__zr_value_5) => (Some(__zr_value_5), None), ::std::result::Result::Err(__zr_error_6) => (None, Some(__zr_error_6)) });
    if (err).is_some() {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err).as_ref().unwrap())));
    } else {
        println!("{}", (((ys).as_ref().unwrap()).len()));
    }
    let mut copia: [i32; 4] = (&(xs)).clone();
    { let __zr_tmp_7 = 0usize; let __zr_tmp_8 = 1usize; let __zr_tmp_9 = &mut (copia); __zr_tmp_9.swap(__zr_tmp_7, __zr_tmp_8);  };
    println!("swap {} {}", (copia)[(0) as usize], (copia)[(1) as usize]);
    { let __zr_tmp_10 = &mut (copia); __zr_tmp_10.sort();  };
    println!("sort {} {}", (copia)[(0) as usize], (copia)[(3) as usize]);
    { let __zr_tmp_11 = 7; let __zr_tmp_12 = &mut (copia); __zr_tmp_12.fill(__zr_tmp_11);  };
    println!("fill {} {}", (copia)[(0) as usize], (copia)[(3) as usize]);
    { let __zr_tmp_13 = (&(xs)).clone(); let __zr_tmp_14 = &mut (copia); *__zr_tmp_14 = __zr_tmp_13;  };
    println!("copyFrom {} {} {}", (copia)[(0) as usize], (xs)[(0) as usize], ((lista).len()));
    let mut ampliado: [i32; 5] = [0, 0, 0, 0, 0];
    { let __zr_tmp_15 = <&[i32; 5] as ::std::convert::TryFrom<&[i32]>>::try_from(&(&(lista))[..]).cloned().unwrap_or_else(|_| panic!("copyFrom necesita dos arreglos del mismo largo")); let __zr_tmp_16 = &mut (ampliado); *__zr_tmp_16 = __zr_tmp_15;  };
    println!("copyFrom dinámico {}", (ampliado)[(4) as usize]);
    let etiquetas: [String; 4] = { let __zr_tmp_17 = &(copia); let __zr_tmp_18 = &(::std::boxed::Box::new(|n: i32| format!("v{}", n))); ::std::array::from_fn::<_, 4, _>(|__zr_tmp_19| { let __zr_tmp_20 = &__zr_tmp_17[__zr_tmp_19]; (__zr_tmp_18)((*__zr_tmp_20)) }) };
    println!("map {} {}", ((etiquetas)[(0) as usize]).as_str(), ((etiquetas).len()));
    println!("buscar {} {} {} {}", ({ let __zr_tmp_23 = &(copia); let mut __zr_tmp_21 = __zr_tmp_23.iter().copied(); let __zr_tmp_24 = 1usize; let mut __zr_tmp_25 = None; let mut __zr_tmp_26: usize = 0; while let Some(__zr_tmp_22) = ::std::iter::Iterator::next(&mut __zr_tmp_21) { if __zr_tmp_26 == __zr_tmp_24 { __zr_tmp_25 = Some(__zr_tmp_22); break; } __zr_tmp_26 += 1; } __zr_tmp_25 }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), !({ let __zr_tmp_29 = &(copia); let mut __zr_tmp_27 = __zr_tmp_29.iter().copied(); let __zr_tmp_30 = 4usize; let mut __zr_tmp_31 = None; let mut __zr_tmp_32: usize = 0; while let Some(__zr_tmp_28) = ::std::iter::Iterator::next(&mut __zr_tmp_27) { if __zr_tmp_32 == __zr_tmp_30 { __zr_tmp_31 = Some(__zr_tmp_28); break; } __zr_tmp_32 += 1; } __zr_tmp_31 }).is_some(), { let __zr_tmp_35 = &(copia); let mut __zr_tmp_33 = __zr_tmp_35.iter().copied(); let __zr_tmp_36 = 10; let mut __zr_tmp_37 = false; while let Some(__zr_tmp_34) = ::std::iter::Iterator::next(&mut __zr_tmp_33) { if __zr_tmp_34 == __zr_tmp_36 { __zr_tmp_37 = true; break; } } __zr_tmp_37 }, { let __zr_tmp_41 = &(copia); let mut __zr_tmp_39 = __zr_tmp_41.iter().copied(); let __zr_tmp_42 = 5; let mut __zr_tmp_43 = false; while let Some(__zr_tmp_40) = ::std::iter::Iterator::next(&mut __zr_tmp_39) { if __zr_tmp_40 == __zr_tmp_42 { __zr_tmp_43 = true; break; } } __zr_tmp_43 });
    let (vuelta, fallo) = (match { let __zr_tmp_45 = &(&(lista))[..]; <&[i32; 5] as ::std::convert::TryFrom<&[i32]>>::try_from(__zr_tmp_45).cloned().map_err(|_| ZrError::from(format!("largo de arreglo incorrecto: se esperaba {}, llegó {}", 5, __zr_tmp_45.len()))) } { ::std::result::Result::Ok(__zr_value_46) => (Some(__zr_value_46), None), ::std::result::Result::Err(__zr_error_47) => (None, Some(__zr_error_47)) });
    if (fallo).is_some() {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((fallo).as_ref().unwrap())));
    } else {
        println!("as {}", ((vuelta).as_ref().unwrap())[(4) as usize]);
    }
    println!("genéricos {} {} {}", sumar::<2>([1, 2]), sumar::<0>([]), resumir::<4>((&(xs)).clone()));
    println!("{}", sumar::<4>(xs));
}
