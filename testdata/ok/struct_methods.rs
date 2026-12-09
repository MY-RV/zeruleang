#![forbid(unsafe_code)]
// Generado por zer desde struct_methods.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
struct Job {
    id: i64,
    name: String,
}

impl Job {
    fn describe(&self) -> String {
        return format!("{}", self.name);
    }

    fn rename(&mut self, n: &str) {
        self.name = n.to_string();
    }

    fn finish(self) -> String {
        return self.name;
    }

    fn new(id: i64, name: &str) -> Job {
        return Job { id: id, name: name.to_string() };
    }
}

fn main() {
    let mut j: Job = Job::new(1i64, "build");
    j.rename("deploy");
    println!("{}", j.describe());
    println!("{} {}", j.id, j.name);
    j.name += "!";
    println!("{}", (j).finish());
}
