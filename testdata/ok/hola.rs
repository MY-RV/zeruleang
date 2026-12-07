// Generado por zer desde hola.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn saludo(nombre: &str) -> String {
    return format!("hola, {}", nombre);
}

fn fib(n: i64) -> i64 {
    if n < 2i64 {
        return n;
    }
    return fib(n - 1i64) + fib(n - 2i64);
}

fn clasifica(n: i32) -> String {
    if n < 0 {
        return String::from("negativo");
    } else if n == 0 {
        return String::from("cero");
    }
    return if n % 2 == 0 { String::from("par") } else { String::from("impar") };
}

fn main() {
    println!("{}", saludo("zerulean"));
    let mut total: i32 = 0;
    for i in 1..=10 {
        total += i;
    }
    println!("suma 1..=10 = {}", total);
    'fuera: for i in 0..5 {
        for j in 0..5 {
            if j > i {
                continue 'fuera;
            }
            if i == 4 {
                break 'fuera;
            }
            print!("{}{} ", i, j);
        }
    }
    println!();
    println!("fib(30) = {}", fib(30i64));
    for n in -1..3 {
        println!("{} es {}", n, clasifica(n));
    }
    let nombre: String = String::from("Minor");
    let copia: String = nombre.clone();
    let movido: String = nombre;
    println!("{} / {}", copia, movido);
    let x: f64 = 2.5;
    eprintln!("esto va a stderr: {}", x * 2.0);
}
