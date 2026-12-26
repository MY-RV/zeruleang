#![deny(unsafe_op_in_unsafe_fn)]

//! Primitivas internas del compilador de zerulean. El programa generado conserva
//! `#![forbid(unsafe_code)]`. El código que siga punteros sueltos debe cumplir los contratos
//! de seguridad documentados en [`owner::Ptr`].

// zer calcula tamaños y rellenos con ir.TargetPointerBits.
#[cfg(not(target_pointer_width = "64"))]
compile_error!("zerulean todavía no admite destinos con direcciones de otro ancho que 64 bits");

pub mod atomic;
pub mod buffer;
pub mod cancel;
pub mod collections;
pub mod global;
pub mod lock;
mod lock_word;
pub mod owner;
pub mod pointer;
pub mod raw;
pub mod refs;
pub mod task;
mod wait;

/// Instancia sin estado del asignador global.
#[derive(Clone, Copy)]
pub struct System;
pub const MEM: System = System;

#[cfg(test)]
thread_local! {
    static FAIL_NEXT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
fn fail_reservation() -> bool {
    FAIL_NEXT.with(|flag| flag.replace(false))
}
