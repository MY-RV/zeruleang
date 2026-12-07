// Generado por zer desde optional_modes.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

#[derive(Clone)]
struct Job {
    name: String,
}

impl Job {
    fn optional(&self) -> (Option<Job>, Option<ZrError>) {
        return (Some((*self).clone()), None);
    }
}

fn inspect(j: &Option<Job>) {
    let local: Option<Job> = (*j).clone();
    if (local).is_some() {
        println!("{}", (local).as_ref().unwrap().name);
    }
}

fn exclusive(j: &mut Option<Job>) {
    println!("{}", (j).is_some());
}

fn keep(j: Option<Job>) -> Option<Job> {
    return j;
}

fn main() {
    let mut j: Option<Job> = Some(Job { name: String::from("prestado") });
    inspect(&j);
    if (j).is_some() {
        inspect(&Some((*((j).as_ref().unwrap())).clone()));
        let (copy, err) = (j).as_ref().unwrap().optional();
        if (err).is_some() {
            return;
        }
        println!("{}", (copy).as_ref().unwrap().name);
        exclusive(&mut j);
        if (j).is_some() {
            let owned: Option<Job> = keep(Some((j).unwrap()));
            if (owned).is_some() {
                println!("{}", (owned).as_ref().unwrap().name);
            }
        }
    }
}
