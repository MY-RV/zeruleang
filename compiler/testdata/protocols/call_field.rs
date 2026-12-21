#![forbid(unsafe_code)]
// Generado por zer desde call_field.zr. No editar.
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
struct Paso {
    base: i64,
}

struct Operaciones {
    directa: Paso,
    opcional: Option<Paso>,
    ambos: Paso,
    funcion: ::std::boxed::Box<dyn Fn() -> i32>,
}

#[derive(Clone, Copy)]
struct Turno {
    numero: i32,
}

#[derive(Clone)]
struct Ronda {
    turno: Turno,
}

impl Paso {
    fn __zr_call(&self, n: i64) -> i64 {
        return self.base + n;
    }
}

impl Operaciones {
    fn ambos(&self, n: i64) -> i64 {
        return 100i64 + n;
    }

    fn funcion(&self) -> i32 {
        return 1000;
    }
}

impl Turno {
    fn __zr_call2(&mut self) -> i32 {
        self.numero += 1;
        return self.numero;
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let ops: Operaciones = Operaciones { directa: Paso { base: 2i64 }, opcional: Some(Paso { base: 2i64 }), ambos: Paso { base: 2i64 }, funcion: ::std::boxed::Box::new(move || 20) };
    println!("{}", ops.directa.__zr_call(3i64));
    if (ops.opcional).is_some() {
        println!("{}", (ops.opcional).as_ref().unwrap().__zr_call(4i64));
    }
    println!("{}", ops.ambos(5i64));
    println!("{}", (ops.funcion)());
    let mut ronda: Option<Ronda> = Some(Ronda { turno: Turno { numero: 6 } });
    println!("{}", (match (ronda).as_mut() { Some(__zr_optional_3) => Some(__zr_optional_3.turno.__zr_call2()), None => None }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
