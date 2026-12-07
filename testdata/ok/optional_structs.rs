// Generado por zer desde optional_structs.zr. No editar.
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
    attempts: Option<i32>,
    enabled: Option<bool>,
    values: Option<Vec<Option<i32>>>,
}

impl Job {
    fn describe(&self) -> String {
        return self.name.clone();
    }

    fn rename(&mut self, name: &str) {
        self.name = name.to_string();
    }

    fn finish(self) -> String {
        return self.name;
    }
}

fn find(xs: &[Job], name: &str) -> (Option<Job>, Option<ZrError>) {
    for j in (xs).iter() {
        if j.name == name {
            return (Some((*j).clone()), None);
        }
    }
    return (None, Some(ZrError { msg: ("no existe").to_string() }));
}

fn main() {
    let jobs: Vec<Job> = vec![Job { name: String::from("build"), attempts: None, enabled: None, values: None }, Job { name: String::from("ship"), attempts: Some(2), enabled: Some(false), values: Some(vec![Some(1), None]) }];
    println!("{} {}", ((jobs)[ (0) as usize].attempts).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((jobs)[ (0) as usize].enabled).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (mut j, err) = find(&(jobs), "ship");
    if (err).is_some() {
        println!("{}", (err).as_ref().unwrap());
        return;
    }
    println!("{} {}", (j).as_ref().unwrap().name, ((j).as_ref().unwrap().attempts).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (j).as_ref().unwrap().describe());
    let name: String = (j).as_ref().unwrap().name.clone();
    println!("{} {}", name, (j).as_ref().unwrap().name);
    (j).as_mut().unwrap().rename("deploy");
    println!("{}", (j).as_ref().unwrap().name);
    if ((j).as_ref().unwrap().enabled) == Some(true) {
        println!("activo");
    } else {
        println!("inactivo");
    }
    let n: Option<i32> = (j).as_ref().unwrap().attempts;
    if (n).is_some() {
        println!("{}", (n).unwrap() + 1);
    }
    let mut numbers: Option<Vec<Option<i32>>> = ((j).as_ref().unwrap().values).clone();
    if (numbers).is_some() {
        { let __zr_array_1 = Some(3); ((numbers).as_mut().unwrap()).push(__zr_array_1); };
        println!("{} {} {} {}", (((numbers).as_ref().unwrap()).len() as i32), (((numbers).as_ref().unwrap())[ (0) as usize]).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (((numbers).as_ref().unwrap())[ (1) as usize]).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (((numbers).as_ref().unwrap())[ (2) as usize]).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    }
    println!("{}", ((j).unwrap()).finish());
    println!("{}", (jobs)[ (1) as usize].name);
    let (missing, failure) = find(&(jobs), "missing");
    println!("{}", (failure).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
