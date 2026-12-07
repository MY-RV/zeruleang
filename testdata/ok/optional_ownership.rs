// Generado por zer desde optional_ownership.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

fn echo(s: &str) {
    println!("{}", s);
}

fn show(s: &Option<String>) {
    println!("{}", (s).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

fn showError(e: &ZrError) {
    println!("{}", e);
}

fn copyOptional(s: &Option<String>) -> Option<String> {
    return (*s).clone();
}

fn copyError(e: &ZrError) -> ZrError {
    return (*e).clone();
}

fn main() {
    println!("{}", owned());
    let s: Option<String> = Some(String::from("hola"));
    println!("{}", (s).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (s).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    show(&s);
    show(&Some(("literal").to_string()));
    show(&None);
    let text: String = String::from("prestado");
    show(&Some((&text).to_string()));
    println!("{}", text);
    let built: ZrError = ZrError { msg: (&text).to_string() };
    println!("{} {}", built, text);
    if (s).is_some() {
        echo((s).as_deref().unwrap());
        echo((s).as_deref().unwrap());
        println!("{} {}", (s).as_deref().unwrap(), (s).as_deref().unwrap());
        let t: String = ((s).as_deref().unwrap()).to_string();
        println!("{}", t);
        println!("{}", (s).as_deref().unwrap());
    }
    let cloned: Option<String> = (*(&s)).clone();
    println!("{}", (cloned).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (s).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (copyOptional(&s)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (s).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let e: Option<ZrError> = Some(ZrError { msg: ("falló").to_string() });
    println!("{}", (e).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (e).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    if (e).is_some() {
        showError((e).as_ref().unwrap());
        let ec: ZrError = (*((e).as_ref().unwrap())).clone();
        showError(&ec);
        println!("{}", copyError((e).as_ref().unwrap()));
        println!("{}", (e).as_ref().unwrap());
    }
}

fn owned() -> String {
    let s: Option<String> = Some(String::from("mío"));
    if !(s).is_some() {
        return String::from("vacío");
    }
    return (s).unwrap();
}
