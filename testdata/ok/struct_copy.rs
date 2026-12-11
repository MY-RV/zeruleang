#![forbid(unsafe_code)]
// Generado por zer desde struct_copy.zr. No editar.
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
struct Point {
    x: i32,
    y: bool,
}

impl Point {
    fn get(self) -> i32 {
        return self.x;
    }

    fn inc(&mut self) {
        self.x += 1;
    }
}

fn copy(p: Point) -> Point {
    return p;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let p: Point = Point { x: 4, y: true };
    let mut q: Point = p.clone();
    let r: Point = copy(p.clone());
    q.inc();
    let before: i32 = p.x;
    let got: i32 = (p).get();
    println!("{} {} {} {}", before, got, q.x, r.x);
    q.x = 9;
    println!("{}", q.x);
}
