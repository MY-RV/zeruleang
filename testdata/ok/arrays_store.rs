// Generado por zer desde arrays_store.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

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
        { let __zr_array_1 = j; (self.jobs).push(__zr_array_1); };
    }

    fn count(&self) -> i32 {
        return ((self.jobs).len() as i32);
    }

    fn peek(&self) -> Job {
        return (self.jobs)[ (0) as usize].clone();
    }

    fn rename(&mut self, name: &str) {
        {
            let __zr_array_2 = name.to_string();
            let __zr_array_3 = (0) as usize;
            let _ = &((self.jobs)[__zr_array_3]);
            (self.jobs)[__zr_array_3].name = __zr_array_2;
        }
    }

    fn release(self) -> Vec<Job> {
        return self.jobs;
    }
}

fn copyJobs(s: &Store) -> Vec<Job> {
    return (&(s.jobs)).to_vec();
}

fn main() {
    let mut store: Store = Store { jobs: vec![], title: String::from("work") };
    let job: Job = Job { name: String::from("build") };
    store.add(job);
    store.add(Job { name: String::from("test") });
    { let __zr_array_4 = Job { name: String::from("ship") }; (store.jobs).push(__zr_array_4); };
    println!("{} {}", store.title, store.count());
    for j in (&(store.jobs)).iter() {
        store.title += ".";
        println!("{}", j.name);
    }
    println!("{}", store.title);
    store.rename("deploy");
    let mut peeked: Job = store.peek();
    peeked.name = String::from("copy");
    println!("{} {}", (store.jobs)[ (0) as usize].name, peeked.name);
    let mut backup: Store = store.clone();
    let copy: Vec<Job> = copyJobs(&store);
    {
        let __zr_array_5 = String::from("done");
        let __zr_array_6 = (0) as usize;
        let _ = &((store.jobs)[__zr_array_6]);
        (store.jobs)[__zr_array_6].name = __zr_array_5;
    }
    println!("{} {} {}", (backup.jobs)[ (0) as usize].name, (copy)[ (0) as usize].name, (store.jobs)[ (0) as usize].name);
    let released: Vec<Job> = store.release();
    println!("{} {}", ((released).len() as i32), backup.count());
    let detached: Vec<Job> = backup.jobs;
    backup.jobs = vec![];
    backup.add(Job { name: String::from("new") });
    println!("{} {} {}", ((detached).len() as i32), backup.count(), (backup.jobs)[ (0) as usize].name);
}
