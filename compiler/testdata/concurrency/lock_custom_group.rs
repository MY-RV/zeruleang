#![forbid(unsafe_code)]
// Generado por zer desde lock_custom_group.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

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
    pub(super) struct Failure { pub message: ::std::string::String }
    pub(super) fn fail(message: &str) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string() })
    }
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
        if let Some(e) = payload.downcast_ref::<Failure>() { return e.message.clone(); }
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
    #[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
    pub(super) struct Time(i128);
    impl Time {
        pub(super) fn new(ticks: i128) -> Self { Self(ticks) }
        pub(super) fn ticks(&self) -> i128 { self.0 }
    }
    #[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
    pub(super) struct Instant(i128);
    impl Instant {
        pub(super) fn new(ticks: i128) -> Self { Self(ticks) }
        pub(super) fn ticks(&self) -> i128 { self.0 }
    }
    #[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
    pub(super) struct DateTime(i128);
    impl DateTime {
        pub(super) fn new(ticks: i128) -> Self { Self(ticks) }
        pub(super) fn ticks(&self) -> i128 { self.0 }
    }
}

#[derive(Clone, Copy)]
struct Dato {
    n: i32,
}

#[derive(Clone, Copy)]
struct Fallido {
    n: i32,
}

impl Dato {
    pub fn __zr_lock(&self, opts: ::zrrt::refs::Options<'_>) -> ::std::result::Result<::zrrt::refs::ActiveLock<'static>, ZrError> {
        let mut __zr_targets_0 = ::std::vec![];
        __zr_targets_0.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const self.n).cast_mut())).addr()));
        return (::zrrt::refs::LockKey::__zr_keys(__zr_targets_0)).__zr_manual(opts, |_| true).map_err(|msg| ZrError::from(String::from(msg)));
    }
}

