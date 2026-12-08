// Generado por zer desde groups_blocks.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn stamp(label: &str, n: i32) -> i32 {
    println!("{}", label);
    return n;
}

fn r#use(__zr_group_1: i32, __zr_group_2: &Option<String>) {
    println!("{} {}", __zr_group_1, (__zr_group_2).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

fn forward(__zr_group_3: i32, __zr_group_4: &Option<String>) {
    r#use(__zr_group_3, __zr_group_4);
}

fn two(__zr_group_5: i32, separator: &str, __zr_group_6: i32) -> i32 {
    println!("{}", separator);
    return __zr_group_5 + __zr_group_6;
}

fn single() -> (String,) {
    return (String::from("one"),);
}

fn pair() -> (String, i32) {
    return (String::from("pair"), 9);
}

fn fromReturn() -> i32 {
    return '__zr_block_9: {
        let n: i32 = 3;
        break '__zr_block_9 n + 1;
    };
}

fn groupBlock() -> (i32,) {
    return '__zr_block_10: {
        let n: i32 = 6;
        break '__zr_block_10 (n,);
    };
}

fn edit(__zr_group_7: &mut Vec<i32>) {
    { let __zr_array_1 = 8; (__zr_group_7).push(__zr_array_1); };
}

fn forwardEdit(__zr_group_8: &mut Vec<i32>) {
    edit(&mut *__zr_group_8);
}

fn main() {
    let __zr_group_11: i32 = stamp("local", 7);
    r#use(__zr_group_11, &None);
    r#use(__zr_group_11, &None);
    r#use(stamp("default", 3), &None);
    forward(2, &Some(("hello").to_string()));
    r#use(4, &None);
    println!("{}", two(2, "two", 5));
    let (only,) = single();
    println!("{}", only);
    let (first, second) = pair();
    println!("{} {}", first, second);
    let mut value: i32 = '__zr_block_12: {
        for i in 0..3 {
            if i == 1 {
                break '__zr_block_12 i + 10;
            }
        }
        break '__zr_block_12 -1;
    };
    value = '__zr_block_13: {
        if value > 0 {
            break '__zr_block_13 value + 1;
        }
        break '__zr_block_13 0;
    };
    println!("{}", value);
    println!("{}", fromReturn());
    let (answer,) = groupBlock();
    println!("{}", answer);
    let mut xs: Vec<i32> = vec![1];
    forwardEdit(&mut xs);
    println!("{}", ((xs).len() as i32));
}
