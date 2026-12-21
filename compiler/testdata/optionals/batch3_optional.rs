#![forbid(unsafe_code)]
// Generado por zer desde batch3_optional.zr. No editar.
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

#[derive(Clone, Copy)]
struct Reading {
    n: Option<i32>,
}

#[derive(Clone)]
struct Owner {
    label: String,
}

impl Reading {
    fn read(&self) -> i32 {
        return (match (self.n).clone() { Some(__zr_tmp_0) => __zr_tmp_0, None => 0 });
    }

    fn maybe(&self) -> Option<i32> {
        return (self.n).clone();
    }

    fn add(&self, n: i32) -> i32 {
        return self.read() + n;
    }

    fn clear(&mut self) {
        self.n = None;
    }
}

fn readOrZero(r: &Option<Reading>) -> i32 {
    if !(r).is_some() {
        return 0;
    }
    return (r).as_ref().unwrap().read();
}

fn inGuard(r: &Option<Reading>) -> i32 {
    if (r).is_some() {
        return (r).as_ref().unwrap().read();
    }
    return -1;
}

fn absentOrSmall(n: &Option<i32>) -> bool {
    return !(n).is_some() || (n).unwrap() < 1;
}

fn readIfPresent(r: &Option<Reading>) -> Option<i32> {
    return match (r).as_ref() { Some(__zr_optional_7) => Some(__zr_optional_7.read()), None => None };
}

fn ownerLabel(o: &Option<Owner>) -> String {
    if !(o).is_some() {
        return String::from("ninguno");
    }
    return format!("dueño {}", (o).as_ref().unwrap().label);
}

fn argument(n: i32) -> i32 {
    println!("argumento {}", n);
    return n;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r: Reading = Reading { n: Some(5) };
    if (r.n).is_some() {
        println!("{}", (r.n).unwrap() + 1);
    }
    println!("{}", readOrZero(&Some((*(&r)).clone())));
    println!("{}", readOrZero(&None));
    println!("{}", inGuard(&Some((*(&r)).clone())));
    println!("{}", inGuard(&None));
    println!("{}", absentOrSmall(&None));
    println!("{}", absentOrSmall(&Some(0)));
    println!("{}", absentOrSmall(&Some(1)));
    println!("{}", (readIfPresent(&Some((*(&r)).clone()))).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (readIfPresent(&None)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", ownerLabel(&Some(Owner { label: String::from("Alex") })));
    println!("{}", ownerLabel(&None));
    let missing: Option<Reading> = None;
    let mut present: Option<Reading> = Some(Reading { n: Some(10) });
    println!("{}", (match (missing).as_ref() { Some(__zr_optional_13) => Some(__zr_optional_13.add(argument(10))), None => None }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (match (present).as_ref() { Some(__zr_optional_14) => Some(__zr_optional_14.add(argument(2))), None => None }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (match (present).as_ref() { Some(__zr_optional_15) => __zr_optional_15.maybe(), None => None }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    match (present).as_mut() { Some(__zr_optional_16) => __zr_optional_16.clear(), None => () };
    println!("{}", (match (present).as_ref() { Some(__zr_optional_17) => __zr_optional_17.maybe(), None => None }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let n: i32 = 1;
    println!("{}", n);
    println!("{}", false);
    let bothMissing: Option<i32> = None;
    println!("{}", (bothMissing).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let fallback: Owner = Owner { label: String::from("reserva") };
    let selected: Owner = fallback;
    println!("{}", selected.label);
    let mut update: Reading = Reading { n: Some(8) };
    if (update.n).is_some() {
        update.n = Some((update.n).unwrap() + 1);
    }
    println!("{}", (update.n).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let sharedReading: Option<Reading> = Some(Reading { n: Some(8) });
    let key: ::zrrt::refs::Ref<Option<Reading>> = ::zrrt::refs::Ref::__zr_new(sharedReading);
    '__zr_acquire_1: {
        let __zr_port_3 = &(key);
        let __zr_port_3 = __zr_port_3.__zr_write();
        let __zr_permit_4 = match __zr_port_3.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_1 };
        let __zr_locked_2 = &mut *__zr_permit_4.__zr_get_mut();
        let __zr_permit_4_body = __zr_permit_4.__zr_body();
        {
            match ((*__zr_locked_2)).as_mut() { Some(__zr_optional_21) => __zr_optional_21.clear(), None => () };
        }
    };
    '__zr_acquire_5: {
        let __zr_port_7 = &(key);
        let __zr_port_7 = __zr_port_7.__zr_read();
        let __zr_permit_8 = match __zr_port_7.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_5 };
        let __zr_locked_6 = &*__zr_permit_8.__zr_get();
        {
            println!("{}", (match ((*__zr_locked_6)).as_ref() { Some(__zr_optional_24) => Some(__zr_optional_24.read()), None => None }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        }
    };
}
