#![forbid(unsafe_code)]
// Generado por zer desde layout_c.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[repr(C)]
#[derive(Clone, Copy)]
struct LayoutPair {
    tag: u8,
    value: i32,
    flags: u8,
}

#[repr(C)]
#[derive(Clone)]
struct LayoutFrame {
    kind: u8,
    pair: LayoutPair,
    code: u16,
}

#[derive(Clone, Copy)]
struct LayoutNative {
    tag: u8,
    value: i32,
    flags: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct LayoutBox<T: ::std::clone::Clone + 'static> {
    tag: u8,
    value: T,
}

fn main() {
    let frame: LayoutFrame = LayoutFrame { kind: 1u8, pair: LayoutPair { tag: 2u8, value: 3, flags: 4u8 }, code: 5u16 };
    let native: LayoutNative = LayoutNative { tag: 6u8, value: 7, flags: 8u8 };
    let boxed: LayoutBox<i32> = LayoutBox::<i32> { tag: 9u8, value: 10 };
    println!("{} {} {} {} {}", frame.kind, frame.pair.tag, frame.pair.value, frame.pair.flags, frame.code);
    println!("{} {} {}", native.tag, native.value, native.flags);
    println!("{} {}", boxed.tag, boxed.value);
}
