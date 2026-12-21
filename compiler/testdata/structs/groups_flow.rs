#![forbid(unsafe_code)]
// Generado por zer desde groups_flow.zr. No editar.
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

#[derive(Clone, Copy)]
struct Item {
}

#[derive(Clone)]
struct Buckets {
    left: Vec<i32>,
    right: Vec<i32>,
}

fn stamp(label: &str, value: i32) -> i32 {
    println!("{}", label);
    return value;
}

fn ordered(first: i32, second: i32) {
    println!("{} {}", first, second);
}

fn orderedReturn() -> (i32, i32) {
    return (stamp("return-first", 1), stamp("return-second", 2));
}

fn structNameReturn() -> (i32,) {
    return (stamp("struct-name", 6),);
}

fn hidden(__zr_group_2: i32) {
    let __zr_group_1: i32 = 3;
    println!("{}", __zr_group_2 + __zr_group_1);
}

fn maybe(present: bool) -> Option<i32> {
    return {
        '__zr_blk_0: {
            if present {
                break '__zr_blk_0 Some(2);
            }
            break '__zr_blk_0 None;
        }
    };
}

fn view(__zr_group_3: &str) {
    println!("{}", __zr_group_3);
}

fn both(left: &mut Vec<i32>, right: &mut Vec<i32>) {
    { let __zr_tmp_1 = 2; let __zr_tmp_2 = &mut (*(left)); __zr_tmp_2.push(__zr_tmp_1);  };
    { let __zr_tmp_3 = 3; let __zr_tmp_4 = &mut (*(right)); __zr_tmp_4.push(__zr_tmp_3);  };
}

fn defaultEdit(scratch: &mut Vec<i32>, content: &mut String) {
    { let __zr_tmp_5 = 2; let __zr_tmp_6 = &mut (*(scratch)); __zr_tmp_6.push(__zr_tmp_5);  };
    println!("{} {}", ((scratch).len()), content.as_str());
}

fn optionalEdit(content: &mut Option<String>) {
    println!("{}", (content).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    ordered(stamp("call-first", 1), stamp("call-second", 2));
    let (first, mut second) = orderedReturn();
    println!("{} {}", first, second);
    let (__zr_group_18,) = structNameReturn();
    println!("{}", __zr_group_18);
    hidden(2);
    let __zr_group_19: i32 = stamp("local-second", 4);
    let __zr_group_20: i32 = stamp("local-first", 3);
    ordered(__zr_group_20, __zr_group_19);
    let mut __zr_group_21: String = String::from("first");
    view(&__zr_group_21);
    let (__zr_group_22,) = ((&__zr_group_21).to_string(),);
    view(&__zr_group_22);
    view(&__zr_group_21);
    __zr_group_21 = String::from("second");
    view(&__zr_group_21);
    (__zr_group_21,) = (String::from("third"),);
    view(&__zr_group_21);
    let a: Option<i32> = {
        '__zr_blk_7: {
            break '__zr_blk_7 None;
        }
    };
    let b: Option<i32> = {
        '__zr_blk_8: {
            break '__zr_blk_8 Some(1);
        }
    };
    println!("{} {} {} {}", (a).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (b).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (maybe(true)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (maybe(false)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let failure: ZrError = {
        '__zr_blk_9: {
            break '__zr_blk_9 ZrError::from(("block-error").to_string());
        }
    };
    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&failure)));
    let typed: usize = {
        '__zr_blk_10: {
            let values: Vec<i32> = vec![1, 2];
            break '__zr_blk_10 ((values).len());
        }
    };
    println!("{}", typed);
    '__zr_blk_11: for i in 0..3 {
        let value: i32 = {
            '__zr_blk_12: {
                if i == 0 {
                    continue '__zr_blk_11;
                }
                if i == 2 {
                    break '__zr_blk_11;
                }
                break '__zr_blk_12 i;
            }
        };
        println!("{}", value);
    }
    let mut buckets: Buckets = Buckets { left: vec![1], right: vec![1] };
    both(&mut buckets.left, &mut buckets.right);
    println!("{} {}", ((buckets.left).len()), ((buckets.right).len()));
    let (__zr_group_37, __zr_group_38) = orderedReturn();
    (_, second) = (__zr_group_37, __zr_group_38);
    println!("{}", second);
    let __zr_group_39: String = String::from("value");
    defaultEdit(&mut (vec![1]), &mut (String::from("a")));
    optionalEdit(&mut (None));
}
