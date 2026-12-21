#![forbid(unsafe_code)]
// Generado por zer desde lock_lifetime.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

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

#[derive(Clone)]
struct Datos {
    xs: Vec<i32>,
    n: i32,
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut d: Datos = Datos { xs: vec![1, 2], n: 3 };
    '__zr_acquire_0: {
        let __zr_address_1 = ::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_index(&(d.xs), (0) as usize)).addr());
        let __zr_group_2 = ::zrrt::refs::Group::new(::std::vec![__zr_address_1]);
        let __zr_permit_3 = match __zr_group_2.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 };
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
    { let __zr_tmp_6 = 5; let __zr_tmp_7 = &mut (d.xs); __zr_tmp_7.push(__zr_tmp_6);  };
    '__zr_acquire_8: {
        let __zr_address_9 = ::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const d.n).cast_mut())).addr());
        let __zr_group_10 = ::zrrt::refs::Group::new(::std::vec![__zr_address_9]);
        let __zr_permit_11 = match __zr_group_10.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_8 };
        {
            { let __zr_tmp_12 = 6; let __zr_tmp_13 = &mut (d.xs); __zr_tmp_13.push(__zr_tmp_12);  };
        }
    };
    println!("{}", ((d.xs).len()));
    ::std::mem::drop(d.xs);
}
