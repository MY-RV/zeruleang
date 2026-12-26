#![forbid(unsafe_code)]
// Generado por zer desde own.zr. No editar.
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

struct Marca {
    n: i32,
}

struct Caja<T: ::std::clone::Clone + 'static> {
    valor: T,
}

#[derive(Clone)]
struct Par {
    a: Marca,
    b: Marca,
}

impl Marca {
    fn __zr_clone(&self) -> Marca {
        return Marca { n: self.n + 1 };
    }
}

impl<T: ::std::clone::Clone + 'static> Caja<T> {
    fn __zr_clone2(&self) -> Caja<T> {
        return Caja::<T> { valor: (self.valor).clone() };
    }
}

impl ::std::clone::Clone for Marca {
    fn clone(&self) -> Self { self.__zr_clone() }
}

impl<T: ::std::clone::Clone + 'static> ::std::clone::Clone for Caja<T> {
    fn clone(&self) -> Self { self.__zr_clone2() }
}

fn copiar<T: ::std::clone::Clone + 'static>(v: &T) -> T {
    return (v).clone();
}

fn leer<'zr>(v: &'zr Marca) -> &'zr Marca {
    return v;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let x: Marca = Marca { n: 1 };
    let y: Marca = x.__zr_clone();
    let z: Marca = copiar::<Marca>(&(y));
    println!("{} {} {}", x.n, y.n, z.n);
    let caja: Caja<Marca> = Caja::<Marca> { valor: z };
    let copia: Caja<Marca> = caja.__zr_clone2();
    println!("{}", copia.valor.n);
    let par: Par = Par { a: x, b: y };
    let otro: Par = par.clone();
    println!("{} {}", otro.a.n, otro.b.n);
    let xs: Vec<Marca> = { let __zr_tmp_0 = 3usize; let __zr_tmp_1 = Marca { n: 4 }; vec![__zr_tmp_1; __zr_tmp_0] };
    let ys: Vec<Marca> = (&(xs)).to_vec();
    println!("{} {} {}", (ys)[(0) as usize].n, (ys)[(1) as usize].n, (ys)[(2) as usize].n);
    let mut vista = ::std::result::Result::Ok(leer(&par.a));
    vista = ::std::result::Result::Err(par.a.__zr_clone());
    println!("{}", (match &(vista) { Ok(__zr_view_2) => *__zr_view_2, Err(__zr_owned_3) => __zr_owned_3 }).n);
}
