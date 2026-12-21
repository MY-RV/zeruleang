#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_arrays_native.zr. No editar.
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

#[derive(Clone)]
struct Holder {
    values: Vec<i32>,
}

fn mutate(values: &mut Vec<i32>) {
    { let __zr_tmp_0 = 6; let __zr_tmp_1 = 7; let __zr_tmp_2 = &mut (*(values)); __zr_tmp_2.extend([__zr_tmp_0, __zr_tmp_1]);  };
    {
        let __zr_tmp_3 = 8;
        let __zr_tmp_4 = (0) as usize;
        let _ = &((values)[__zr_tmp_4]);
        (values)[__zr_tmp_4] = __zr_tmp_3;
    }
    println!("exclusive {} {}", (values).capacity() >= ((values).len()), { let __zr_tmp_5 = &mut (*(values)); __zr_tmp_5.pop().expect("arreglo vacío: usa tryPop()") });
}

fn own(mut values: Vec<i32>) {
    { let __zr_tmp_6 = 10; let __zr_tmp_7 = &mut (values); __zr_tmp_7.push(__zr_tmp_6);  };
    println!("owned {}", { let __zr_tmp_8 = &mut (values); __zr_tmp_8.pop().expect("arreglo vacío: usa tryPop()") });
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut xs: Vec<i32> = ::std::vec::Vec::<i32>::with_capacity(5usize);
    println!("new {} {}", ((xs).len()), (xs).capacity() >= 5usize);
    let (empty, emptyErr) = (match { let __zr_tmp_9 = &mut (xs); __zr_tmp_9.pop().ok_or_else(|| ZrError::from(String::from("arreglo vacío: comprueba len()"))) } { ::std::result::Result::Ok(__zr_value_10) => (Some(__zr_value_10), None), ::std::result::Result::Err(__zr_error_11) => (None, Some(__zr_error_11)) });
    let (_, emptyStartErr) = (match { let __zr_tmp_12 = &mut (xs); (if __zr_tmp_12.is_empty() { None } else { Some(__zr_tmp_12.remove(0)) }).ok_or_else(|| ZrError::from(String::from("arreglo vacío: comprueba len()"))) } { ::std::result::Result::Ok(__zr_value_13) => (Some(__zr_value_13), None), ::std::result::Result::Err(__zr_error_14) => (None, Some(__zr_error_14)) });
    println!("empty {} {}", !(empty).is_some() && (emptyErr).is_some(), (emptyStartErr).is_some());
    { let __zr_tmp_15 = 1; let __zr_tmp_16 = &mut (xs); __zr_tmp_16.push(__zr_tmp_15);  };
    { let __zr_tmp_17 = 2; let __zr_tmp_18 = 3; let __zr_tmp_19 = &mut (xs); __zr_tmp_19.extend([__zr_tmp_17, __zr_tmp_18]);  };
    let ys: Vec<i32> = vec![4, 5];
    { let __zr_tmp_20 = &(ys); let __zr_tmp_21 = &mut (xs); __zr_tmp_21.extend_from_slice(__zr_tmp_20);  };
    println!("push {} {} {} source {}", ((xs).len()), (xs)[(0) as usize], (xs)[(4) as usize], ((ys).len()));
    let mut mixed: Vec<i32> = vec![1];
    { let __zr_tmp_22 = 2; let __zr_tmp_23 = &(ys); let __zr_tmp_24 = 6; let __zr_tmp_25 = &mut (mixed); __zr_tmp_25.push(__zr_tmp_22); __zr_tmp_25.extend_from_slice(__zr_tmp_23); __zr_tmp_25.push(__zr_tmp_24);  };
    println!("mixed {} {} {} {} {}", ((mixed).len()), (mixed)[(0) as usize], (mixed)[(1) as usize], (mixed)[(2) as usize], (mixed)[(4) as usize]);
    { let __zr_tmp_26 = (&(xs)).to_vec(); let __zr_tmp_27 = &mut (xs); __zr_tmp_27.extend(__zr_tmp_26);  };
    println!("self {} {}", ((xs).len()), (xs)[(5) as usize]);
    let oldCap: usize = (xs).capacity();
    { let __zr_tmp_28 = 30usize; let __zr_tmp_29 = &mut (xs); __zr_tmp_29.reserve(__zr_tmp_28);  };
    println!("reserve {} {}", (xs).capacity() >= ((xs).len()) + 30usize, (xs).capacity() >= oldCap);
    let before: usize = (xs).capacity();
    println!("pop {}", { let __zr_tmp_30 = &mut (xs); __zr_tmp_30.pop().expect("arreglo vacío: usa tryPop()") });
    println!("keeps {}", (xs).capacity() == before);
    let mut copy: Vec<i32> = (&(xs)).to_vec();
    {
        let __zr_tmp_31 = 99;
        let __zr_tmp_32 = (0) as usize;
        let _ = &((copy)[__zr_tmp_32]);
        (copy)[__zr_tmp_32] = __zr_tmp_31;
    }
    { let __zr_tmp_33 = 9; let __zr_tmp_34 = &mut (copy); __zr_tmp_34.push(__zr_tmp_33);  };
    println!("clone {} {} {}", (xs)[(0) as usize], (copy)[(0) as usize], ((copy).len()) == ((xs).len()) + 1usize);
    { let __zr_tmp_35 = &mut (xs); __zr_tmp_35.clear();  };
    let (_, clearErr) = (match { let __zr_tmp_36 = &mut (xs); __zr_tmp_36.pop().ok_or_else(|| ZrError::from(String::from("arreglo vacío: comprueba len()"))) } { ::std::result::Result::Ok(__zr_value_37) => (Some(__zr_value_37), None), ::std::result::Result::Err(__zr_error_38) => (None, Some(__zr_error_38)) });
    println!("clear {} {} {}", ((xs).len()), (xs).capacity() == before, (clearErr).is_some());
    let mut filled: Vec<i32> = { let __zr_tmp_39 = 3usize; let __zr_tmp_40 = 4; vec![__zr_tmp_40; __zr_tmp_39] };
    println!("fill {} {} {}", ((filled).len()), (filled)[(0) as usize], (filled)[(2) as usize]);
    let filledZero: Vec<i32> = { let __zr_tmp_41 = 0usize; let __zr_tmp_42 = 9; vec![__zr_tmp_42; __zr_tmp_41] };
    println!("zero {} {}", ((filledZero).len()), (filledZero).capacity() >= ((filledZero).len()));
    mutate(&mut filled);
    println!("after {} {}", (filled)[(0) as usize], ((filled).len()));
    own(vec![1]);
    let mut holder: Holder = Holder { values: vec![1] };
    { let __zr_tmp_43 = 2; let __zr_tmp_44 = 3; let __zr_tmp_45 = &mut (holder.values); __zr_tmp_45.extend([__zr_tmp_43, __zr_tmp_44]);  };
    { let __zr_tmp_46 = 10usize; let __zr_tmp_47 = &mut (holder.values); __zr_tmp_47.reserve(__zr_tmp_46);  };
    println!("field {} {}", ((holder.values).len()), { let __zr_tmp_48 = &mut (holder.values); __zr_tmp_48.pop().expect("arreglo vacío: usa tryPop()") });
    let shared: ::zrrt::refs::Ref<Holder> = ::zrrt::refs::Ref::__zr_new(Holder { values: ::std::vec::Vec::<i32>::with_capacity(8usize) });
    '__zr_acquire_49: {
        let __zr_port_51 = &(shared);
        let __zr_port_51 = __zr_port_51.__zr_read();
        let __zr_permit_52 = match __zr_port_51.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_49 };
        let __zr_locked_50 = &*__zr_permit_52.__zr_get();
        {
            println!("shared {}", ((*__zr_locked_50).values).capacity() >= 8usize);
        }
    };
}
