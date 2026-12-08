#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Debug)]
pub(crate) struct ZrError { pub(crate) msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}
use crate::errors::fail;

fn main() {
    println!("{}", fail());
}

mod errors {

    pub(crate) fn fail() -> crate::ZrError {
        return crate::ZrError { msg: ("desde otro archivo").to_string() };
    }
}
