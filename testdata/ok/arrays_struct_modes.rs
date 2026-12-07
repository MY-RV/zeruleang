// Generado por zer desde arrays_struct_modes.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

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
        { let __zr_array_1 = j; (self.jobs).push(__zr_array_1); };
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
    { let __zr_array_2 = j; (xs).push(__zr_array_2); };
}

fn read(xs: &[Job]) -> String {
    return (xs)[ (0) as usize].name.clone();
}

fn keep(xs: ::std::vec::Vec<Job>) -> ::std::vec::Vec<Job> {
    return xs;
}

fn main() {
    let mut jobs: ::std::vec::Vec<Job> = vec![];
    add(&mut jobs, Job { name: String::from("a") });
    println!("{}", read(&(jobs)));
    let moved: ::std::vec::Vec<Job> = keep(jobs);
    println!("{} {}", ((moved).len() as i32), (moved)[ (0) as usize].name);
    let mut queues: ::std::vec::Vec<Queue> = vec![Queue { jobs: vec![] }];
    (queues)[ (0) as usize].add(Job { name: String::from("b") });
    { let __zr_array_4 = (0) as usize; let _ = &((queues)[__zr_array_4]); let __zr_array_3 = Job { name: String::from("c") }; ((queues)[__zr_array_4].jobs).push(__zr_array_3); };
    {
        let __zr_array_5 = String::from("updated");
        let __zr_array_6 = (0) as usize;
        let _ = &((queues)[__zr_array_6]);
        let __zr_array_7 = (0) as usize;
        let _ = &(((queues)[__zr_array_6].jobs)[__zr_array_7]);
        ((queues)[__zr_array_6].jobs)[__zr_array_7].name = __zr_array_5;
    }
    for q in (&(queues)).iter() {
        for j in (&(q.jobs)).iter() {
            println!("{}", j.name);
        }
    }
    let mut saved: ::std::vec::Vec<Job> = (&((queues)[ (0) as usize].jobs)).to_vec();
    {
        let __zr_array_8 = String::from("saved");
        let __zr_array_9 = (0) as usize;
        let _ = &((saved)[__zr_array_9]);
        (saved)[__zr_array_9].name = __zr_array_8;
    }
    println!("{} {}", ((queues)[ (0) as usize].jobs)[ (0) as usize].name, (saved)[ (0) as usize].name);
    let lengths: ::std::vec::Vec<Vec> = vec![Vec { len: 7 }];
    println!("{} {} {} {}", ((lengths).len() as i32), (lengths)[ (0) as usize].len, (lengths)[ (0) as usize].len(), (lengths)[ (0) as usize].push());
    for j in (&(vec![Job { name: String::from("inline") }])).iter() {
        println!("{}", j.name);
    }
}
