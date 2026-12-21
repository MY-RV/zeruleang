#![forbid(unsafe_code)]
// Generado por zer desde mem_bytes.zr. No editar.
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

#[repr(C)]
#[derive(Clone)]
struct Cabecera {
    clase: u8,
    datos: [u8; 2],
}

fn prestados<'zr>(c: &'zr Cabecera) -> &'zr [u8] {
    return {
        '__zr_blk_0: {
            break '__zr_blk_0 (::zrrt::System).__zr_bytes(&(::zrrt::pointer::Ptr::__zr_addr((&raw const *(c)).cast_mut())));
        }
    };
}

fn locales() -> Vec<u8> {
    return {
        '__zr_blk_1: {
            let mut x: u8 = 11u8;
            break '__zr_blk_1 ((::zrrt::System).__zr_bytes(&(::zrrt::pointer::Ptr::__zr_addr(&raw mut x)))).to_vec();
        }
    };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut cabecera: Cabecera = Cabecera { clase: 3u8, datos: [5u8, 7u8] };
    let mut numeros: [u16; 2] = [0u16, 0u16];
    let p: ::zrrt::pointer::Ptr<[u16; 2]> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut numeros);
    {
        let vista = (::zrrt::System).__zr_bytes(&(::zrrt::pointer::Ptr::__zr_addr(&raw mut cabecera)));
        println!("{} {} {} {}", ((vista).len()), (vista)[(0) as usize], (vista)[(1) as usize], (vista)[(2) as usize]);
        let mut copia: Vec<u8> = (vista).to_owned();
        {
            let __zr_tmp_2 = 9u8;
            let __zr_tmp_3 = (1) as usize;
            let _ = &((copia)[__zr_tmp_3]);
            (copia)[__zr_tmp_3] = __zr_tmp_2;
        }
        println!("{} {}", (copia)[(1) as usize], (vista)[(1) as usize]);
        let bytes = (::zrrt::System).__zr_bytes(&p);
        println!("{} {}", ((bytes).len()), (bytes)[(3) as usize]);
    };
    cabecera.clase = 8u8;
    println!("{}", (prestados(&cabecera))[(0) as usize]);
    println!("{}", (locales())[(0) as usize]);
}

mod zr_memory {
    pub(crate) use ::zrrt::owner::Memory;
    pub(crate) use ::zrrt::System as SystemMem;
    pub(crate) use ::zrrt::owner::Arena as ArenaMem;
}
