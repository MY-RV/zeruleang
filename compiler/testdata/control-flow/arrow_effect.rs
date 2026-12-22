#![forbid(unsafe_code)]
// Generado por zer desde arrow_effect.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn registrar(n: i32) -> i32 {
    println!("{}", n);
    return 99;
}

fn elegir(n: i32) -> i32 {
    if n == 0 {
        registrar(0);
    } else if n == 1 {
        let _ = "otro tipo";
    } else {
        registrar(2);
    }
    if n == 1 {
        return 10;
    }
    return 20;
}

fn etiquetas(b: bool) -> i32 {
    {
        '__zr_blk_0: {
            if b {
                return 11;
            } else {
                registrar(12);
            }
        }
    };
    'bucle: for n in (&(vec![13])).iter() {
        return (*n);
    }
    return 14;
}

fn main() {
    println!("{}", elegir(0));
    println!("{}", elegir(1));
    println!("{}", elegir(2));
    let bloque: i32 = {
        '__zr_blk_1: {
            for x in (&(vec![3, 4])).iter() {
                registrar((*x));
            }
            break '__zr_blk_1 5;
        }
    };
    println!("{}", bloque);
    for x in (&(vec![6, 7])).iter() {
        if (*x) > 0 {
            registrar((*x));
        }
    }
    if bloque > 0 {
        for n in (&(vec![8, 9])).iter() {
            registrar((*n));
        }
    }
    println!("{}", etiquetas(bloque > 0));
    println!("{}", etiquetas(bloque < 0));
    if bloque > 0 {
        registrar(15);
    } else {
        let _ = "otro tipo";
    }
    for n in (&(vec![16, 17])).iter() {
        registrar((*n));
    }
    let texto: String = String::from("fin");
    if bloque > 0 {
        let _ = texto;
    } else {
        let _ = None::<()>;
    }
    println!("{}", texto);
}
