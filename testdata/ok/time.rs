#![forbid(unsafe_code)]
// Generado por zer desde time.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct __ZrDuration(pub(crate) ::std::time::Duration);
impl __ZrDuration {
    pub(crate) fn millis(&self) -> u64 { self.0.as_millis().try_into().expect("duración fuera de rango") }
}
impl ::std::fmt::Display for __ZrDuration {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { write!(f, "{}ms", self.0.as_millis()) }
}

fn show<T: ::std::clone::Clone + 'static + ::std::fmt::Display>(value: &T) {
    println!("{}", value);
}

fn copyDuration(value: crate::__ZrDuration) -> crate::__ZrDuration {
    return value;
}

fn main() {
    let d: crate::__ZrDuration = crate::__ZrDuration(::std::time::Duration::from_millis(1500u64));
    println!("{}", d);
    println!("{}", (d).millis());
    println!("{}", copyDuration(crate::__ZrDuration(::std::time::Duration::from_secs(2u64))));
    show::<crate::__ZrDuration>(&(crate::__ZrDuration(::std::time::Duration::from_secs((1u64).checked_mul(60).expect("duración fuera de rango")))));
    let maybe: Option<crate::__ZrDuration> = Some(d);
    println!("{}", (maybe).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let values: Vec<crate::__ZrDuration> = vec![d, crate::__ZrDuration(::std::time::Duration::from_millis(0u64))];
    for value in (&(values)).iter() {
        println!("{}", (*value));
    }
    let start: ::std::time::Instant = ::std::time::Instant::now();
    let elapsed: crate::__ZrDuration = crate::__ZrDuration((start).elapsed());
    println!("{}", (elapsed).millis() >= 0u64);
}
