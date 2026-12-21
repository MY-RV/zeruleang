#![forbid(unsafe_code)]
// Generado por zer desde lock_keys.zr. No editar.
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
#[allow(non_upper_case_globals)]
static __zr_global_0: ::zrrt::global::Global<Vec<i32>, ::zrrt::refs::Ref<()>> = ::zrrt::global::Global::__zr_new(|| vec![5, 6]);

fn indice() -> i32 {
    println!("índice");
    return 1;
}

fn consultar(llaves: &::zrrt::refs::LockKey<'_>) -> bool {
    return (llaves).__zr_any_poisoned();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let cajas: Vec<::zrrt::refs::Ref<i32>> = vec![::zrrt::refs::Ref::__zr_new(2), ::zrrt::refs::Ref::__zr_new(4)];
    let r: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(3);
    let mut n: i32 = 0;
    let __zr_local = ::zrrt::lock::__zr_local(&n);
    let mut __zr_targets_1 = ::std::vec![];
    let __zr_saved_port_5 = &((cajas)[(indice()) as usize]);
    let __zr_saved_port_5 = __zr_saved_port_5.__zr_write();
    __zr_targets_1.push(__zr_saved_port_5.__zr_target());
    let __zr_saved_port_7 = &(r);
    let __zr_saved_port_7 = __zr_saved_port_7.__zr_read();
    __zr_targets_1.push(__zr_saved_port_7.__zr_target());
    __zr_targets_1.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const n).cast_mut())).addr()));
    let llaves = ::zrrt::refs::LockKey::__zr_keys(__zr_targets_1);
    println!("{}", consultar(&llaves));
    let _: Option<ZrError> = ('__zr_acquire_2: {
        let mut __zr_targets_3 = ::std::vec![];
        __zr_targets_3.extend((llaves).__zr_targets());
        let __zr_group_6 = ::zrrt::refs::Group::new(__zr_targets_3);
        let __zr_permit_7 = match __zr_group_6.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_2 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_4 = &mut *__zr_saved_port_5.__zr_get_mut(&__zr_permit_7);
        let __zr_locked_5 = &*__zr_saved_port_7.__zr_get(&__zr_permit_7);
        let __zr_permit_7_body = __zr_permit_7.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_8: {
                (*__zr_locked_4) += (*__zr_locked_5);
                n += (*__zr_locked_4);
                println!("{}", (llaves).__zr_any_poisoned());
            }
        })
    }).err();
    let _: Option<ZrError> = ('__zr_acquire_9: {
        let mut __zr_targets_10 = ::std::vec![];
        __zr_targets_10.extend((llaves).__zr_targets());
        let __zr_group_13 = ::zrrt::refs::Group::new(__zr_targets_10).__zr_options(::zrrt::refs::LockOptions { immediate: true, poisoned_error: false, token: None });
        let __zr_permit_14 = match __zr_group_13.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_9 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_11 = &mut *__zr_saved_port_5.__zr_get_mut(&__zr_permit_14);
        let __zr_locked_12 = &*__zr_saved_port_7.__zr_get(&__zr_permit_14);
        let __zr_permit_14_body = __zr_permit_14.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_15: {
                (*__zr_locked_11) += (*__zr_locked_12);
                n += (*__zr_locked_11);
                println!("{}", n);
            }
        })
    }).err();
    let mut __zr_targets_16 = ::std::vec![];
    let __zr_saved_port_13 = &((cajas)[(1) as usize]);
    let __zr_saved_port_13 = __zr_saved_port_13.__zr_read();
    __zr_targets_16.push(__zr_saved_port_13.__zr_target());
    let __zr_saved_port_15 = &(r);
    let __zr_saved_port_15 = __zr_saved_port_15.__zr_read();
    __zr_targets_16.push(__zr_saved_port_15.__zr_target());
    let otras = ::zrrt::refs::LockKey::__zr_keys(__zr_targets_16);
    let (total, err) = (match '__zr_acquire_17: {
        let mut __zr_targets_18 = ::std::vec![];
        __zr_targets_18.extend((otras).__zr_targets());
        let __zr_group_21 = ::zrrt::refs::Group::new(__zr_targets_18);
        let __zr_permit_22 = match __zr_group_21.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_17 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_19 = &*__zr_saved_port_13.__zr_get(&__zr_permit_22);
        let __zr_locked_20 = &*__zr_saved_port_15.__zr_get(&__zr_permit_22);
        let __zr_permit_22_body = __zr_permit_22.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_23: {
                break '__zr_blk_23 (*__zr_locked_19) + (*__zr_locked_20);
            }
        })
    } { ::std::result::Result::Ok(__zr_value_24) => (Some(__zr_value_24), None), ::std::result::Result::Err(__zr_error_25) => (None, Some(__zr_error_25)) });
    if !(err).is_some() {
        println!("{}", (total).unwrap());
    }
    let _: Option<ZrError> = ('__zr_acquire_26: {
        let mut __zr_targets_27 = ::std::vec![];
        __zr_targets_27.extend((otras).__zr_targets());
        let __zr_address_30 = ::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const n).cast_mut())).addr());
        __zr_targets_27.push(__zr_address_30);
        let __zr_group_31 = ::zrrt::refs::Group::new(__zr_targets_27);
        let __zr_permit_32 = match __zr_group_31.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_26 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_28 = &*__zr_saved_port_13.__zr_get(&__zr_permit_32);
        let __zr_locked_29 = &*__zr_saved_port_15.__zr_get(&__zr_permit_32);
        let __zr_permit_32_body = __zr_permit_32.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_33: {
                println!("{}", (*__zr_locked_28) + n);
            }
        })
    }).err();
    let _: Option<ZrError> = ('__zr_acquire_34: {
        let mut __zr_targets_35 = ::std::vec![];
        let mut __zr_targets_36 = ::std::vec![];
        let __zr_saved_port_22 = &(r);
        let __zr_saved_port_22 = __zr_saved_port_22.__zr_read();
        __zr_targets_36.push(__zr_saved_port_22.__zr_target());
        __zr_targets_35.extend((::zrrt::refs::LockKey::__zr_keys(__zr_targets_36)).__zr_targets());
        let __zr_group_38 = ::zrrt::refs::Group::new(__zr_targets_35);
        let __zr_permit_39 = match __zr_group_38.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_34 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let key = __zr_permit_39.__zr_key();
        let __zr_locked_37 = &*__zr_saved_port_22.__zr_get(&__zr_permit_39);
        let __zr_permit_39_body = __zr_permit_39.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_40: {
                println!("{}", (*__zr_locked_37));
                println!("{}", (key).__zr_any_poisoned());
            }
        })
    }).err();
    let mut __zr_targets_41 = ::std::vec![];
    __zr_targets_41.extend((otras).__zr_targets());
    __zr_targets_41.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const n).cast_mut())).addr()));
    let conjunto = ::zrrt::refs::LockKey::__zr_keys(__zr_targets_41);
    let _: Option<ZrError> = ('__zr_acquire_42: {
        let mut __zr_targets_43 = ::std::vec![];
        __zr_targets_43.extend((conjunto).__zr_targets());
        let __zr_group_46 = ::zrrt::refs::Group::new(__zr_targets_43);
        let __zr_permit_47 = match __zr_group_46.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_42 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_44 = &*__zr_saved_port_13.__zr_get(&__zr_permit_47);
        let __zr_locked_45 = &*__zr_saved_port_15.__zr_get(&__zr_permit_47);
        let __zr_permit_47_body = __zr_permit_47.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_48: {
                println!("{}", (*__zr_locked_44) + (*__zr_locked_45));
            }
        })
    }).err();
    let mut __zr_targets_49 = ::std::vec![];
    let __zr_tmp_50 = (indice()) as usize;
    __zr_targets_49.push(crate::__zr_global_0.__zr_key(|| ::zrrt::refs::Ref::__zr_new(())).__zr_write().__zr_target());
    let globales = ::zrrt::refs::LockKey::__zr_keys(__zr_targets_49);
    let _: Option<ZrError> = ('__zr_acquire_51: {
        let mut __zr_targets_52 = ::std::vec![];
        __zr_targets_52.extend((globales).__zr_targets());
        let __zr_group_53 = ::zrrt::refs::Group::new(__zr_targets_52);
        let __zr_permit_54 = match __zr_group_53.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_51 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        { let _ = &(((*crate::__zr_global_0.__zr_read()))[__zr_tmp_50]); }
        let __zr_permit_54_body = __zr_permit_54.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_55: {
                {
                    let __zr_tmp_57 = (1) as usize;
                    { let _ = &(((*crate::__zr_global_0.__zr_write()))[__zr_tmp_57]); }
                    let __zr_tmp_56 = 2;
                    ((*crate::__zr_global_0.__zr_write()))[__zr_tmp_57] += __zr_tmp_56;
                }
            }
        })
    }).err();
    let _: Option<ZrError> = ('__zr_acquire_58: {
        let mut __zr_targets_59 = ::std::vec![];
        __zr_targets_59.extend((globales).__zr_targets());
        let __zr_group_60 = ::zrrt::refs::Group::new(__zr_targets_59);
        let __zr_permit_61 = match __zr_group_60.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_58 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        { let _ = &(((*crate::__zr_global_0.__zr_read()))[__zr_tmp_50]); }
        let __zr_permit_61_body = __zr_permit_61.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_62: {
                println!("{}", ((*crate::__zr_global_0.__zr_read()))[(1) as usize]);
            }
        })
    }).err();
    let fijo: ::zrrt::refs::IRef<i32> = ::zrrt::refs::IRef::__zr_new(12);
    let mut __zr_targets_63 = ::std::vec![];
    let __zr_saved_port_32 = &(fijo);
    let lectura = ::zrrt::refs::LockKey::__zr_keys(__zr_targets_63);
    let _: Option<ZrError> = ('__zr_acquire_64: {
        let mut __zr_targets_65 = ::std::vec![];
        __zr_targets_65.extend((lectura).__zr_targets());
        let __zr_group_67 = ::zrrt::refs::Group::new(__zr_targets_65);
        let __zr_permit_68 = match __zr_group_67.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_64 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_66 = __zr_saved_port_32.__zr_get();
        let __zr_permit_68_body = __zr_permit_68.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_69: {
                println!("{}", (*__zr_locked_66));
            }
        })
    }).err();
    println!("{}", (lectura).__zr_any_poisoned());
    let mut __zr_targets_70 = ::std::vec![];
    let __zr_saved_port_36 = &(r);
    let __zr_saved_port_36 = __zr_saved_port_36.__zr_read();
    __zr_targets_70.push(__zr_saved_port_36.__zr_target());
    let originales = ::zrrt::refs::LockKey::__zr_keys(__zr_targets_70);
    let movidas: ::zrrt::refs::LockKey<'_> = originales;
    let _: Option<ZrError> = ('__zr_acquire_71: {
        let mut __zr_targets_72 = ::std::vec![];
        __zr_targets_72.extend((movidas).__zr_targets());
        let __zr_group_74 = ::zrrt::refs::Group::new(__zr_targets_72);
        let __zr_permit_75 = match __zr_group_74.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_71 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_73 = &*__zr_saved_port_36.__zr_get(&__zr_permit_75);
        let __zr_permit_75_body = __zr_permit_75.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_76: {
                println!("{}", (*__zr_locked_73));
            }
        })
    }).err();
}
