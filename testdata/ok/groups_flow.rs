// Generado por zer desde groups_flow.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

#[derive(Clone, Copy)]
struct Item {
}

#[derive(Clone)]
struct Buckets {
    left: Vec<i32>,
    right: Vec<i32>,
}

fn stamp(label: &str, value: i32) -> i32 {
    println!("{}", label);
    return value;
}

fn ordered(first: i32, second: i32) {
    println!("{} {}", first, second);
}

fn orderedReturn() -> (i32, i32) {
    return (stamp("return-first", 1), stamp("return-second", 2));
}

fn structNameReturn() -> (i32,) {
    return (stamp("struct-name", 6),);
}

fn hidden(__zr_group_2: i32) {
    let __zr_group_1: i32 = 3;
    println!("{}", __zr_group_2 + __zr_group_1);
}

fn maybe(present: bool) -> Option<i32> {
    return '__zr_block_4: {
        if present {
            break '__zr_block_4 Some(2);
        }
        break '__zr_block_4 None;
    };
}

fn view(__zr_group_3: &str) {
    println!("{}", __zr_group_3);
}

fn both(left: &mut Vec<i32>, right: &mut Vec<i32>) {
    { let __zr_array_1 = 2; (left).push(__zr_array_1); };
    { let __zr_array_2 = 3; (right).push(__zr_array_2); };
}

fn defaultEdit(scratch: &mut Vec<i32>, text: &mut String) {
    { let __zr_array_3 = 2; (scratch).push(__zr_array_3); };
    println!("{} {}", ((scratch).len() as i32), text.as_str());
}

fn optionalEdit(text: &mut Option<String>) {
    println!("{}", (text).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

fn main() {
    ordered(stamp("call-first", 1), stamp("call-second", 2));
    let (first, mut second) = orderedReturn();
    println!("{} {}", first, second);
    let (__zr_group_5,) = structNameReturn();
    println!("{}", __zr_group_5);
    hidden(2);
    let __zr_group_6: i32 = stamp("local-second", 4);
    let __zr_group_7: i32 = stamp("local-first", 3);
    ordered(__zr_group_7, __zr_group_6);
    let mut __zr_group_8: String = String::from("first");
    view(&__zr_group_8);
    let (__zr_group_9,) = ((&__zr_group_8).to_string(),);
    view(&__zr_group_9);
    view(&__zr_group_8);
    __zr_group_8 = String::from("second");
    view(&__zr_group_8);
    (__zr_group_8,) = (String::from("third"),);
    view(&__zr_group_8);
    let a: Option<i32> = '__zr_block_10: {
        break '__zr_block_10 None;
    };
    let b: Option<i32> = '__zr_block_11: {
        break '__zr_block_11 Some(1);
    };
    println!("{} {} {} {}", (a).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (b).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (maybe(true)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (maybe(false)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let failure: ZrError = '__zr_block_12: {
        break '__zr_block_12 ZrError { msg: ("block-error").to_string() };
    };
    println!("{}", failure);
    let typed: i32 = '__zr_block_13: {
        let values: Vec<i32> = vec![1, 2];
        break '__zr_block_13 ((values).len() as i32);
    };
    println!("{}", typed);
    '__zr_loop_15: for i in 0..3 {
        let value: i32 = '__zr_block_14: {
            if i == 0 {
                continue '__zr_loop_15;
            }
            if i == 2 {
                break '__zr_loop_15;
            }
            break '__zr_block_14 i;
        };
        println!("{}", value);
    }
    let mut buckets: Buckets = Buckets { left: vec![1], right: vec![1] };
    both(&mut buckets.left, &mut buckets.right);
    println!("{} {}", ((buckets.left).len() as i32), ((buckets.right).len() as i32));
    let (__zr_group_16, __zr_group_17) = orderedReturn();
    (_, second) = (__zr_group_16, __zr_group_17);
    println!("{}", second);
    let __zr_group_18: String = String::from("value");
    defaultEdit(&mut (vec![1]), &mut (String::from("a")));
    optionalEdit(&mut (None));
}
