// Generado por zer desde struct_copy.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Copy)]
struct Point {
    x: i32,
    y: bool,
}

impl Point {
    fn get(self) -> i32 {
        return self.x;
    }

    fn inc(&mut self) {
        self.x += 1;
    }
}

fn copy(p: Point) -> Point {
    return p;
}

fn main() {
    let p: Point = Point { x: 4, y: true };
    let mut q: Point = p;
    let r: Point = copy(p);
    q.inc();
    println!("{} {} {} {}", p.get(), p.x, q.x, r.x);
    q.x = 9;
    println!("{}", q.x);
}
