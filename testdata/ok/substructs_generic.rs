#![forbid(unsafe_code)]
// Generado por zer desde substructs_generic.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
struct Wrap<T: ::std::clone::Clone + 'static> {
    data: Wrap_data<T>,
    tag: Wrap_tag,
}

#[derive(Clone)]
struct Wrap_data<T: ::std::clone::Clone + 'static> {
    value: T,
    deep: Wrap_data_deep<T>,
}

#[derive(Clone, Copy)]
struct Wrap_data_deep<T: ::std::clone::Clone + 'static> {
    item: T,
}

#[derive(Clone, Copy)]
struct Wrap_tag {
    n: i32,
}

impl<T: ::std::clone::Clone + 'static> Wrap_data<T> {
    fn get<'zr>(&'zr self) -> &'zr T {
        return &(self.value);
    }

    fn make(value: &T) -> Wrap_data<T> {
        return Wrap_data::<T> { value: (*value).clone(), deep: Wrap_data_deep::<T> { item: (*value).clone() } };
    }
}

fn accept<'zr, T: ::std::clone::Clone + 'static>(d: &'zr Wrap_data<T>) -> &'zr T {
    return d.get();
}

fn main() {
    let a: Wrap<String> = Wrap::<String> { data: Wrap_data::<String> { value: String::from("hello"), deep: Wrap_data_deep::<String> { item: String::from("nested") } }, tag: Wrap_tag { n: 2 } };
    println!("{}", (accept::<String>(&a.data)).as_str());
    let b: Wrap_data<String> = Wrap_data::<String>::make(&(("factory").to_string()));
    println!("{}", (b.get()).as_str());
    println!("{}", a.data.deep.item);
    let c: Wrap_tag = Wrap_tag { n: 3 };
    println!("{}", c.n);
}
