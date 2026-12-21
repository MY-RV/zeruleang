#![forbid(unsafe_code)]
// Generado por zer desde exclusive_parts.zr. No editar.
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
    cabecera: Fila,
    filas: Vec<Fila>,
}

#[derive(Clone, Copy)]
struct Caja<T: ::std::clone::Clone + 'static> {
    valor: T,
}

impl Tabla {
    fn primera<'zr>(&'zr mut self) -> &'zr mut Fila {
        return { let __zr_tmp_0 = (0) as usize; let _ = &((self.filas)[__zr_tmp_0]); &mut ((self.filas)[__zr_tmp_0]) };
    }

    fn elegir<'zr>(&'zr mut self, inicio: bool) -> &'zr mut Fila {
        if inicio {
            return &mut (self.cabecera);
        }
        return self.primera();
    }

    fn ultima<'zr>(&'zr mut self) -> &'zr mut Fila {
        return { let __zr_tmp_1 = (((self.filas).len()) - 1usize) as usize; let _ = &((self.filas)[__zr_tmp_1]); &mut ((self.filas)[__zr_tmp_1]) };
    }

    fn numero<'zr>(&'zr mut self) -> &'zr mut i32 {
        return { let __zr_tmp_2 = self.primera(); &mut ((*__zr_tmp_2).n) };
    }

    fn todas<'zr>(&'zr mut self) -> &'zr mut Vec<Fila> {
        return &mut (self.filas);
    }

    fn extremo<'zr>(&'zr mut self, inicio: bool) -> &'zr mut Fila {
        return if inicio { { let __zr_tmp_3 = (0) as usize; let _ = &((self.filas)[__zr_tmp_3]); &mut ((self.filas)[__zr_tmp_3]) } } else { self.ultima() };
    }
}

impl<T: ::std::clone::Clone + 'static> Caja<T> {
    fn abrir<'zr>(&'zr mut self) -> &'zr mut T {
        return &mut (self.valor);
    }

    fn delegar<'zr>(&'zr mut self) -> &'zr mut T {
        let mut parte = self.abrir();
        return parte;
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut t: Tabla = Tabla { cabecera: Fila { n: 1 }, filas: vec![Fila { n: 2 }, Fila { n: 3 }] };
    t.primera().n = 4;
    println!("{}", (t.filas)[(0) as usize].n);
    t.elegir(true).n += 5;
    let mut f = t.elegir(false);
    f.n += 3;
    println!("{}", t.cabecera.n);
    println!("{}", (*(t.numero())) + 1);
    let mut n = t.numero();
    (*n) += 2;
    println!("{}", (t.filas)[(0) as usize].n);
    { let __zr_tmp_4 = t.todas(); let __zr_tmp_5 = Fila { n: 9 }; let __zr_tmp_6 = &mut ((*__zr_tmp_4)); __zr_tmp_6.push(__zr_tmp_5);  };
    t.ultima().n += 1;
    println!("{}", (t.filas)[(2) as usize].n);
    {
        let __zr_tmp_8 = t.todas();
        let __zr_tmp_9 = (1) as usize;
        let _ = &(((*__zr_tmp_8))[__zr_tmp_9]);
        let __zr_tmp_7 = 2;
        ((*__zr_tmp_8))[__zr_tmp_9].n += __zr_tmp_7;
    }
    println!("{}", (t.filas)[(1) as usize].n);
    t.extremo(false).n += 1;
    println!("{}", (t.filas)[(2) as usize].n);
    let mut c: Caja<Fila> = Caja::<Fila> { valor: Fila { n: 0 } };
    c.delegar().n = 12;
    println!("{}", c.valor.n);
}
