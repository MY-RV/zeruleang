#![forbid(unsafe_code)]
// Generado por zer desde struct_fields.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
struct Leaf {
    text: String,
}

#[derive(Clone)]
struct Tree {
    left: Leaf,
    right: Leaf,
    id: String,
}

impl Leaf {
    fn text(&self) -> String {
        return self.text.clone();
    }

    fn append(&mut self, s: &str) {
        self.text += s;
    }
}

impl Tree {
    fn copyId(&self) -> String {
        return self.id.clone();
    }
}

fn join(a: &mut Leaf, b: &Leaf) {
    a.text += &b.text;
}

fn take(s: Leaf) -> String {
    return s.text;
}

fn main() {
    let mut t: Tree = Tree { left: Leaf { text: String::from("left") }, right: Leaf { text: String::from("right") }, id: String::from("fixed") };
    join(&mut t.left, &t.right);
    t.left.append("!");
    let copied: Tree = t.clone();
    let moved: Leaf = t.left;
    println!("{} {}", moved.text, t.right.text);
    t.left = Leaf { text: String::from("new") };
    println!("{} {}", t.left.text(), copied.left.text());
    let id: String = t.id.clone();
    println!("{} {}", id, t.copyId());
    println!("{}", take(t.left));
    t.left = Leaf { text: String::from("again") };
    let r#final: Tree = t;
    println!("{}", r#final.left.text);
}
