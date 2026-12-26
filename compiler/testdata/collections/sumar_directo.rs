#![forbid(unsafe_code)]
// Generado por zer desde sumar_directo.zr. No editar.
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
    ::std::thread_local! {
        static CURRENT_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) };
        static PANIC_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) };
    }
    static NEXT_ORIGIN: ::std::sync::atomic::AtomicU64 = ::std::sync::atomic::AtomicU64::new(1);
    pub(super) fn origin() -> u64 { NEXT_ORIGIN.fetch_add(1, ::std::sync::atomic::Ordering::Relaxed) }
    ::std::thread_local! { static ARROW_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) }; }
    pub(super) fn arrow_origin() -> Option<u64> { ARROW_ORIGIN.with(|c| c.take()) }
    pub(super) fn checked_arrow<T>(origin: u64, call: impl FnOnce() -> T) -> T {
        struct Restore(Option<u64>); impl Drop for Restore { fn drop(&mut self) { ARROW_ORIGIN.with(|c| c.set(self.0)); } }
        let _restore = Restore(ARROW_ORIGIN.with(|c| c.replace(Some(origin)))); call()
    }
    pub(super) struct Origin(Option<u64>);
    impl Origin {
        pub(super) fn enter(origin: Option<u64>) -> Self { Self(CURRENT_ORIGIN.with(|c| c.replace(origin))) }
    }
    impl Drop for Origin {
        fn drop(&mut self) { CURRENT_ORIGIN.with(|c| c.set(self.0)); }
    }
    pub(super) fn is_arithmetic_origin(payload: &(dyn ::std::any::Any + Send), origin: u64) -> bool {
        let native = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied());
        PANIC_ORIGIN.with(|p| p.get()) == Some(origin) && native.is_some_and(|message| {
            message.starts_with("corrimiento de ") ||
            message.starts_with("attempt to ") && (message.ends_with("with overflow") || message.ends_with("by zero") || message.ends_with("divisor of zero"))
        })
    }
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        super::ZrError::from(message(payload.as_ref()))
    }
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| PANIC_ORIGIN.with(|p| p.set(CURRENT_ORIGIN.with(|c| c.get())))));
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

fn __zr_quote(out: &mut ::std::string::String, chars: impl ::std::iter::Iterator<Item = char>, quote: char) {
    out.push(quote);
    for c in chars {
        match c {
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\0' => out.push_str("\\0"),
            '\\' => out.push_str("\\\\"),
            c if c == quote || quote == '"' && matches!(c, '{' | '}') => { out.push('\\'); out.push(c); }
            c if c.is_ascii_control() => ::std::fmt::Write::write_fmt(out, format_args!("\\x{:02x}", c as u32)).unwrap(),
            c => out.push(c),
        }
    }
    out.push(quote);
}

pub(crate) trait ZrPrint { fn render(&self, out: &mut ::std::string::String, nested: bool); }
impl crate::ZrPrint for String {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        let s: &str = self;
        if nested { crate::__zr_quote(out, s.chars(), '"'); } else { out.push_str(s); }
    }
}
impl crate::ZrPrint for i32 {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        ::std::fmt::Write::write_fmt(out, format_args!("{}", self)).unwrap();
    }
}
impl crate::ZrPrint for str {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        let s: &str = self;
        if nested { crate::__zr_quote(out, s.chars(), '"'); } else { out.push_str(s); }
    }
}
impl<K: crate::ZrPrint, V: crate::ZrPrint> crate::ZrPrint for ::zrrt::collections::HashMap<K, V> {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push('{');
        for (i, item) in self.iter().enumerate() {
            if i != 0 { out.push_str(", "); }
            crate::ZrPrint::render(&item.0, out, true);
            out.push_str(": ");
            crate::ZrPrint::render(&item.1, out, true);
        }
        out.push('}');
    }
}
impl<T: crate::ZrPrint + ?Sized> crate::ZrPrint for &T {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        crate::ZrPrint::render(&**self, out, nested);
    }
}
impl<T: crate::ZrPrint + ?Sized> crate::ZrPrint for &mut T {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        crate::ZrPrint::render(&**self, out, nested);
    }
}

#[derive(Clone, Copy)]
struct Punto {
    x: i32,
}

#[derive(Clone)]
struct Caja {
    n: i32,
    p: Punto,
    nombre: String,
}

