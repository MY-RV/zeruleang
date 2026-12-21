#![forbid(unsafe_code)]
// Generado por zer desde mem_alloc.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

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

fn agregar(xs: &mut Vec<i32>) {
    { let __zr_tmp_0 = 10; let __zr_tmp_1 = 20; let __zr_tmp_2 = 30; let __zr_tmp_3 = &mut (*(xs)); __zr_tmp_3.extend([__zr_tmp_0, __zr_tmp_1, __zr_tmp_2]);  };
}

fn primero(xs: &[i32]) -> i32 {
    return (xs)[(0) as usize];
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut xs: Vec<i32> = (::zrrt::System).alloc::<i32>(2usize);
    println!("{} {}", ((xs).len()), (xs).capacity());
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_5: {
                println!("{}", (xs)[(0) as usize]);
            }
        })) {
            Ok(__zr_tmp_6) => {
                __zr_tmp_6
            },
            Err(__zr_tmp_7) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_7);
                '__zr_blk_5: {
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    agregar(&mut xs);
    {
        let __zr_tmp_9 = (1) as usize;
        let _ = &((xs)[__zr_tmp_9]);
        let __zr_tmp_8 = 1;
        (xs)[__zr_tmp_9] += __zr_tmp_8;
    }
    println!("{} {} {}", ((xs).len()), primero(&(xs)), (xs)[(1) as usize]);
    println!("{}", { let __zr_tmp_10 = &mut (xs); __zr_tmp_10.pop().expect("arreglo vacío: usa tryPop()") });
    ::std::mem::drop(xs);
    let mut ys: Option<Vec<String>> = (::zrrt::System).try_alloc::<String>(3usize);
    if (ys).is_some() {
        println!("{} {}", ((ys).as_ref().unwrap()).capacity(), (((ys).as_ref().unwrap()).len()));
        { let __zr_tmp_11 = String::from("hola"); let __zr_tmp_12 = &mut ((ys).as_mut().unwrap()); __zr_tmp_12.push(__zr_tmp_11);  };
        println!("{}", (((ys).as_ref().unwrap())[(0) as usize]).as_str());
        ::std::mem::drop((ys).unwrap());
    }
}

mod zr_memory {
    pub(crate) use ::zrrt::owner::Memory;
    pub(crate) use ::zrrt::System as SystemMem;
    pub(crate) use ::zrrt::owner::Arena as ArenaMem;
}
