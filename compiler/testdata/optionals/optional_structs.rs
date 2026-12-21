#![forbid(unsafe_code)]
// Generado por zer desde optional_structs.zr. No editar.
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

#[derive(Clone)]
struct Job {
    name: String,
    attempts: Option<i32>,
    enabled: Option<bool>,
    values: Option<Vec<Option<i32>>>,
}

impl Job {
    fn describe(&self) -> String {
        return self.name.clone();
    }

    fn rename(&mut self, name: &str) {
        self.name = name.to_string();
    }

    fn finish(self) -> String {
        return self.name;
    }
}

fn find(xs: &[Job], name: &str) -> (Option<Job>, Option<ZrError>) {
    for j in (xs).iter() {
        if ((&j.name).to_string() == (name).to_string()) {
            return (Some((*j).clone()), None);
        }
    }
    return (None, Some(ZrError::from(("no existe").to_string())));
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let jobs: Vec<Job> = vec![Job { name: String::from("build"), attempts: None, enabled: None, values: None }, Job { name: String::from("ship"), attempts: Some(2), enabled: Some(false), values: Some(vec![Some(1), None]) }];
    println!("{} {}", ((jobs)[(0) as usize].attempts).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((jobs)[(0) as usize].enabled).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (mut j, err) = find(&(jobs), "ship");
    if (err).is_some() {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err).as_ref().unwrap())));
        return;
    }
    println!("{} {}", (j).as_ref().unwrap().name, ((j).as_ref().unwrap().attempts).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (j).as_ref().unwrap().describe());
    let name: String = (j).as_ref().unwrap().name.clone();
    println!("{} {}", name, (j).as_ref().unwrap().name);
    (j).as_mut().unwrap().rename("deploy");
    println!("{}", (j).as_ref().unwrap().name);
    if ((j).as_ref().unwrap().enabled).unwrap_or(false) {
        println!("activo");
    } else {
        println!("inactivo");
    }
    let n: Option<i32> = ((j).as_ref().unwrap().attempts).clone();
    if (n).is_some() {
        println!("{}", (n).unwrap() + 1);
    }
    let mut numbers: Option<Vec<Option<i32>>> = ((j).as_ref().unwrap().values).clone();
    if (numbers).is_some() {
        { let __zr_tmp_0 = Some(3); let __zr_tmp_1 = &mut ((numbers).as_mut().unwrap()); __zr_tmp_1.push(__zr_tmp_0);  };
        println!("{} {} {} {}", (((numbers).as_ref().unwrap()).len()), (((numbers).as_ref().unwrap())[(0) as usize]).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (((numbers).as_ref().unwrap())[(1) as usize]).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (((numbers).as_ref().unwrap())[(2) as usize]).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    }
    println!("{}", ((j).unwrap()).finish());
    println!("{}", (jobs)[(1) as usize].name);
    let (missing, failure) = find(&(jobs), "missing");
    println!("{}", (failure).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
