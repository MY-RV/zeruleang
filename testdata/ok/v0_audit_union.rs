#![forbid(unsafe_code)]
// Generado por zer desde v0_audit_union.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
pub(crate) enum __zr_union_1 {
    Case0((i32, bool)),
    Case1(A),
    Case2(B),
    Case3(Sitio_acceso),
    Case4(Option<i32>),
    Case5,
}

#[derive(Clone)]
pub(crate) enum __zr_union_2 {
    Case0(CajaGenerica<i32>),
    Case1(Vec<i32>),
}

#[derive(Clone, Copy)]
struct A {
    dato: i32,
}

#[derive(Clone)]
struct B {
    dato: String,
}

#[derive(Clone, Copy)]
struct CajaGenerica<T: ::std::clone::Clone + 'static> {
    valor: T,
}

#[derive(Clone)]
struct Sitio {
    acceso: Sitio_acceso,
}

#[derive(Clone, Copy)]
struct Sitio_acceso {
    puerta: i32,
}

#[derive(Clone)]
struct Caja {
    valor: __zr_union_1,
}

fn extra(x: &__zr_union_2) -> usize {
    return ('__zr_blk_0: {
    match x {
        __zr_union_2::Case0(x) => {
            break '__zr_blk_0 1usize;
        },
        __zr_union_2::Case1(x) => {
            break '__zr_blk_0 ((x).len());
        },
    }
});
}

fn ver(c: &Caja) -> i32 {
    return ('__zr_blk_1: {
    match &(c.valor) {
        __zr_union_1::Case1(__zr_case_12) => {
            break '__zr_blk_1 __zr_case_12.dato;
        },
        __zr_union_1::Case2(_) | __zr_union_1::Case5 => {
            break '__zr_blk_1 1;
        },
        __zr_union_1::Case3(__zr_case_15) => {
            break '__zr_blk_1 __zr_case_15.puerta;
        },
        __zr_union_1::Case4(__zr_case_17) => {
            break '__zr_blk_1 (match (*__zr_case_17).clone() { Some(__zr_tmp_2) => __zr_tmp_2, None => 0 });
        },
        __zr_union_1::Case0(__zr_case_19) => {
            break '__zr_blk_1 __zr_case_19.0;
        },
    }
});
}

fn grupo(v: &__zr_union_1) -> i32 {
    return ('__zr_blk_3: {
    match v {
        __zr_union_1::Case1(_) | __zr_union_1::Case2(_) => {
            break '__zr_blk_3 1;
        },
        _ => {
            break '__zr_blk_3 0;
        },
    }
});
}

fn main() {
    println!("{}", ver(&(Caja { valor: __zr_union_1::Case1(A { dato: 2 }) })));
    println!("{}", ver(&(Caja { valor: __zr_union_1::Case3(Sitio_acceso { puerta: 3 }) })));
    let n: Option<i32> = Some(4);
    println!("{}", ver(&(Caja { valor: __zr_union_1::Case4(n) })));
    let par: (i32, bool) = (5, true);
    println!("{}", ver(&(Caja { valor: __zr_union_1::Case0(par) })));
    println!("{}", grupo(&(__zr_union_1::Case2(B { dato: String::from("b") }))));
    let mut c: Caja = Caja { valor: __zr_union_1::Case2(B { dato: String::from("cambio") }) };
    match &(c.valor) {
        __zr_union_1::Case2(__zr_case_27) => {
            println!("{}", __zr_case_27.dato);
            c.valor = __zr_union_1::Case5;
            println!("{}", grupo(&c.valor));
        },
        _ => {
        },
    }
    println!("{}", extra(&(__zr_union_2::Case0(CajaGenerica::<i32> { valor: 3 }))));
    println!("{}", extra(&(__zr_union_2::Case1((&(vec![1, 2])).to_vec()))));
}
