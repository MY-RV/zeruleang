// Generado por zer desde struct_params.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
struct Job {
    name: String,
    id: i32,
}

fn main() {
    let mut j: Job = Job { name: String::from("a"), id: 1 };
    inspect(&j);
    edit(&mut j);
    forward(&mut j);
    let saved: Job = duplicate(&j);
    take(saved);
    take(j.clone());
    println!("{}", j.name);
    let text: String = String::from("owned");
    textTake(text);
    textTake(String::from("literal"));
    number(3);
    let returned: Job = make();
    println!("{}", returned.name);
    relay("view");
}

fn inspect(j: &Job) {
    println!("{}", j.name);
}

fn edit(j: &mut Job) {
    j.id += 1;
    j.name += "b";
}

fn forward(j: &mut Job) {
    inspect(&*j);
    edit(&mut *j);
}

fn duplicate(j: &Job) -> Job {
    return (*j).clone();
}

fn take(mut j: Job) {
    j.id += 1;
    println!("{} {}", j.id, j.name);
}

fn textTake(s: String) {
    println!("{}", s);
}

fn number(n: i32) {
    println!("{}", n);
}

fn make() -> Job {
    let j: Job = Job { name: String::from("returned"), id: 7 };
    return j;
}

fn relay(s: &str) {
    textTake(s.to_string());
    println!("{}", s);
}
