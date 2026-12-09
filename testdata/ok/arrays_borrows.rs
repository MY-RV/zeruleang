#![forbid(unsafe_code)]
// Generado por zer desde arrays_borrows.zr. No editar.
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

fn take(xs: Vec<i32>) -> i32 {
    return 0;
}

fn takeWords(xs: Vec<String>) -> String {
    return String::from("a");
}

fn both(xs: &[i32], ys: Vec<i32>) {
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let indexed: Vec<i32> = vec![1];
    println!("{}", (indexed)[(take((&(indexed)).to_vec())) as usize]);
    let words: Vec<String> = vec![String::from("a")];
    println!("{}", ((((words)[(0) as usize]).as_str()).to_string() == (&takeWords((&(words)).to_vec())).to_string()));
    let interpolated: Vec<i32> = vec![1];
    println!("{} {}", (interpolated)[(0) as usize], take((&(interpolated)).to_vec()));
    let args: Vec<i32> = vec![1];
    both(&(args), (&(args)).to_vec());
    let mut pushed: Vec<i32> = vec![1];
    { let __zr_tmp_0 = take((&(pushed)).to_vec()); let __zr_tmp_1 = &mut (pushed); __zr_tmp_1.push(__zr_tmp_0);  };
    let mut assigned: Vec<i32> = vec![1];
    {
        let __zr_tmp_2 = take((&(assigned)).to_vec());
        let __zr_tmp_3 = (0) as usize;
        let _ = &((assigned)[__zr_tmp_3]);
        (assigned)[__zr_tmp_3] = __zr_tmp_2;
    }
    let mut added: Vec<i32> = vec![1];
    {
        let __zr_tmp_5 = (0) as usize;
        let _ = &((added)[__zr_tmp_5]);
        let __zr_tmp_4 = take((&(added)).to_vec());
        (added)[__zr_tmp_5] += __zr_tmp_4;
    }
}