#[derive(Clone)]
struct Registro {
    veces: ::zrrt::collections::HashMap<String, i32>,
}

impl Punto {
    fn __zr_add(&self, otro: &Punto) -> Punto {
        let __zr_call_origin_0 = crate::zr_rt::arrow_origin();
        let __zr_origin_1 = crate::zr_rt::Origin::enter(__zr_call_origin_0);
        return Punto { x: self.x + otro.x };
    }
}

impl Caja {
    fn num<'zr>(&'zr mut self) -> &'zr mut i32 {
        let __zr_call_origin_2 = crate::zr_rt::arrow_origin();
        let __zr_origin_3 = crate::zr_rt::Origin::enter(__zr_call_origin_2);
        return &mut (self.n);
    }

    fn punto<'zr>(&'zr mut self) -> &'zr mut Punto {
        let __zr_call_origin_4 = crate::zr_rt::arrow_origin();
        let __zr_origin_5 = crate::zr_rt::Origin::enter(__zr_call_origin_4);
        return &mut (self.p);
    }

    fn titulo<'zr>(&'zr mut self) -> &'zr mut String {
        let __zr_call_origin_6 = crate::zr_rt::arrow_origin();
        let __zr_origin_7 = crate::zr_rt::Origin::enter(__zr_call_origin_6);
        return &mut (self.nombre);
    }

    fn sube(&mut self) {
        let __zr_call_origin_8 = crate::zr_rt::arrow_origin();
        let __zr_origin_9 = crate::zr_rt::Origin::enter(__zr_call_origin_8);
        {
            let __zr_tmp_11 = self.num();
            let __zr_tmp_10 = 100;
            (*__zr_tmp_11) += __zr_tmp_10;
        }
    }
}

impl Registro {
    fn anota(&mut self, clave: &str) {
        let __zr_call_origin_12 = crate::zr_rt::arrow_origin();
        let __zr_origin_13 = crate::zr_rt::Origin::enter(__zr_call_origin_12);
        {
            let __zr_tmp_15 = (self.veces).get_or_set(clave.to_string(), 0);
            let __zr_tmp_14 = 1;
            (*__zr_tmp_15) += __zr_tmp_14;
        }
    }
}

impl ::std::ops::Add<Punto> for Punto {
    type Output = Punto;
    fn add(self, mut other: Punto) -> Self::Output { self.__zr_add(&other) }
}

