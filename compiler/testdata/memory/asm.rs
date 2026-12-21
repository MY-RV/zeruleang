#![forbid(unsafe_code)]
// Generado por zer desde asm.zr. No editar.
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

fn decimales(a: f32, b: f32) -> f32 {
    return {
        '__zr_blk_2: {
            break '__zr_blk_2 ('__zr_blk_3: {
    {
        #[cfg(not(any(target_arch = "arm", target_arch = "aarch64", target_arch = "x86", target_arch = "x86_64")))]
        ::core::compile_error!("zr:asm no admite la arquitectura del destino");
        #[cfg(target_arch = "aarch64")]
        {
            break '__zr_blk_3 ::asmbridge::exec_2(a, b);
        }
        #[cfg(target_arch = "x86_64")]
        {
            break '__zr_blk_3 ::asmbridge::exec_3(a, b);
        }
        #[cfg(any(target_arch = "arm", target_arch = "x86"))]
        {
            break '__zr_blk_3 a + b;
        }
    }
});
        }
    };
}

fn doble(a: f64) -> f64 {
    return {
        '__zr_blk_4: {
            break '__zr_blk_4 ('__zr_blk_5: {
    {
        #[cfg(not(any(target_arch = "arm", target_arch = "aarch64", target_arch = "x86", target_arch = "x86_64")))]
        ::core::compile_error!("zr:asm no admite la arquitectura del destino");
        #[cfg(target_arch = "aarch64")]
        {
            break '__zr_blk_5 ::asmbridge::exec_4(a);
        }
        #[cfg(target_arch = "x86_64")]
        {
            break '__zr_blk_5 ::asmbridge::exec_5(a);
        }
        #[cfg(any(target_arch = "arm", target_arch = "x86"))]
        {
            break '__zr_blk_5 a + a;
        }
    }
});
        }
    };
}

fn leer(p: ::zrrt::pointer::Ptr<u32>) -> u32 {
    return {
        '__zr_blk_6: {
            break '__zr_blk_6 ('__zr_blk_7: {
    {
        #[cfg(not(any(target_arch = "arm", target_arch = "aarch64", target_arch = "x86", target_arch = "x86_64")))]
        ::core::compile_error!("zr:asm no admite la arquitectura del destino");
        #[cfg(target_arch = "aarch64")]
        {
            break '__zr_blk_7 ::asmbridge::exec_6((p).__zr_raw());
        }
        #[cfg(target_arch = "x86_64")]
        {
            break '__zr_blk_7 ::asmbridge::exec_7((p).__zr_raw());
        }
        #[cfg(any(target_arch = "arm", target_arch = "x86"))]
        {
            break '__zr_blk_7 (*(p).__zr_borrow());
        }
    }
});
        }
    };
}

fn mismaDireccion<T: ::std::clone::Clone + 'static>(p: ::zrrt::pointer::Ptr<T>) -> ::zrrt::pointer::Ptr<T> {
    return {
        '__zr_blk_8: {
            break '__zr_blk_8 ('__zr_blk_9: {
    {
        #[cfg(not(any(target_arch = "arm", target_arch = "aarch64", target_arch = "x86", target_arch = "x86_64")))]
        ::core::compile_error!("zr:asm no admite la arquitectura del destino");
        #[cfg(target_arch = "aarch64")]
        {
            break '__zr_blk_9 ::zrrt::pointer::Ptr::<T>::__zr_addr(::asmbridge::exec_8((p).__zr_raw()));
        }
        #[cfg(target_arch = "x86_64")]
        {
            break '__zr_blk_9 ::zrrt::pointer::Ptr::<T>::__zr_addr(::asmbridge::exec_9((p).__zr_raw()));
        }
        #[cfg(any(target_arch = "arm", target_arch = "x86"))]
        {
            break '__zr_blk_9 (p).clone_ptr();
        }
    }
});
        }
    };
}

