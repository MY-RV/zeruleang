#![forbid(unsafe_code)]
// Generado por zer desde type_args.zr. No editar.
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
struct Caja<T> {
    v: T,
}

#[derive(Clone)]
struct Datos {
    n: i32,
    xs: Vec<i32>,
}

impl<T> Caja<T> {
    fn leerDato<'zr>(&'zr self) -> &'zr T {
        return &(self.v);
    }

    fn copiarDato(&self) -> T where T: ::std::clone::Clone + 'static {
        return (self.v).clone();
    }
}

impl Datos {
    fn avanzar(&mut self) {
        self.n += 1;
    }
}

fn leer(c: &Caja<Datos>) -> i32 {
    return c.v.n + (c.v.xs)[(0) as usize];
}

fn cambiar(c: &mut Caja<Datos>) {
    c.v.avanzar();
    { let __zr_tmp_0 = 5; let __zr_tmp_1 = &mut (c.v.xs); __zr_tmp_1.push(__zr_tmp_0);  };
}

fn prestada(c: &Caja<&mut Datos>) -> i32 {
    return (*c.v).n + ((*c.v).xs)[(0) as usize];
}

fn propia(mut c: Caja<&mut Datos>) {
    let dato = (&**(c.leerDato()));
    println!("{}", dato.n);
    (*c.v).avanzar();
}

fn exclusiva(c: &mut Caja<&mut Datos>) {
    (*c.v).n += 1;
    { let __zr_tmp_2 = 6; let __zr_tmp_3 = &mut ((*c.v).xs); __zr_tmp_3.push(__zr_tmp_2);  };
    (*c.v).avanzar();
}

fn numero(c: &mut Caja<&mut i32>) {
    (*c.v) += 1;
    println!("{}", (*c.v));
}

fn opcional(c: &Option<Caja<&mut i32>>) -> Option<i32> {
    return (c).as_ref().map(|__zr_tmp_4| (*__zr_tmp_4.v));
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut c: Caja<Datos> = Caja::<Datos> { v: Datos { n: 1, xs: vec![2] } };
    c.v.n = 3;
    {
        let __zr_tmp_6 = (0) as usize;
        let _ = &((c.v.xs)[__zr_tmp_6]);
        let __zr_tmp_5 = 2;
        (c.v.xs)[__zr_tmp_6] += __zr_tmp_5;
    }
    cambiar(&mut c);
    println!("{}", leer(&c));
    let copia: Datos = c.copiarDato();
    println!("{}", (copia.xs)[(1) as usize]);
}
