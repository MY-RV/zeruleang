#![forbid(unsafe_code)]
// Generado por zer desde arrays_struct_modes.zr. No editar.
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
    name: String,
}

#[derive(Clone)]
struct Queue {
    jobs: ::std::vec::Vec<Job>,
}

#[derive(Clone, Copy)]
struct Vec {
    len: i32,
}

impl Queue {
    fn add(&mut self, j: Job) {
        { let __zr_tmp_0 = j; let __zr_tmp_1 = &mut (self.jobs); __zr_tmp_1.push(__zr_tmp_0);  };
    }
}

impl Vec {
    fn push(&self) -> i32 {
        return self.len;
    }

    fn len(&self) -> i32 {
        return self.len;
    }
}

fn add(xs: &mut ::std::vec::Vec<Job>, j: Job) {
    { let __zr_tmp_2 = j; let __zr_tmp_3 = &mut (*(xs)); __zr_tmp_3.push(__zr_tmp_2);  };
}

fn read(xs: &[Job]) -> String {
    return (xs)[(0) as usize].name.clone();
}

fn keep(xs: ::std::vec::Vec<Job>) -> ::std::vec::Vec<Job> {
    return xs;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut jobs: ::std::vec::Vec<Job> = vec![];
    add(&mut jobs, Job { name: String::from("a") });
    println!("{}", read(&(jobs)));
    let moved: ::std::vec::Vec<Job> = keep(jobs);
    println!("{} {}", ((moved).len()), (moved)[(0) as usize].name);
    let mut queues: ::std::vec::Vec<Queue> = vec![Queue { jobs: vec![] }];
    (queues)[(0) as usize].add(Job { name: String::from("b") });
    { let __zr_tmp_4 = (0) as usize; let _ = &((queues)[__zr_tmp_4]); let __zr_tmp_5 = Job { name: String::from("c") }; let __zr_tmp_6 = &mut ((queues)[__zr_tmp_4].jobs); __zr_tmp_6.push(__zr_tmp_5);  };
    {
        let __zr_tmp_7 = String::from("updated");
        let __zr_tmp_8 = (0) as usize;
        let _ = &((queues)[__zr_tmp_8]);
        let __zr_tmp_9 = (0) as usize;
        let _ = &(((queues)[__zr_tmp_8].jobs)[__zr_tmp_9]);
        ((queues)[__zr_tmp_8].jobs)[__zr_tmp_9].name = __zr_tmp_7;
    }
    for q in (&(queues)).iter() {
        for j in (&(q.jobs)).iter() {
            println!("{}", j.name);
        }
    }
    let mut saved: ::std::vec::Vec<Job> = (&((queues)[(0) as usize].jobs)).to_vec();
    {
        let __zr_tmp_10 = String::from("saved");
        let __zr_tmp_11 = (0) as usize;
        let _ = &((saved)[__zr_tmp_11]);
        (saved)[__zr_tmp_11].name = __zr_tmp_10;
    }
    println!("{} {}", ((queues)[(0) as usize].jobs)[(0) as usize].name, (saved)[(0) as usize].name);
    let lengths: ::std::vec::Vec<Vec> = vec![Vec { len: 7 }];
    println!("{} {} {} {}", ((lengths).len()), (lengths)[(0) as usize].len, (lengths)[(0) as usize].len(), (lengths)[(0) as usize].push());
    for j in (&(vec![Job { name: String::from("inline") }])).iter() {
        println!("{}", j.name);
    }
}
