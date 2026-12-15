#![forbid(unsafe_code)]
// Generado por zer desde substructs.zr. No editar.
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
struct Usuario_direccion {
    marker: i32,
}

#[derive(Clone)]
struct Usuario {
    nombre: String,
    direccion: Usuario_direccion2,
    extra: Option<Usuario_extra>,
}

#[derive(Clone)]
struct Usuario_direccion2 {
    calle: String,
    numero: i32,
    geo: Usuario_direccion_geo,
    nota: Option<String>,
}

#[derive(Clone, Copy)]
struct Usuario_direccion_geo {
    lat: i32,
}

#[derive(Clone)]
struct Usuario_extra {
    texto: String,
}

impl Usuario_direccion2 {
    fn full(&self) -> String {
        return format!("{}:{}", self.calle, self.numero);
    }

    fn crear(calle: &str) -> Usuario_direccion2 {
        return Usuario_direccion2 { calle: calle.to_string(), numero: 1, geo: Usuario_direccion_geo { lat: 5 }, nota: None };
    }
}

fn guardar(d: &Usuario_direccion2) {
    println!("{}", d.full());
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let u: Usuario = Usuario { nombre: String::from("ana"), direccion: Usuario_direccion2 { calle: String::from("Luna"), numero: 3, geo: Usuario_direccion_geo { lat: 9 }, nota: None }, extra: None };
    guardar(&u.direccion);
    println!("{}", u.direccion.geo.lat);
    let d: Usuario_direccion2 = Usuario_direccion2 { calle: String::from("Sol"), numero: 1, geo: Usuario_direccion_geo { lat: 2 }, nota: None };
    guardar(&d);
    let xs: Vec<Usuario_direccion2> = vec![Usuario_direccion2 { calle: String::from("Array"), numero: 4, geo: Usuario_direccion_geo { lat: 0 }, nota: None }];
    guardar(&(xs)[(0) as usize]);
    guardar(&Usuario_direccion2::crear("Factory"));
    let z: Usuario_direccion = Usuario_direccion { marker: 9 };
    println!("{}", z.marker);
}
