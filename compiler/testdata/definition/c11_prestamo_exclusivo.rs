#![forbid(unsafe_code)]
// Generado por zer desde c11_prestamo_exclusivo.zr. No editar.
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
struct Fila {
    n: i32,
}

#[derive(Clone)]
struct Tabla {
    filas: Vec<Fila>,
}

impl Tabla {
    fn primera<'zr>(&'zr mut self) -> &'zr mut Fila {
        return { let __zr_tmp_0 = (0) as usize; let _ = &((self.filas)[__zr_tmp_0]); &mut ((self.filas)[__zr_tmp_0]) };
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut tabla: Tabla = Tabla { filas: vec![Fila { n: 1 }] };
    let mut fila = tabla.primera();
    fila.n = 7;
    println!("{}", (tabla.filas)[(0) as usize].n);
}
