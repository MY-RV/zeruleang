#![forbid(unsafe_code)]
// Generado por zer desde writable_index.zr. No editar.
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

#[derive(Clone)]
struct Matriz {
    datos: Vec<i32>,
}

#[derive(Clone, Copy)]
struct Fila {
    n: i32,
}

#[derive(Clone)]
struct Tabla {
    filas: Vec<Fila>,
}

#[derive(Clone)]
struct Vector {
    datos: Vec<i32>,
}

#[derive(Clone)]
struct Lista<T: ::std::clone::Clone + 'static> {
    valores: Vec<T>,
}

impl Matriz {
    fn __zr_index(&self, fila: i32, col: i32) -> i32 {
        return (self.datos)[(fila * 2 + col) as usize] + 100;
    }

    fn __zr_index2<'zr>(&'zr mut self, fila: i32, col: i32) -> &'zr mut i32 {
        println!("escritura {} {}", fila, col);
        return { let __zr_tmp_0 = (fila * 2 + col) as usize; let _ = &((self.datos)[__zr_tmp_0]); &mut ((self.datos)[__zr_tmp_0]) };
    }
}

impl Tabla {
    fn __zr_index3<'zr>(&'zr mut self, i: i32) -> &'zr mut Fila {
        return { let __zr_tmp_1 = (i) as usize; let _ = &((self.filas)[__zr_tmp_1]); &mut ((self.filas)[__zr_tmp_1]) };
    }

    fn __zr_index4<'zr>(&'zr self, i: i32) -> &'zr Fila {
        return &((self.filas)[(i) as usize]);
    }

    fn primera<'zr>(&'zr mut self) -> &'zr mut Fila {
        return self.__zr_index3(0);
    }
}

impl Vector {
    fn __zr_index5<'zr>(&'zr self, i: i32) -> &'zr i32 {
        return &((self.datos)[(i) as usize]);
    }

    fn __zr_index6<'zr>(&'zr mut self, i: i32) -> &'zr mut i32 {
        return { let __zr_tmp_2 = (i) as usize; let _ = &((self.datos)[__zr_tmp_2]); &mut ((self.datos)[__zr_tmp_2]) };
    }
}

impl<T: ::std::clone::Clone + 'static> Lista<T> {
    fn __zr_index7<'zr>(&'zr mut self, i: i32) -> &'zr mut T {
        return { let __zr_tmp_3 = (i) as usize; let _ = &((self.valores)[__zr_tmp_3]); &mut ((self.valores)[__zr_tmp_3]) };
    }
}

fn sumar(mut n: &mut i32) {
    (*n) += 1;
}

fn marca(n: i32) -> i32 {
    println!("{}", n);
    return n;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut m: Matriz = Matriz { datos: vec![1, 2, 3, 4] };
    {
        let __zr_tmp_4 = marca(8);
        let __zr_tmp_5 = m.__zr_index2(marca(0), marca(1));
        (*__zr_tmp_5) = __zr_tmp_4;
    }
    {
        let __zr_tmp_7 = m.__zr_index2(marca(0), marca(1));
        let __zr_tmp_6 = marca(2);
        (*__zr_tmp_7) += __zr_tmp_6;
    }
    sumar(m.__zr_index2(0, 1));
    println!("{} {}", m.__zr_index(0, 1), (m.datos)[(1) as usize]);
    let mut t: Tabla = Tabla { filas: vec![Fila { n: 4 }] };
    {
        let __zr_tmp_8 = 8;
        let __zr_tmp_9 = t.__zr_index3(0);
        (*__zr_tmp_9).n = __zr_tmp_8;
    }
    {
        let __zr_tmp_11 = t.__zr_index3(0);
        let __zr_tmp_10 = 1;
        (*__zr_tmp_11).n += __zr_tmp_10;
    }
    sumar(&mut t.__zr_index3(0).n);
    println!("{}", t.__zr_index4(0).n);
    t.primera().n = 9;
    {
        let __zr_tmp_12 = Fila { n: t.__zr_index4(0).n + 1 };
        let __zr_tmp_13 = t.__zr_index3(0);
        (*__zr_tmp_13) = __zr_tmp_12;
    }
    println!("{}", t.__zr_index4(0).n);
    let mut v: Vector = Vector { datos: vec![5] };
    {
        let __zr_tmp_14 = (*(v.__zr_index5(0))) + 1;
        let __zr_tmp_15 = v.__zr_index6(0);
        (*__zr_tmp_15) = __zr_tmp_14;
    }
    println!("{}", (*(v.__zr_index5(0))));
    let mut l: Lista<i32> = Lista::<i32> { valores: vec![1] };
    {
        let __zr_tmp_16 = 3;
        let __zr_tmp_17 = l.__zr_index7(0);
        (*__zr_tmp_17) = __zr_tmp_16;
    }
    sumar(l.__zr_index7(0));
    println!("{}", (*(l.__zr_index7(0))));
}
