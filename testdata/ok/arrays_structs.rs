// Generado por zer desde arrays_structs.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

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

fn main() {
    let mut jobs: Vec<Job> = vec![];
    { let __zr_array_1 = Job { id: 1, name: String::from("ana") }; (jobs).push(__zr_array_1); };
    { let __zr_array_2 = Job { id: 2, name: String::from("bea") }; (jobs).push(__zr_array_2); };
    for j in (&(jobs)).iter() {
        println!("{}", j.name);
    }
    {
        let __zr_array_3 = String::from("x");
        let __zr_array_4 = (0) as usize;
        let _ = &((jobs)[__zr_array_4]);
        (jobs)[__zr_array_4].name = __zr_array_3;
    }
    let mut first: Job = (jobs)[ (0) as usize].clone();
    first.name = String::from("copy");
    let name: String = (jobs)[ (0) as usize].name.clone();
    {
        let __zr_array_6 = (0) as usize;
        let _ = &((jobs)[__zr_array_6]);
        let __zr_array_5 = String::from("!");
        (jobs)[__zr_array_6].name += &__zr_array_5;
    }
    println!("{} {} {}", name, (jobs)[ (0) as usize].name, first.name);
    (jobs)[ (0) as usize].rename("changed");
    println!("{}", (jobs)[ (0) as usize].describe());
    let done: String = ((jobs)[ (1) as usize].clone()).finish();
    println!("{} {}", done, (jobs)[ (1) as usize].name);
    let snapshot: Vec<Job> = (&(jobs)).to_vec();
    {
        let __zr_array_7 = String::from("later");
        let __zr_array_8 = (0) as usize;
        let _ = &((jobs)[__zr_array_8]);
        (jobs)[__zr_array_8].name = __zr_array_7;
    }
    println!("{} {}", (snapshot)[ (0) as usize].name, (jobs)[ (0) as usize].name);
    let mut counts: Vec<Count> = vec![Count { value: 1 }, Count { value: 2 }];
    let mut count: Count = (counts)[ (0) as usize];
    count.value += 1;
    println!("{} {}", (counts)[ (0) as usize].value, count.value);
    for c in (&(counts)).iter() {
        let copied: Count = (*c).clone();
        println!("{}", copied.value);
    }
    {
        let __zr_array_10 = (0) as usize;
        let _ = &((counts)[__zr_array_10]);
        let __zr_array_9 = (counts)[ (1) as usize].value;
        (counts)[__zr_array_10].value += __zr_array_9;
    }
    println!("{} {}", (counts)[ (0) as usize].value, (counts)[ (1) as usize].value);
}
