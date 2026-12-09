#![forbid(unsafe_code)]
// Generado por zer desde arrays_store.zr. No editar.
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
struct Store {
    jobs: Vec<Job>,
    title: String,
}

impl Store {
    fn add(&mut self, j: Job) {
        { let __zr_tmp_0 = j; let __zr_tmp_1 = &mut (self.jobs); __zr_tmp_1.push(__zr_tmp_0);  };
    }

    fn count(&self) -> usize {
        return ((self.jobs).len());
    }

    fn peek(&self) -> Job {
        return (self.jobs)[(0) as usize].clone();
    }

    fn rename(&mut self, name: &str) {
        {
            let __zr_tmp_2 = name.to_string();
            let __zr_tmp_3 = (0) as usize;
            let _ = &((self.jobs)[__zr_tmp_3]);
            (self.jobs)[__zr_tmp_3].name = __zr_tmp_2;
        }
    }

    fn release(self) -> Vec<Job> {
        return self.jobs;
    }
}

fn copyJobs(s: &Store) -> Vec<Job> {
    return (&(s.jobs)).to_vec();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut store: Store = Store { jobs: vec![], title: String::from("work") };
    let job: Job = Job { name: String::from("build") };
    store.add(job);
    store.add(Job { name: String::from("test") });
    { let __zr_tmp_4 = Job { name: String::from("ship") }; let __zr_tmp_5 = &mut (store.jobs); __zr_tmp_5.push(__zr_tmp_4);  };
    println!("{} {}", store.title, store.count());
    for j in (&(store.jobs)).iter() {
        store.title += ".";
        println!("{}", j.name);
    }
    println!("{}", store.title);
    store.rename("deploy");
    let mut peeked: Job = store.peek();
    peeked.name = String::from("copy");
    println!("{} {}", (store.jobs)[(0) as usize].name, peeked.name);
    let mut backup: Store = store.clone();
    let copy: Vec<Job> = copyJobs(&store);
    {
        let __zr_tmp_6 = String::from("done");
        let __zr_tmp_7 = (0) as usize;
        let _ = &((store.jobs)[__zr_tmp_7]);
        (store.jobs)[__zr_tmp_7].name = __zr_tmp_6;
    }
    println!("{} {} {}", (backup.jobs)[(0) as usize].name, (copy)[(0) as usize].name, (store.jobs)[(0) as usize].name);
    let released: Vec<Job> = (store).release();
    println!("{} {}", ((released).len()), backup.count());
    let detached: Vec<Job> = backup.jobs;
    backup.jobs = vec![];
    backup.add(Job { name: String::from("new") });
    println!("{} {} {}", ((detached).len()), backup.count(), (backup.jobs)[(0) as usize].name);
}
