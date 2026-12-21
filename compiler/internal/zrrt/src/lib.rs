#![deny(unsafe_op_in_unsafe_fn)]

//! Primitivas internas del compilador de zerulean. El programa generado conserva
//! `#![forbid(unsafe_code)]`. El código que siga punteros sueltos debe cumplir los contratos
//! de seguridad documentados en [`owner::Ptr`].

pub mod lock;
pub mod owner;
pub mod pointer;
