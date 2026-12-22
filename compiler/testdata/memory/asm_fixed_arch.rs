#![forbid(unsafe_code)]
// Generado por zer desde asm_fixed_arch.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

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
use crate::zr_asm::Asm;

fn main() {
    let arquitectura: Asm = ({
    #[cfg(target_arch = "arm")] let arch = Asm::Arm;
    #[cfg(target_arch = "aarch64")] let arch = Asm::Arm64;
    #[cfg(target_arch = "x86")] let arch = Asm::X86;
    #[cfg(target_arch = "x86_64")] let arch = Asm::X64;
    #[cfg(not(any(target_arch = "arm", target_arch = "aarch64", target_arch = "x86", target_arch = "x86_64")))] let arch = { ::core::compile_error!("zr:asm no admite la arquitectura del destino"); };
    arch
});
    let destino: Asm = arquitectura;
    {
        {
            #[cfg(not(any(target_arch = "arm", target_arch = "aarch64", target_arch = "x86", target_arch = "x86_64")))]
            ::core::compile_error!("zr:asm no admite la arquitectura del destino");
            #[cfg(target_arch = "aarch64")]
            {
                ::asmbridge::exec_0();
            }
            #[cfg(target_arch = "x86_64")]
            {
                ::asmbridge::exec_1();
            }
            #[cfg(any(target_arch = "arm", target_arch = "x86"))]
            {
            }
        }
    };
    println!("listo");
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
        pub fn __zr_values_1() -> &'static [Self; 4] {
            &[Self::Arm, Self::Arm64, Self::X86, Self::X64]
        }
        pub fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<crate::ZrError>) {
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
