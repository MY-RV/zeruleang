#![forbid(unsafe_code)]
// Generado por zer desde arrays_structs.zr. No editar.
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

#[derive(Clone)]
struct Job {
    id: i32,
    name: String,
}

#[derive(Clone, Copy)]
struct Count {
    value: i32,
}

impl Job {
    fn rename(&mut self, name: &str) {
        self.name = name.to_string();
    }

    fn describe(&self) -> String {
        return format!("{}: {}", self.id, self.name);
    }

    fn finish(self) -> String {
        return self.name;
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut jobs: Vec<Job> = vec![];
    { let __zr_tmp_0 = Job { id: 1, name: String::from("ana") }; let __zr_tmp_1 = &mut (jobs); __zr_tmp_1.push(__zr_tmp_0);  };
    { let __zr_tmp_2 = Job { id: 2, name: String::from("bea") }; let __zr_tmp_3 = &mut (jobs); __zr_tmp_3.push(__zr_tmp_2);  };
    for j in (&(jobs)).iter() {
        println!("{}", j.name);
    }
    {
        let __zr_tmp_4 = String::from("x");
        let __zr_tmp_5 = (0) as usize;
        let _ = &((jobs)[__zr_tmp_5]);
        (jobs)[__zr_tmp_5].name = __zr_tmp_4;
    }
    let mut first: Job = (jobs)[(0) as usize].clone();
    first.name = String::from("copy");
    let name: String = (jobs)[(0) as usize].name.clone();
    {
        let __zr_tmp_7 = (0) as usize;
        let _ = &((jobs)[__zr_tmp_7]);
        let __zr_tmp_6 = String::from("!");
        (jobs)[__zr_tmp_7].name += &__zr_tmp_6;
    }
    println!("{} {} {}", name, (jobs)[(0) as usize].name, first.name);
    (jobs)[(0) as usize].rename("changed");
    println!("{}", (jobs)[(0) as usize].describe());
    let done: String = ((jobs)[(1) as usize].clone()).finish();
    println!("{} {}", done, (jobs)[(1) as usize].name);
    let snapshot: Vec<Job> = (&(jobs)).to_vec();
    {
        let __zr_tmp_8 = String::from("later");
        let __zr_tmp_9 = (0) as usize;
        let _ = &((jobs)[__zr_tmp_9]);
        (jobs)[__zr_tmp_9].name = __zr_tmp_8;
    }
    println!("{} {}", (snapshot)[(0) as usize].name, (jobs)[(0) as usize].name);
    let mut counts: Vec<Count> = vec![Count { value: 1 }, Count { value: 2 }];
    let mut count: Count = (counts)[(0) as usize].clone();
    count.value += 1;
    println!("{} {}", (counts)[(0) as usize].value, count.value);
    for c in (&(counts)).iter() {
        let copied: Count = (*c).clone();
        println!("{}", copied.value);
    }
    {
        let __zr_tmp_11 = (0) as usize;
        let _ = &((counts)[__zr_tmp_11]);
        let __zr_tmp_10 = (counts)[(1) as usize].value;
        (counts)[__zr_tmp_11].value += __zr_tmp_10;
    }
    println!("{} {}", (counts)[(0) as usize].value, (counts)[(1) as usize].value);
}
