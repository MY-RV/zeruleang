#![forbid(unsafe_code)]
// Generado por zer desde v0_s05_calls.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
struct Job {
    name: String,
    items: Vec<i32>,
}

#[derive(Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

impl Job {
    fn change(&mut self) {
        { let __zr_tmp_0 = 9; let __zr_tmp_1 = &mut (self.items); __zr_tmp_1.push(__zr_tmp_0);  };
        self.name = String::from("changed");
    }

    fn finish(mut self) -> String {
        self.change();
        return self.name;
    }
}

fn keep(value: String) {
    println!("{}", value);
}

fn keepJob(mut value: Job) {
    value.change();
    println!("{}", ((value.items).len()));
}

fn keepArray(values: Vec<i32>) {
    println!("{}", ((values).len()));
}

fn keepPoint(value: Point) {
    println!("{}", value.x);
}

fn main() {
    let word: String = String::from("hello");
    keep(word.clone());
    println!("{}", word);
    keep(word.clone());
    println!("{}", word);
    let job: Job = Job { name: String::from("original"), items: vec![1] };
    keepJob(job.clone());
    println!("{} {}", job.name, ((job.items).len()));
    println!("{}", (job.clone()).finish());
    println!("{} {}", job.name, ((job.items).len()));
    let point: Point = Point { x: 3, y: 4 };
    keepPoint(point.clone());
    println!("{}", point.x);
    let repeated: String = String::from("twice");
    keep(repeated.clone());
    keep(repeated);
    let looped: String = String::from("loop");
    for _ in 0..2 {
        keep(looped.clone());
    }
    println!("{}", looped);
    let both: String = String::from("both");
    if true {
        keep(both.clone());
    } else {
        keep(both.clone());
    }
    println!("{}", both);
    let numbers: Vec<i32> = vec![1, 2];
    for n in (&(numbers)).iter() {
        keepArray((&(numbers)).to_vec());
    }
    let branch: String = String::from("branch");
    if true {
        keep(branch.clone());
    }
    println!("{}", branch);
}
