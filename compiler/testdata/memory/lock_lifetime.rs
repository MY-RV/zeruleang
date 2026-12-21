#![forbid(unsafe_code)]
// Generado por zer desde lock_lifetime.zr. No editar.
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
struct Datos {
    xs: Vec<i32>,
    n: i32,
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut d: Datos = Datos { xs: vec![1, 2], n: 3 };
    let __zr_local = ::zrrt::lock::__zr_local(&d);
    '__zr_acquire_0: {
        let __zr_address_1 = ::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_index(&(d.xs), (0) as usize)).addr()).__zr_local(&__zr_local);
        let __zr_group_2 = ::zrrt::refs::Group::new(::std::vec![__zr_address_1]);
        let __zr_permit_3 = match __zr_group_2.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 };
        let __zr_permit_3_body = __zr_permit_3.__zr_body();
        {
            {
                let __zr_tmp_5 = (0) as usize;
                let _ = &((d.xs)[__zr_tmp_5]);
                let __zr_tmp_4 = d.n;
                (d.xs)[__zr_tmp_5] += __zr_tmp_4;
            }
            d.n += 1;
            println!("{}", (d.xs)[(0) as usize]);
        }
    };
    { let __zr_tmp_6 = 5; let __zr_tmp_7 = &mut (d.xs); __zr_local.__zr_resize(__zr_tmp_7, usize::MAX, |__zr_tmp_7| { __zr_tmp_7.push(__zr_tmp_6);  }) };
    '__zr_acquire_8: {
        let __zr_address_9 = ::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const d.n).cast_mut())).addr());
        let __zr_group_10 = ::zrrt::refs::Group::new(::std::vec![__zr_address_9]);
        let __zr_permit_11 = match __zr_group_10.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_8 };
        let __zr_permit_11_body = __zr_permit_11.__zr_body();
        {
            { let __zr_tmp_12 = 6; let __zr_tmp_13 = &mut (d.xs); __zr_local.__zr_resize(__zr_tmp_13, usize::MAX, |__zr_tmp_13| { __zr_tmp_13.push(__zr_tmp_12);  }) };
        }
    };
    println!("{}", ((d.xs).len()));
    let mut __zr_targets_14 = ::std::vec![];
    __zr_targets_14.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_index(&(d.xs), (0) as usize)).addr()).__zr_local(&__zr_local));
    let llaves = ::zrrt::refs::LockKey::__zr_keys(__zr_targets_14);
    let _: Option<ZrError> = ('__zr_acquire_15: {
        let mut __zr_targets_16 = ::std::vec![];
        __zr_targets_16.extend((llaves).__zr_targets());
        let __zr_group_17 = ::zrrt::refs::Group::new(__zr_targets_16);
        let __zr_permit_18 = match __zr_group_17.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_15 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_permit_18_body = __zr_permit_18.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_19: {
                {
                    let __zr_tmp_21 = (0) as usize;
                    let _ = &((d.xs)[__zr_tmp_21]);
                    let __zr_tmp_20 = 1;
                    (d.xs)[__zr_tmp_21] += __zr_tmp_20;
                }
            }
        })
    }).err();
    let _: Option<ZrError> = ('__zr_acquire_22: {
        let mut __zr_targets_23 = ::std::vec![];
        __zr_targets_23.extend((llaves).__zr_targets());
        let __zr_group_24 = ::zrrt::refs::Group::new(__zr_targets_23);
        let __zr_permit_25 = match __zr_group_24.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_22 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_permit_25_body = __zr_permit_25.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_26: {
                println!("{}", (d.xs)[(0) as usize]);
            }
        })
    }).err();
    __zr_local.__zr_drop(d.xs);
}