impl Fallido {
    pub fn __zr_lock2(&self, opts: ::zrrt::refs::Options<'_>) -> ::std::result::Result<::zrrt::refs::ActiveLock<'static>, ZrError> {
        crate::zr_rt::fail(&("falló el segundo").to_string());
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let x: Dato = Dato { n: 2 };
    let __zr_local = ::zrrt::lock::__zr_local(&x);
    let y: Dato = Dato { n: 3 };
    let __zr_local2 = ::zrrt::lock::__zr_local(&y);
    let r: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(4);
    let z: Fallido = Fallido { n: 0 };
    let __zr_local3 = ::zrrt::lock::__zr_local(&z);
    let _: Option<ZrError> = ({
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_acquire_2: {
                let __zr_custom_3 = &(x);
                let __zr_custom_4 = &(z);
                let __zr_batch_6 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, None), |__zr_options_5| {
                    let mut __zr_batch_6 = ::zrrt::refs::Batch::new(__zr_options_5);
                    __zr_batch_6.adopt(__zr_custom_3.__zr_lock(__zr_options_5)?).map_err(::std::string::String::from)?;
                    __zr_batch_6.adopt(__zr_custom_4.__zr_lock2(__zr_options_5)?).map_err(::std::string::String::from)?;
                    ::std::result::Result::Ok(__zr_batch_6)
                }, |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_2 ::std::result::Result::Err(err) };
                let __zr_permit_7 = __zr_batch_6.__zr_permit();
                let __zr_permit_7_body = __zr_permit_7.__zr_body();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_8: {
                        println!("no entra");
                    }
                })
            }
        })) {
            Ok(__zr_tmp_9) => __zr_tmp_9,
            Err(__zr_tmp_10) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_10);
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_8: {
                    }
                })
            },
        }
    }).err();
    let _: Option<ZrError> = ('__zr_acquire_11: {
        let __zr_custom_12 = &(x);
        let __zr_batch_14 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: true, poisoned_error: false, token: None }, None), |__zr_options_13| {
            let mut __zr_batch_14 = ::zrrt::refs::Batch::new(__zr_options_13);
            __zr_batch_14.adopt(__zr_custom_12.__zr_lock(__zr_options_13)?).map_err(::std::string::String::from)?;
            ::std::result::Result::Ok(__zr_batch_14)
        }, |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_11 ::std::result::Result::Err(err) };
        let __zr_permit_15 = __zr_batch_14.__zr_permit();
        let __zr_permit_15_body = __zr_permit_15.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_16: {
                println!("retirado");
            }
        })
    }).err();
    println!("{}", {
        let mut __zr_targets_17 = ::std::vec![];
        __zr_targets_17.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const x.n).cast_mut())).addr()));
        ::zrrt::refs::LockKey::__zr_keys(__zr_targets_17).__zr_any_poisoned()
    });
    let _: Option<ZrError> = ('__zr_acquire_18: {
        let __zr_address_19 = ::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const y.n).cast_mut())).addr());
        let __zr_group_20 = ::zrrt::refs::Group::new(::std::vec![__zr_address_19]);
        let __zr_permit_21 = match __zr_group_20.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_18 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_permit_21_body = __zr_permit_21.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_22: {
                let err: Option<ZrError> = ('__zr_acquire_23: {
                    let __zr_port_25 = &(r);
                    let __zr_port_25 = __zr_port_25.__zr_write();
                    let __zr_custom_26 = &(x);
                    let __zr_custom_27 = &(y);
                    let __zr_keys_28 = ::zrrt::refs::LockKey::__zr_keys(::std::vec![__zr_port_25.__zr_target()]);
                    let __zr_batch_30 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: true, poisoned_error: false, token: None }, None), |__zr_options_29| {
                        let mut __zr_batch_30 = ::zrrt::refs::Batch::new(__zr_options_29);
                        __zr_batch_30.adopt(__zr_keys_28.__zr_manual(__zr_options_29, |_| true).map_err(::std::string::String::from)?).map_err(::std::string::String::from)?;
                        __zr_batch_30.adopt(__zr_custom_26.__zr_lock(__zr_options_29)?).map_err(::std::string::String::from)?;
                        __zr_batch_30.adopt(__zr_custom_27.__zr_lock(__zr_options_29)?).map_err(::std::string::String::from)?;
                        ::std::result::Result::Ok(__zr_batch_30)
                    }, |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_23 ::std::result::Result::Err(err) };
                    let __zr_permit_31 = __zr_batch_30.__zr_permit();
                    let __zr_locked_24 = &mut *__zr_port_25.__zr_get_mut(&__zr_permit_31);
                    let __zr_permit_31_body = __zr_permit_31.__zr_body();
                    ::std::result::Result::<_, ZrError>::Ok({
                        '__zr_blk_32: {
                            println!("no entra");
                        }
                    })
                }).err();
                println!("{}", (err).is_some());
                let _: Option<ZrError> = ('__zr_acquire_33: {
                    let __zr_custom_34 = &(x);
                    let __zr_port_36 = &(r);
                    let __zr_port_36 = __zr_port_36.__zr_read();
                    let __zr_keys_37 = ::zrrt::refs::LockKey::__zr_keys(::std::vec![__zr_port_36.__zr_target()]);
                    let __zr_batch_39 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: true, poisoned_error: false, token: None }, None), |__zr_options_38| {
                        let mut __zr_batch_39 = ::zrrt::refs::Batch::new(__zr_options_38);
                        __zr_batch_39.adopt(__zr_keys_37.__zr_manual(__zr_options_38, |_| true).map_err(::std::string::String::from)?).map_err(::std::string::String::from)?;
                        __zr_batch_39.adopt(__zr_custom_34.__zr_lock(__zr_options_38)?).map_err(::std::string::String::from)?;
                        ::std::result::Result::Ok(__zr_batch_39)
                    }, |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_33 ::std::result::Result::Err(err) };
                    let __zr_permit_40 = __zr_batch_39.__zr_permit();
                    let __zr_locked_35 = &*__zr_port_36.__zr_get(&__zr_permit_40);
                    let __zr_permit_40_body = __zr_permit_40.__zr_body();
                    ::std::result::Result::<_, ZrError>::Ok({
                        '__zr_blk_41: {
                            println!("libres");
                        }
                    })
                }).err();
            }
        })
    }).err();
    let _: Option<ZrError> = ('__zr_acquire_42: {
        let __zr_port_44 = &(r);
        let __zr_port_44 = __zr_port_44.__zr_write();
        let __zr_custom_45 = &(x);
        let __zr_custom_46 = &(y);
        let __zr_keys_47 = ::zrrt::refs::LockKey::__zr_keys(::std::vec![__zr_port_44.__zr_target()]);
        let __zr_batch_49 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, Some((crate::zr_rt::Time::new((0i128) * 1000000i128)).ticks())), |__zr_options_48| {
            let mut __zr_batch_49 = ::zrrt::refs::Batch::new(__zr_options_48);
            __zr_batch_49.adopt(__zr_keys_47.__zr_manual(__zr_options_48, |_| true).map_err(::std::string::String::from)?).map_err(::std::string::String::from)?;
            __zr_batch_49.adopt(__zr_custom_45.__zr_lock(__zr_options_48)?).map_err(::std::string::String::from)?;
            __zr_batch_49.adopt(__zr_custom_46.__zr_lock(__zr_options_48)?).map_err(::std::string::String::from)?;
            ::std::result::Result::Ok(__zr_batch_49)
        }, |__zr_view_50| {
            let __zr_locked_43 = &*__zr_view_50.__zr_get(__zr_port_44.__zr_read());
            x.n + y.n > (*__zr_locked_43)
        }) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_42 ::std::result::Result::Err(err) };
        let __zr_permit_51 = __zr_batch_49.__zr_permit();
        let __zr_locked_43 = &mut *__zr_port_44.__zr_get_mut(&__zr_permit_51);
        let __zr_permit_51_body = __zr_permit_51.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_52: {
                (*__zr_locked_43) += x.n + y.n;
                println!("{}", (*__zr_locked_43));
            }
        })
    }).err();
    let fallo: Option<ZrError> = ('__zr_acquire_53: {
        let __zr_custom_54 = &(x);
        let __zr_custom_55 = &(y);
        let __zr_batch_57 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, Some((crate::zr_rt::Time::new((0i128) * 1000000i128)).ticks())), |__zr_options_56| {
            let mut __zr_batch_57 = ::zrrt::refs::Batch::new(__zr_options_56);
            __zr_batch_57.adopt(__zr_custom_54.__zr_lock(__zr_options_56)?).map_err(::std::string::String::from)?;
            __zr_batch_57.adopt(__zr_custom_55.__zr_lock(__zr_options_56)?).map_err(::std::string::String::from)?;
            ::std::result::Result::Ok(__zr_batch_57)
        }, |__zr_view_58| {
            x.n == y.n
        }) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_53 ::std::result::Result::Err(err) };
        let __zr_permit_59 = __zr_batch_57.__zr_permit();
        let __zr_permit_59_body = __zr_permit_59.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_60: {
                println!("no entra");
            }
        })
    }).err();
    println!("{}", (fallo).is_some());
}
