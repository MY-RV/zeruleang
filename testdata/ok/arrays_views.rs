#![forbid(unsafe_code)]
// Generado por zer desde arrays_views.zr. No editar.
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

fn copy<'zr>(xs: &'zr [i32]) -> &'zr [i32] {
    return xs;
}

fn append(mut xs: Vec<i32>) -> Vec<i32> {
    { let __zr_tmp_0 = 3; let __zr_tmp_1 = &mut (xs); __zr_tmp_1.push(__zr_tmp_0);  };
    {
        let __zr_tmp_3 = (0) as usize;
        let _ = &((xs)[__zr_tmp_3]);
        let __zr_tmp_2 = 4;
        (xs)[__zr_tmp_3] += __zr_tmp_2;
    }
    return xs;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut xs: Vec<i32> = vec![1, 2];
    let owned = copy(&(xs));
    let added: Vec<i32> = append((owned).to_owned());
    println!("{} {} {}", (xs)[(0) as usize], (added)[(0) as usize], ((added).len()));
    let mut words: Vec<String> = vec![String::from("ana"), String::from("bea")];
    for (i, word) in (&(words)).iter().enumerate() {
        let saved: String = word.to_string();
        println!("{} {} {}", i, saved, word.as_str());
    }
    { let __zr_tmp_4 = ((words)[(0) as usize]).clone(); let __zr_tmp_5 = &mut (words); __zr_tmp_5.push(__zr_tmp_4);  };
    {
        let __zr_tmp_6 = ((words)[(0) as usize]).clone();
        let __zr_tmp_7 = (1) as usize;
        let _ = &((words)[__zr_tmp_7]);
        (words)[__zr_tmp_7] = __zr_tmp_6;
    }
    println!("{} {} {}", ((words)[(0) as usize]).as_str(), ((words)[(1) as usize]).as_str(), ((words)[(2) as usize]).as_str());
    let tail: String = String::from("!");
    {
        let __zr_tmp_9 = (0) as usize;
        let _ = &((words)[__zr_tmp_9]);
        let __zr_tmp_8 = tail.clone();
        (words)[__zr_tmp_9] += &__zr_tmp_8;
    }
    println!("{} {}", ((words)[(0) as usize]).as_str(), tail);
    let ys: Vec<i32> = (if true { (&(xs)).to_vec() } else { vec![9] });
    println!("{} {}", ((ys).len()), ((xs).len()));
    let immediate: Vec<i32> = (&(vec![6, 7])).to_vec();
    println!("{}", (immediate)[(0) as usize]);
    {
        let __zr_tmp_11 = (((xs).len()) - 1usize) as usize;
        let _ = &((xs)[__zr_tmp_11]);
        let __zr_tmp_10 = (xs)[(0) as usize];
        (xs)[__zr_tmp_11] += __zr_tmp_10;
    }
    println!("{}", (xs)[(1) as usize]);
    let consumed: Vec<i32> = vec![8, 9];
    for v in (&(append(consumed))).iter() {
        println!("{}", (*v));
    }
    for v in (copy(&(xs))).iter() {
        println!("{}", (*v));
    }
}
