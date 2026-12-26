#![forbid(unsafe_code)]
// Generado por zer desde exclusive_result.zr. No editar.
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
struct Row {
    value: i32,
}

#[derive(Clone)]
struct Table {
    rows: Vec<Row>,
    count: Option<i32>,
}

impl Row {
    fn add<'zr>(&'zr mut self, n: i32) -> &'zr mut Row {
        self.value += n;
        return self;
    }
}

impl Table {
    fn first<'zr>(&'zr mut self) -> &'zr mut Row {
        return { let __zr_tmp_0 = (0) as usize; let _ = &((self.rows)[__zr_tmp_0]); &mut ((self.rows)[__zr_tmp_0]) };
    }

    fn total<'zr>(&'zr mut self) -> &'zr mut Option<i32> {
        return &mut (self.count);
    }
}

fn argument() -> i32 {
    println!("argumento");
    return 2;
}

fn increment(mut n: &mut i32) {
    (*n) += 1;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut table: Option<Table> = Some(Table { rows: vec![Row { value: 1 }], count: Some(7) });
    let mut row = (match (match (table).as_mut() { Some(__zr_optional_4) => Some(__zr_optional_4.first()), None => None }) { Some(__zr_optional_5) => Some(__zr_optional_5.add(argument())), None => None });
    if ((row).as_deref()).is_some() {
        (row).as_deref_mut().unwrap().value += 3;
    }
    match (match (table).as_mut() { Some(__zr_optional_7) => Some(__zr_optional_7.first()), None => None }) { Some(__zr_optional_8) => Some(__zr_optional_8.add(4)), None => None };
    println!("{}", (((match (table).as_mut() { Some(__zr_optional_9) => Some(__zr_optional_9.first()), None => None }).as_deref()).as_ref().map(|__zr_tmp_1| __zr_tmp_1.value)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let mut count = (match (table).as_mut() { Some(__zr_optional_10) => (__zr_optional_10.total()).as_mut(), None => None });
    if ((count).as_deref()).is_some() {
        let mut alias = (count).as_deref_mut().unwrap();
        increment(alias);
    }
    println!("{}", ((table).as_ref().and_then(|__zr_tmp_2| (__zr_tmp_2.count).clone())).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let mut missing: Option<Table> = None;
    row = (match (match (missing).as_mut() { Some(__zr_optional_12) => Some(__zr_optional_12.first()), None => None }) { Some(__zr_optional_13) => Some(__zr_optional_13.add(argument())), None => None });
    println!("{}", !((row).as_deref()).is_some());
}
