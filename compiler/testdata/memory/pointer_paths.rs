#![forbid(unsafe_code)]
// Generado por zer desde pointer_paths.zr. No editar.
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
struct Caja {
    valor: i32,
}

#[derive(Clone)]
struct Contenedor {
    caja: Caja,
}

impl Contenedor {
    fn direccion(&mut self) -> ::zrrt::pointer::Ptr<Caja> {
        return ::zrrt::pointer::Ptr::__zr_addr(&raw mut self.caja);
    }

    fn lectura(&self) -> ::zrrt::pointer::Ptr<Caja> {
        return ::zrrt::pointer::Ptr::__zr_addr((&raw const self.caja).cast_mut());
    }
}

fn direccionTexto(s: &String) -> ::zrrt::pointer::Ptr<String> {
    return ::zrrt::pointer::Ptr::__zr_addr((&raw const *(s)).cast_mut());
}

fn primeroDe(xs: &[i32]) -> ::zrrt::pointer::Ptr<i32> {
    return ::zrrt::pointer::Ptr::__zr_addr((&raw const (xs)[(0) as usize]).cast_mut());
}

fn sumar(p: ::zrrt::pointer::Ptr<i32>, mut n: i32) {
    let otro: ::zrrt::pointer::Ptr<i32> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut n);
    {
        {
            let mut __zr_tmp_1 = (p).clone_ptr();
            let __zr_tmp_0 = (*(otro).__zr_borrow());
            (*__zr_tmp_1.__zr_mut()) += __zr_tmp_0;
        }
    };
}

fn lector(p: ::zrrt::pointer::Ptr<Caja>) -> ::std::boxed::Box<dyn Fn() -> i32> {
    return ::std::boxed::Box::new(move || {
        '__zr_blk_2: {
            break '__zr_blk_2 (*(p).__zr_borrow()).valor;
        }
    });
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut c: Contenedor = Contenedor { caja: Caja { valor: 3 } };
    let p: ::zrrt::pointer::Ptr<Caja> = c.direccion();
    {
        println!("{}", (*(p).__zr_borrow()).valor);
        (*(p).clone_ptr().__zr_mut()).valor = 7;
        let q: ::zrrt::pointer::Ptr<i32> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut (*(p).clone_ptr().__zr_mut()).valor);
        { let __zr_tmp_3 = 11; (q).__zr_write(__zr_tmp_3); }
    };
    let leer: ::std::boxed::Box<dyn Fn() -> i32 + '_> = lector(c.lectura());
    println!("{}", (leer)());
    let nombre: String = String::from("caja");
    let texto: ::zrrt::pointer::Ptr<String> = direccionTexto(&(nombre));
    {
        println!("{}", (*(texto).__zr_borrow()));
    };
    let mut xs: Vec<i32> = vec![4, 5];
    let primero: ::zrrt::pointer::Ptr<i32> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut (xs)[(0) as usize]);
    {
        { let __zr_tmp_4 = 6; (primero).__zr_write(__zr_tmp_4); }
    };
    println!("{}", (xs)[(0) as usize]);
    { let __zr_tmp_5 = 9; let __zr_tmp_6 = &mut (xs); __zr_tmp_6.push(__zr_tmp_5);  };
    let _copia: ::zrrt::pointer::Ptr<i32> = (primero).clone_ptr();
    println!("{}", ((xs).len()));
    sumar(::zrrt::pointer::Ptr::__zr_addr(&raw mut (xs)[(0) as usize]), 1);
    let inicio: ::zrrt::pointer::Ptr<i32> = primeroDe(&(xs));
    {
        println!("{}", (*(inicio).__zr_borrow()));
    };
    for mut i in 0..1 {
        let lugar: ::zrrt::pointer::Ptr<i32> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut i);
        {
            println!("{}", (*(lugar).__zr_borrow()));
        };
    }
    let lista: ::zrrt::pointer::Ptr<Vec<i32>> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut xs);
    {
        {
            let __zr_tmp_7 = 10;
            let mut __zr_tmp_8 = (lista).clone_ptr();
            let __zr_tmp_9 = (1) as usize;
            let _ = &(((*__zr_tmp_8.__zr_mut()))[__zr_tmp_9]);
            ((*__zr_tmp_8.__zr_mut()))[__zr_tmp_9] = __zr_tmp_7;
        }
        println!("{}", ((*(lista).__zr_borrow()))[(1) as usize]);
    };
}
