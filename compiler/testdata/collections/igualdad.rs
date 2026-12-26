#![forbid(unsafe_code)]
// Generado por zer desde igualdad.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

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
impl<T: crate::ZrPrint> crate::ZrPrint for ::zrrt::collections::HashSet<T> {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push('{');
        for (i, item) in self.iter().enumerate() {
            if i != 0 { out.push_str(", "); }
            crate::ZrPrint::render(item, out, true);
        }
        out.push('}');
    }
}

#[derive(Clone)]
struct Ficha {
    id: i32,
    nombre: String,
}

impl Ficha {
    fn __zr_eq(&self, otra: &Ficha) -> bool {
        return self.id == otra.id;
    }
}

impl ::std::cmp::PartialEq for Ficha {
    fn eq(&self, other: &Self) -> bool { self.__zr_eq(other) }
}

fn main() {
    let mut uno: ::zrrt::collections::HashMap<i32, Ficha> = ::zrrt::collections::HashMap::<i32, Ficha>::new();
    let mut dos: ::zrrt::collections::HashMap<i32, Ficha> = ::zrrt::collections::HashMap::<i32, Ficha>::new();
    (uno).set(1, Ficha { id: 1, nombre: String::from("Ana") });
    (dos).set(1, Ficha { id: 1, nombre: String::from("otra") });
    println!("{}", (&uno == &dos));
    (dos).set(1, Ficha { id: 2, nombre: String::from("Ana") });
    println!("{}", (&uno != &dos));
    let mut grupos: ::zrrt::collections::HashMap<String, ::zrrt::collections::HashSet<String>> = ::zrrt::collections::HashMap::<String, ::zrrt::collections::HashSet<String>>::new();
    ((grupos).get_or_set(String::from("a"), ::zrrt::collections::HashSet::<String>::new())).add(String::from("uno"));
    let mut copia: ::zrrt::collections::HashMap<String, ::zrrt::collections::HashSet<String>> = grupos.clone();
    println!("{}", (&grupos == &copia));
    ((copia).get_or_set(String::from("a"), ::zrrt::collections::HashSet::<String>::new())).add(String::from("dos"));
    println!("{} {} {}", { let mut __zr_out_0 = String::new(); crate::ZrPrint::render(&(grupos), &mut __zr_out_0, false); __zr_out_0 }, { let mut __zr_out_1 = String::new(); crate::ZrPrint::render(&(copia), &mut __zr_out_1, false); __zr_out_1 }, (&grupos != &copia));
}