fn sinResultado() {
    {
        ::asmbridge::exec_10();
        {
            #[cfg(not(any(target_arch = "arm", target_arch = "aarch64", target_arch = "x86", target_arch = "x86_64")))]
            ::core::compile_error!("zr:asm no admite la arquitectura del destino");
            #[cfg(target_arch = "aarch64")]
            {
                ::asmbridge::exec_11();
            }
            #[cfg(target_arch = "x86_64")]
            {
                ::asmbridge::exec_12();
            }
            #[cfg(any(target_arch = "arm", target_arch = "x86"))]
            {
            }
        }
    };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    sinResultado();
    let a: u64 = 23u64;
    println!("{}", sumar(a, 19u64));
    println!("{}", a);
    println!("{} {}", decimales(1.5f32, 0.75f32), doble(1.25));
    let mut x: u32 = 37u32;
    let p: ::zrrt::pointer::Ptr<u32> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut x);
    println!("{}", leer(mismaDireccion::<u32>((p).clone_ptr())));
    println!("{}", leer(p));
    let arquitectura: Asm = ({
    #[cfg(target_arch = "arm")] let arch = Asm::Arm;
    #[cfg(target_arch = "aarch64")] let arch = Asm::Arm64;
    #[cfg(target_arch = "x86")] let arch = Asm::X86;
    #[cfg(target_arch = "x86_64")] let arch = Asm::X64;
    #[cfg(not(any(target_arch = "arm", target_arch = "aarch64", target_arch = "x86", target_arch = "x86_64")))] let arch = { ::core::compile_error!("zr:asm no admite la arquitectura del destino"); };
    arch
});
    println!("{}", ('__zr_blk_10: {
    match arquitectura {
        Asm::Arm64 => {
            break '__zr_blk_10 ({
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))] let has = ::std::arch::is_x86_feature_detected!("sse2");
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))] let has = false;
    has
});
        },
        Asm::X64 => {
            break '__zr_blk_10 ({
    #[cfg(target_arch = "aarch64")] let has = ::std::arch::is_aarch64_feature_detected!("neon");
    #[cfg(not(target_arch = "aarch64"))] let has = false;
    has
});
        },
        _ => {
            break '__zr_blk_10 false;
        },
    }
}));
    println!("{}", ('__zr_blk_11: {
    {
        #[cfg(not(any(target_arch = "arm", target_arch = "aarch64", target_arch = "x86", target_arch = "x86_64")))]
        ::core::compile_error!("zr:asm no admite la arquitectura del destino");
        #[cfg(target_arch = "aarch64")]
        {
            break '__zr_blk_11 ({
    #[cfg(target_arch = "aarch64")] let has = ::std::arch::is_aarch64_feature_detected!("neon");
    #[cfg(not(target_arch = "aarch64"))] let has = false;
    has
});
        }
        #[cfg(target_arch = "x86_64")]
        {
            break '__zr_blk_11 ({
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))] let has = ::std::arch::is_x86_feature_detected!("sse2");
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))] let has = false;
    has
});
        }
        #[cfg(any(target_arch = "arm", target_arch = "x86"))]
        {
            break '__zr_blk_11 true;
        }
    }
}));
    println!("{}", arquitectura == ({
    #[cfg(target_arch = "arm")] let arch = Asm::Arm;
    #[cfg(target_arch = "aarch64")] let arch = Asm::Arm64;
    #[cfg(target_arch = "x86")] let arch = Asm::X86;
    #[cfg(target_arch = "x86_64")] let arch = Asm::X64;
    #[cfg(not(any(target_arch = "arm", target_arch = "aarch64", target_arch = "x86", target_arch = "x86_64")))] let arch = { ::core::compile_error!("zr:asm no admite la arquitectura del destino"); };
    arch
}));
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
        pub fn __zr_values_13() -> &'static [Self; 4] {
            &[Self::Arm, Self::Arm64, Self::X86, Self::X64]
        }
        pub fn __zr_from_key_14(value: &str) -> (Option<Self>, Option<crate::ZrError>) {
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
