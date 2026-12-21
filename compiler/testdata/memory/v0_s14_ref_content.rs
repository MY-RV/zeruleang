#![forbid(unsafe_code)]
// Generado por zer desde v0_s14_ref_content.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Copy)]
struct Value {
    n: i32,
}

impl Value {
    fn __zr_eq(&self, other: &Value) -> bool {
        return self.n == other.n;
    }
}

impl ::std::cmp::PartialEq for Value {
    fn eq(&self, other: &Self) -> bool { self.__zr_eq(other) }
}

fn main() {
    let i: ::zrrt::refs::IRef<Value> = ::zrrt::refs::IRef::__zr_new(Value { n: 0 });
    let j: ::zrrt::refs::IRef<Value> = ::zrrt::refs::IRef::__zr_new(Value { n: 0 });
    println!("{} {}", { let __zr_tmp_0 = &(*(i).__zr_get()); let __zr_tmp_1 = &(*(j).__zr_get()); __zr_tmp_0.__zr_eq(__zr_tmp_1) }, ((i).__zr_read()).__zr_same_box((j).__zr_read()));
    let a: ::zrrt::refs::Ref<Value> = ::zrrt::refs::Ref::__zr_new(Value { n: 0 });
    let b: ::zrrt::refs::Ref<Value> = ::zrrt::refs::Ref::__zr_new(Value { n: 0 });
    let c: ::zrrt::refs::Ref<Value> = ::zrrt::refs::Ref::__zr_new(Value { n: 1 });
    '__zr_acquire_2: {
        let __zr_port_4 = &(a);
        let __zr_port_4 = __zr_port_4.__zr_read();
        let __zr_port_6 = &(b);
        let __zr_port_6 = __zr_port_6.__zr_read();
        let __zr_port_8 = &(c);
        let __zr_port_8 = __zr_port_8.__zr_read();
        let __zr_group_9 = ::zrrt::refs::Group::new(::std::vec![__zr_port_4.__zr_target(), __zr_port_6.__zr_target(), __zr_port_8.__zr_target()]);
        let __zr_permit_10 = match __zr_group_9.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_2 };
        let __zr_locked_3 = &*__zr_port_4.__zr_get(&__zr_permit_10);
        let __zr_locked_5 = &*__zr_port_6.__zr_get(&__zr_permit_10);
        let __zr_locked_7 = &*__zr_port_8.__zr_get(&__zr_permit_10);
        {
            println!("{} {}", { let __zr_tmp_11 = &(*__zr_locked_3); let __zr_tmp_12 = &(*__zr_locked_5); __zr_tmp_11.__zr_eq(__zr_tmp_12) }, { let __zr_tmp_13 = &(*__zr_locked_3); let __zr_tmp_14 = &(*__zr_locked_7); !__zr_tmp_13.__zr_eq(__zr_tmp_14) });
        }
    };
    '__zr_acquire_15: {
        let __zr_port_17 = &(b);
        let __zr_port_17 = __zr_port_17.__zr_write();
        let __zr_permit_18 = match __zr_port_17.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_15 };
        let __zr_locked_16 = &mut *__zr_permit_18.__zr_get_mut();
        let __zr_permit_18_body = __zr_permit_18.__zr_body();
        {
            (*__zr_locked_16).n = 1;
        }
    };
    '__zr_acquire_19: {
        let __zr_port_21 = &(a);
        let __zr_port_21 = __zr_port_21.__zr_read();
        let __zr_port_23 = &(b);
        let __zr_port_23 = __zr_port_23.__zr_read();
        let __zr_port_25 = &(c);
        let __zr_port_25 = __zr_port_25.__zr_read();
        let __zr_group_26 = ::zrrt::refs::Group::new(::std::vec![__zr_port_21.__zr_target(), __zr_port_23.__zr_target(), __zr_port_25.__zr_target()]);
        let __zr_permit_27 = match __zr_group_26.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_19 };
        let __zr_locked_20 = &*__zr_port_21.__zr_get(&__zr_permit_27);
        let __zr_locked_22 = &*__zr_port_23.__zr_get(&__zr_permit_27);
        let __zr_locked_24 = &*__zr_port_25.__zr_get(&__zr_permit_27);
        {
            println!("{} {}", { let __zr_tmp_28 = &(*__zr_locked_20); let __zr_tmp_29 = &(*__zr_locked_22); __zr_tmp_28.__zr_eq(__zr_tmp_29) }, { let __zr_tmp_30 = &(*__zr_locked_22); let __zr_tmp_31 = &(*__zr_locked_24); __zr_tmp_30.__zr_eq(__zr_tmp_31) });
        }
    };
}
