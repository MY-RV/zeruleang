#![forbid(unsafe_code)]
// Generado por zer desde mem_reinterpret.zr. No editar.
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
#[derive(Clone, Copy)]
struct Par {
    a: u16,
    b: u16,
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    {
        let bits: u32 = (::zrrt::System).__zr_reinterpret::<u32, _>(1.0f32);
        let valor: f32 = (::zrrt::System).__zr_reinterpret::<f32, _>(bits);
        println!("{} {}", bits, valor);
        let bytes: [u8; 4] = [1u8, 1u8, 2u8, 2u8];
        let par: Par = (::zrrt::System).__zr_reinterpret::<Par, _>(bytes);
        println!("{} {}", par.a, par.b);
        let vuelta: [u8; 4] = (::zrrt::System).__zr_reinterpret::<[u8; 4], _>(par);
        println!("{} {}", (vuelta)[(0) as usize], (vuelta)[(3) as usize]);
        println!("{}", (::zrrt::System).__zr_reinterpret::<u8, _>(true));
    };
}

mod zr_memory {
    pub(crate) use ::zrrt::owner::Memory;
    pub(crate) use ::zrrt::System as SystemMem;
    pub(crate) use ::zrrt::owner::Arena as ArenaMem;
}
