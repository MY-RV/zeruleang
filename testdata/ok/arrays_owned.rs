#![forbid(unsafe_code)]
// Generado por zer desde arrays_owned.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

mod zr_rt {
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

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let xs: Vec<i32> = make();
    let ys: Vec<i32> = (&(xs)).to_vec();
    let mut moved: Vec<i32> = xs;
    { let __zr_tmp_0 = 8; (moved).push(__zr_tmp_0); };
    println!("{} {}", ((ys).len() as i32), ((moved).len() as i32));
    let kept: Vec<i32> = keep(moved);
    println!("{}", sumLater(&(kept)));
    let mut empty: Vec<i32> = vec![];
    empty = vec![];
    println!("{} {}", sumLater(&(vec![])), ((empty).len() as i32));
    let mut restored: Vec<i32> = vec![4];
    let destination: Vec<i32> = restored;
    restored = vec![5];
    println!("{} {}", (destination)[(0) as usize], (restored)[(0) as usize]);
    let mut words: Vec<String> = vec![String::from("ana"), String::from("bea")];
    let first: String = ((words)[(0) as usize]).clone();
    {
        let __zr_tmp_1 = String::from("luz");
        let __zr_tmp_2 = (0) as usize;
        let _ = &((words)[__zr_tmp_2]);
        (words)[__zr_tmp_2] = __zr_tmp_1;
    }
    {
        let __zr_tmp_4 = (1) as usize;
        let _ = &((words)[__zr_tmp_4]);
        let __zr_tmp_3 = String::from("!");
        (words)[__zr_tmp_4] += &__zr_tmp_3;
    }
    println!("{} {} {}", first, ((words)[(0) as usize]).as_str(), ((words)[(1) as usize]).as_str());
    let name: String = String::from("sol");
    { let __zr_tmp_5 = name; (words).push(__zr_tmp_5); };
    let extra: String = String::from("mar");
    let more: Vec<String> = vec![extra];
    println!("{} {}", ((words)[(2) as usize]).as_str(), ((more)[(0) as usize]).as_str());
    let copied: Vec<i32> = copyView(&(kept));
    println!("{} {}", ((copied).len() as i32), ((kept).len() as i32));
}

fn make() -> Vec<i32> {
    return vec![1, 2];
}

fn keep(xs: Vec<i32>) -> Vec<i32> {
    return xs;
}

fn sumLater(xs: &[i32]) -> i32 {
    let mut total: i32 = 0;
    for v in (xs).iter() {
        total += (*v);
    }
    return total;
}

fn copyView(xs: &[i32]) -> Vec<i32> {
    return (xs).to_vec();
}