fn avisa(donde: &str) -> i32 {
    let __zr_call_origin_16 = crate::zr_rt::arrow_origin();
    let __zr_origin_17 = crate::zr_rt::Origin::enter(__zr_call_origin_16);
    println!("paso por {}", donde);
    return 1;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_18 = crate::zr_rt::arrow_origin();
    let __zr_origin_19 = crate::zr_rt::Origin::enter(__zr_call_origin_18);
    let mut veces: ::zrrt::collections::HashMap<String, i32> = ::zrrt::collections::HashMap::<String, i32>::new();
    '__zr_blk_20: for palabra in (&(vec![String::from("a"), String::from("b"), String::from("a")])).iter() {
        {
            let __zr_tmp_22 = (veces).get_or_set(palabra.to_string(), 0);
            let __zr_tmp_21 = 1;
            (*__zr_tmp_22) += __zr_tmp_21;
        }
    }
    println!("{}", { let mut __zr_out_23 = String::new(); crate::ZrPrint::render(&(veces), &mut __zr_out_23, false); __zr_out_23 });
    let mut c: Caja = Caja { n: 1, p: Punto { x: 1 }, nombre: String::from("uno") };
    {
        let __zr_tmp_25 = c.num();
        let __zr_tmp_24 = 4;
        (*__zr_tmp_25) += __zr_tmp_24;
    }
    {
        let __zr_tmp_27 = c.num();
        let __zr_tmp_26 = 1;
        (*__zr_tmp_27) <<= __zr_tmp_26;
    }
    {
        let __zr_tmp_29 = c.num();
        let __zr_tmp_28 = 2;
        (*__zr_tmp_29) -= __zr_tmp_28;
    }
    { let __zr_tmp_30 = c.punto(); let __zr_tmp_31 = &(Punto { x: 5 }); let __zr_tmp_32 = ((*__zr_tmp_30)).__zr_add(__zr_tmp_31); (*__zr_tmp_30) = __zr_tmp_32; }
    {
        let __zr_tmp_34 = c.titulo();
        let __zr_tmp_33 = " y dos";
        (*__zr_tmp_34) += __zr_tmp_33;
    }
    c.sube();
    println!("{}", { let mut __zr_out_35 = String::new(); crate::ZrPrint::render(&(c), &mut __zr_out_35, false); __zr_out_35 });
    let mut textos: ::zrrt::collections::HashMap<i32, String> = ::zrrt::collections::HashMap::<i32, String>::new();
    let cola: String = String::from("!");
    {
        let __zr_tmp_37 = (textos).get_or_set(avisa("la clave"), String::from("hola"));
        let __zr_tmp_36 = &cola;
        (*__zr_tmp_37) += __zr_tmp_36;
    }
    {
        let __zr_tmp_39 = (textos).get_or_set(1, String::from(""));
        let __zr_tmp_38 = &cola;
        (*__zr_tmp_39) += __zr_tmp_38;
    }
    println!("{} {}", { let mut __zr_out_40 = String::new(); crate::ZrPrint::render(&(textos), &mut __zr_out_40, false); __zr_out_40 }, cola);
    {
        let __zr_tmp_42 = (veces).get_or_set(String::from("c"), avisa("el inicial"));
        let __zr_tmp_41 = avisa("lo que suma");
        (*__zr_tmp_42) += __zr_tmp_41;
    }
    let mut r: Registro = Registro { veces: ::zrrt::collections::HashMap::<String, i32>::new() };
    r.anota("x");
    r.anota("x");
    {
        let __zr_tmp_44 = (r.veces).get_or_set(String::from("y"), 5);
        let __zr_tmp_43 = 2;
        (*__zr_tmp_44) *= __zr_tmp_43;
    }
    if (r.veces).len() == 2usize {
        let mut sumar: ::std::boxed::Box<dyn FnMut() -> () + '_> = ::std::boxed::Box::new(|| { let __zr_arrow_origin_45 = crate::zr_rt::arrow_origin(); let __zr_origin_48 = crate::zr_rt::Origin::enter(__zr_arrow_origin_45); {
            {
                let __zr_tmp_47 = (r.veces).get_or_set(String::from("y"), 0);
                let __zr_tmp_46 = 1;
                (*__zr_tmp_47) += __zr_tmp_46;
            }
        } });
        (sumar)();
    }
    println!("{} {}", { let mut __zr_out_49 = String::new(); crate::ZrPrint::render(&(r.veces), &mut __zr_out_49, false); __zr_out_49 }, { let mut __zr_out_50 = String::new(); crate::ZrPrint::render(&(veces), &mut __zr_out_50, false); __zr_out_50 });
    let (n, err) = (match {
        let __zr_origin_51 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_53 = crate::zr_rt::Origin::enter(Some(__zr_origin_51));
            '__zr_blk_54: {
                {
                    let __zr_tmp_56 = (veces).get_or_set(String::from("a"), 0);
                    let __zr_tmp_55 = 1;
                    let __zr_tmp_57 = &mut (*__zr_tmp_56);
                    *__zr_tmp_57 = i32::checked_add(*__zr_tmp_57, __zr_tmp_55).expect("attempt to calculate with overflow");
                }
                break '__zr_blk_54 1;
            }
        })) {
            Ok(__zr_tmp_58) => {
                ::std::result::Result::Ok(__zr_tmp_58)
            },
            Err(__zr_tmp_59) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_59.as_ref(), __zr_origin_51) { ::std::panic::resume_unwind(__zr_tmp_59); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_59))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_60) => (Some(__zr_value_60), None), ::std::result::Result::Err(__zr_error_61) => (None, Some(__zr_error_61)) });
    println!("{} {}", (n).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
impl crate::ZrPrint for Caja {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push_str("Caja { ");
        out.push_str("n: ");
        crate::ZrPrint::render(&self.n, out, true);
        out.push_str(", p: ");
        crate::ZrPrint::render(&self.p, out, true);
        out.push_str(", nombre: ");
        crate::ZrPrint::render(&self.nombre, out, true);
        out.push_str(" }");
    }
}
impl crate::ZrPrint for Punto {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push_str("Punto { ");
        out.push_str("x: ");
        crate::ZrPrint::render(&self.x, out, true);
        out.push_str(" }");
    }
}
