#![forbid(unsafe_code)]
// Generado por zer desde type_args_nested.zr. No editar.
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
struct Par<T> {
    a: Caja<T>,
    b: Caja<T>,
}

struct Sobre<'zr_arg, T: ::std::clone::Clone + 'static> {
    caja: Caja<&'zr_arg mut T>,
    otros: Vec<i32>,
}

#[derive(Clone)]
struct Lista<T> {
    datos: Vec<T>,
}

impl<'zr_arg, T: ::std::clone::Clone + 'static> Caja<&'zr_arg mut T> {
    fn poner(&mut self, nuevo: T) {
        (*self.v) = nuevo;
    }
}

fn conservar<'zr, T: ::std::clone::Clone + 'static>(c: &'zr Caja<T>) -> &'zr Caja<T> {
    return c;
}

fn reenviar(s: &mut Sobre<'_, i32>) {
    let vista = __zr_concrete_3(&s.caja);
    { let __zr_tmp_0 = 1; let __zr_tmp_1 = &mut (s.otros); __zr_tmp_1.push(__zr_tmp_0);  };
    println!("{}", (*vista.v));
    s.caja.poner(4);
    println!("{}", (*__zr_concrete_3(&s.caja).v));
}

fn interior(l: &mut Lista<&mut Vec<i32>>) {
    { let __zr_tmp_2 = (0) as usize; let _ = &((*(l.datos)[__zr_tmp_2])); let __zr_tmp_3 = 1; let __zr_tmp_4 = &mut ((*(l.datos)[__zr_tmp_2])); __zr_tmp_4.push(__zr_tmp_3);  };
}

fn reemplazar<T: ::std::clone::Clone + 'static>(c: &mut Caja<&mut T>, nuevo: T) {
    (*c.v) = nuevo;
}

fn doblar(c: &mut Caja<&mut i32>) {
    (*c.v) += (*c.v);
}

fn adelantar(p: &mut Par<&mut i32>) {
    reemplazar::<i32>(&mut p.a, 7);
    doblar(&mut p.b);
}

fn agregar(c: &mut Caja<Caja<&mut Vec<i32>>>) {
    let xs = &(&((*c.v.v)))[..];
    println!("{}", ((xs).len()));
    { let __zr_tmp_5 = 3; let __zr_tmp_6 = &mut ((*c.v.v)); __zr_tmp_6.push(__zr_tmp_5);  };
}

fn primero<'zr, T: ::std::clone::Clone + 'static>(p: &'zr Par<T>) -> &'zr T {
    return &(p.a.v);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut par: Par<i32> = Par::<i32> { a: Caja::<i32> { v: 2 }, b: Caja::<i32> { v: 4 } };
    par.a.v += par.b.v;
    println!("{}", (*(primero::<i32>(&par))));
    let mut c: Caja<Caja<Vec<i32>>> = Caja::<Caja<Vec<i32>>> { v: Caja::<Vec<i32>> { v: vec![1, 2] } };
    let xs = &(&(c.v.v))[..];
    println!("{}", ((xs).len()));
    { let __zr_tmp_7 = 3; let __zr_tmp_8 = &mut (c.v.v); __zr_tmp_8.push(__zr_tmp_7);  };
    println!("{}", (c.v.v)[(2) as usize]);
}

pub(crate) fn __zr_concrete_3<'zr, 'zr_arg>(c: &'zr Caja<&'zr_arg mut i32>) -> &'zr Caja<&'zr_arg mut i32> {
    return c;
}
