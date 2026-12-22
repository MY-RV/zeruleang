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
    #[repr(packed(8))]
    pub(super) struct Time(i128);
    impl Time {
        pub(super) fn new(ticks: i128) -> Self { Self(ticks) }
        pub(super) fn ticks(&self) -> i128 { self.0 }
    }
    impl Clone for Time {
        fn clone(&self) -> Self { Self::new(self.ticks()) }
    }
    impl PartialEq for Time {
        fn eq(&self, other: &Self) -> bool { self.ticks() == other.ticks() }
    }
    impl Eq for Time {}
    impl PartialOrd for Time {
        fn partial_cmp(&self, other: &Self) -> Option<::std::cmp::Ordering> { Some(self.cmp(other)) }
    }
    impl Ord for Time {
        fn cmp(&self, other: &Self) -> ::std::cmp::Ordering { self.ticks().cmp(&other.ticks()) }
    }
    #[repr(packed(8))]
    pub(super) struct Instant(i128);
    impl Instant {
        pub(super) fn new(ticks: i128) -> Self { Self(ticks) }
        pub(super) fn ticks(&self) -> i128 { self.0 }
    }
    impl Clone for Instant {
        fn clone(&self) -> Self { Self::new(self.ticks()) }
    }
    impl PartialEq for Instant {
        fn eq(&self, other: &Self) -> bool { self.ticks() == other.ticks() }
    }
    impl Eq for Instant {}
    impl PartialOrd for Instant {
        fn partial_cmp(&self, other: &Self) -> Option<::std::cmp::Ordering> { Some(self.cmp(other)) }
    }
    impl Ord for Instant {
        fn cmp(&self, other: &Self) -> ::std::cmp::Ordering { self.ticks().cmp(&other.ticks()) }
    }
    #[repr(packed(8))]
    pub(super) struct DateTime(i128);
    impl DateTime {
        pub(super) fn new(ticks: i128) -> Self { Self(ticks) }
        pub(super) fn ticks(&self) -> i128 { self.0 }
    }
    impl Clone for DateTime {
        fn clone(&self) -> Self { Self::new(self.ticks()) }
    }
    impl PartialEq for DateTime {
        fn eq(&self, other: &Self) -> bool { self.ticks() == other.ticks() }
    }
    impl Eq for DateTime {}
    impl PartialOrd for DateTime {
        fn partial_cmp(&self, other: &Self) -> Option<::std::cmp::Ordering> { Some(self.cmp(other)) }
    }
    impl Ord for DateTime {
        fn cmp(&self, other: &Self) -> ::std::cmp::Ordering { self.ticks().cmp(&other.ticks()) }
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
                let __zr_batch_7 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, None), 2, |__zr_index_5, __zr_options_6| match __zr_index_5 {
                    0 => __zr_custom_3.__zr_lock(__zr_options_6),
                    _ => __zr_custom_4.__zr_lock2(__zr_options_6),
                }, |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_2 ::std::result::Result::Err(err) };
                let __zr_permit_8 = __zr_batch_7.__zr_permit();
                let __zr_permit_8_body = __zr_permit_8.__zr_body();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_9: {
                        println!("no entra");
                    }
                })
            }
        })) {
            Ok(__zr_tmp_10) => __zr_tmp_10,
            Err(__zr_tmp_11) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_11);
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_9: {
                    }
                })
            },
        }
    }).err();
    let _: Option<ZrError> = ('__zr_acquire_12: {
        let __zr_custom_13 = &(x);
        let __zr_batch_16 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: true, poisoned_error: false, token: None }, None), 1, |_, __zr_options_15| __zr_custom_13.__zr_lock(__zr_options_15), |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_12 ::std::result::Result::Err(err) };
        let __zr_permit_17 = __zr_batch_16.__zr_permit();
        let __zr_permit_17_body = __zr_permit_17.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_18: {
                println!("retirado");
            }
        })
    }).err();
    println!("{}", {
        let mut __zr_targets_19 = ::std::vec![];
        __zr_targets_19.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const x.n).cast_mut())).addr()));
        ::zrrt::refs::LockKey::__zr_keys(__zr_targets_19).__zr_any_poisoned()
    });
    let _: Option<ZrError> = ('__zr_acquire_20: {
        let __zr_address_21 = ::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const y.n).cast_mut())).addr());
        let __zr_group_22 = ::zrrt::refs::Group::new(::std::vec![__zr_address_21]);
        let __zr_permit_23 = match __zr_group_22.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_20 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_permit_23_body = __zr_permit_23.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_24: {
                let err: Option<ZrError> = ('__zr_acquire_25: {
                    let __zr_port_27 = &(r);
                    let __zr_port_27 = __zr_port_27.__zr_write();
                    let __zr_custom_28 = &(x);
                    let __zr_custom_29 = &(y);
                    let __zr_keys_33 = ::zrrt::refs::LockKey::__zr_keys(::std::vec![__zr_port_27.__zr_target()]);
                    let __zr_batch_32 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: true, poisoned_error: false, token: None }, None), 3, |__zr_index_30, __zr_options_31| match __zr_index_30 {
                        0 => __zr_keys_33.__zr_manual(__zr_options_31, |_| true).map_err(|msg| ZrError::from(::std::string::String::from(msg))),
                        1 => __zr_custom_28.__zr_lock(__zr_options_31),
                        _ => __zr_custom_29.__zr_lock(__zr_options_31),
                    }, |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_25 ::std::result::Result::Err(err) };
                    let __zr_permit_34 = __zr_batch_32.__zr_permit();
                    let __zr_locked_26 = &mut *__zr_port_27.__zr_get_mut(&__zr_permit_34);
                    let __zr_permit_34_body = __zr_permit_34.__zr_body();
                    ::std::result::Result::<_, ZrError>::Ok({
                        '__zr_blk_35: {
                            println!("no entra");
                        }
                    })
                }).err();
                println!("{}", (err).is_some());
                let _: Option<ZrError> = ('__zr_acquire_36: {
                    let __zr_custom_37 = &(x);
                    let __zr_port_39 = &(r);
                    let __zr_port_39 = __zr_port_39.__zr_read();
                    let __zr_keys_43 = ::zrrt::refs::LockKey::__zr_keys(::std::vec![__zr_port_39.__zr_target()]);
                    let __zr_batch_42 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: true, poisoned_error: false, token: None }, None), 2, |__zr_index_40, __zr_options_41| match __zr_index_40 {
                        0 => __zr_keys_43.__zr_manual(__zr_options_41, |_| true).map_err(|msg| ZrError::from(::std::string::String::from(msg))),
                        _ => __zr_custom_37.__zr_lock(__zr_options_41),
                    }, |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_36 ::std::result::Result::Err(err) };
                    let __zr_permit_44 = __zr_batch_42.__zr_permit();
                    let __zr_locked_38 = &*__zr_port_39.__zr_get(&__zr_permit_44);
                    let __zr_permit_44_body = __zr_permit_44.__zr_body();
                    ::std::result::Result::<_, ZrError>::Ok({
                        '__zr_blk_45: {
                            println!("libres");
                        }
                    })
                }).err();
            }
        })
    }).err();
    let _: Option<ZrError> = ('__zr_acquire_46: {
        let __zr_port_48 = &(r);
        let __zr_port_48 = __zr_port_48.__zr_write();
        let __zr_custom_49 = &(x);
        let __zr_custom_50 = &(y);
        let __zr_keys_54 = ::zrrt::refs::LockKey::__zr_keys(::std::vec![__zr_port_48.__zr_target()]);
        let __zr_batch_53 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, Some((crate::zr_rt::Time::new((0i128) * 1000000i128)).ticks())), 3, |__zr_index_51, __zr_options_52| match __zr_index_51 {
            0 => __zr_keys_54.__zr_manual(__zr_options_52, |_| true).map_err(|msg| ZrError::from(::std::string::String::from(msg))),
            1 => __zr_custom_49.__zr_lock(__zr_options_52),
            _ => __zr_custom_50.__zr_lock(__zr_options_52),
        }, |__zr_view_55| {
            let __zr_locked_47 = &*__zr_view_55.__zr_get(__zr_port_48.__zr_read());
            x.n + y.n > (*__zr_locked_47)
        }) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_46 ::std::result::Result::Err(err) };
        let __zr_permit_56 = __zr_batch_53.__zr_permit();
        let __zr_locked_47 = &mut *__zr_port_48.__zr_get_mut(&__zr_permit_56);
        let __zr_permit_56_body = __zr_permit_56.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_57: {
                (*__zr_locked_47) += x.n + y.n;
                println!("{}", (*__zr_locked_47));
            }
        })
    }).err();
    let fallo: Option<ZrError> = ('__zr_acquire_58: {
        let __zr_custom_59 = &(x);
        let __zr_custom_60 = &(y);
        let __zr_batch_63 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, Some((crate::zr_rt::Time::new((0i128) * 1000000i128)).ticks())), 2, |__zr_index_61, __zr_options_62| match __zr_index_61 {
            0 => __zr_custom_59.__zr_lock(__zr_options_62),
            _ => __zr_custom_60.__zr_lock(__zr_options_62),
        }, |__zr_view_64| {
            x.n == y.n
        }) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_58 ::std::result::Result::Err(err) };
        let __zr_permit_65 = __zr_batch_63.__zr_permit();
        let __zr_permit_65_body = __zr_permit_65.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_66: {
                println!("no entra");
            }
        })
    }).err();
    println!("{}", (fallo).is_some());
}
