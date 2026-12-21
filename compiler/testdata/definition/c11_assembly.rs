#![forbid(unsafe_code)]
// Generado por zer desde c11_assembly.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait>;
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait;
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait;
    fn errmsg(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn clone(&self) -> Self { self.__zr_clone_error() }
}
impl ZrErrorTrait for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait> { ZrErrorTrait::__zr_clone_error(&**self) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { &**self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { &mut **self }
    fn errmsg(&self) -> String { ZrErrorTrait::errmsg(&**self) }
}
pub(crate) type ZrError = ::std::boxed::Box<dyn ZrErrorTrait>;
#[derive(Clone)]
struct ZrBasicError(String);
impl ZrErrorTrait for ZrBasicError {
    fn __zr_clone_error(&self) -> ZrError { ::std::boxed::Box::new(self.clone()) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { self }
    fn errmsg(&self) -> String { self.0.clone() }
}
impl ::std::convert::From<String> for ZrError {
    fn from(message: String) -> Self { ::std::boxed::Box::new(ZrBasicError(message)) }
}
impl ::std::fmt::Display for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { f.write_str(&self.errmsg()) }
}
impl ::std::fmt::Debug for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { ::std::fmt::Display::fmt(self, f) }
}

mod zr_rt {
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        super::ZrError::from(message(payload.as_ref()))
    }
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
use crate::zr_asm::Asm;

fn sumar(a: u64, b: u64) -> u64 {
    return {
        '__zr_blk_0: {
            break '__zr_blk_0 ('__zr_blk_1: {
    {
        #[cfg(not(any(target_arch = "arm", target_arch = "aarch64", target_arch = "x86", target_arch = "x86_64")))]
        ::core::compile_error!("zr:asm no admite la arquitectura del destino");
        #[cfg(target_arch = "aarch64")]
        {
            break '__zr_blk_1 ::asmbridge::exec_0(a, b);
        }
        #[cfg(target_arch = "x86_64")]
        {
            break '__zr_blk_1 ::asmbridge::exec_1(a, b);
        }
        #[cfg(any(target_arch = "arm", target_arch = "x86"))]
        {
            break '__zr_blk_1 a + b;
        }
    }
});
        }
    };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{}", sumar(20u64, 22u64));
}

mod zr_asm {

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    #[repr(u8)]
    pub enum Asm {
        Arm,
        Arm64,
        X86,
        X64,
    }
    impl Asm {
        pub fn __zr_values_3() -> &'static [Self; 4] {
            &[Self::Arm, Self::Arm64, Self::X86, Self::X64]
        }
        pub fn __zr_from_key_4(value: &str) -> (Option<Self>, Option<crate::ZrError>) {
            match value {
                "Arm" => (Some(Self::Arm), None),
                "Arm64" => (Some(Self::Arm64), None),
                "X86" => (Some(Self::X86), None),
                "X64" => (Some(Self::X64), None),
                _ => (None, Some(crate::ZrError::from(String::from("key inválida para Asm")))),
            }
        }
    }
    impl ::std::fmt::Display for Asm {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            f.write_str(match self {
                Self::Arm => "Arm",
                Self::Arm64 => "Arm64",
                Self::X86 => "X86",
                Self::X64 => "X64",
            })
        }
    }
}
