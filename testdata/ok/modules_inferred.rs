#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]
use crate::box_2::newBox;

fn main() {
    let r#box: crate::box_2::Box = newBox();
    let item: crate::items::Item = r#box.item;
    println!("{}", item.read());
}

mod box_2 {
    use crate::items::Item;
    use crate::items::make;

    #[derive(Clone)]
    pub(crate) struct Box {
        pub(crate) item: Item,
    }

    pub(crate) fn newBox() -> Box {
        return Box { item: make() };
    }
}

mod items {

    #[derive(Clone, Copy)]
    pub(crate) struct Item {
        pub(crate) value: i32,
    }

    impl Item {
        pub(crate) fn read(&self) -> i32 {
            return self.value;
        }
    }

    pub(crate) fn make() -> Item {
        return Item { value: 23 };
    }
}
