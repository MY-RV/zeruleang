#![forbid(unsafe_code)]
// Generado por zer desde exits_optional_substructs.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

mod zr_rt {
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum __zr_union_1 {
    Case0(Circle),
    Case1(Rect),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum __zr_union_2 {
    Case0,
    Case1,
}
impl ::std::fmt::Display for __zr_union_2 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Case0 => write!(f, "{}", "casa"),
            Self::Case1 => write!(f, "{}", "oficina"),
        }
    }
}

#[derive(Clone, Copy)]
struct Circle {
    radius: i32,
}

#[derive(Clone, Copy)]
struct Rect {
    width: i32,
}

#[derive(Clone)]
struct Usuario {
    direccion: Usuario_direccion,
    shape: __zr_union_1,
}

#[derive(Clone)]
struct Usuario_direccion {
    calle: String,
    tipo: __zr_union_2,
    geo: Usuario_direccion_geo,
}

#[derive(Clone, Copy)]
struct Usuario_direccion_geo {
    numero: i32,
}

#[derive(Clone)]
struct Wrap<T: ::std::clone::Clone + 'static> {
    data: Wrap_data<T>,
}

#[derive(Clone, Copy)]
struct Wrap_data<T: ::std::clone::Clone + 'static> {
    value: T,
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let empty: Option<Usuario> = None;
    println!("{}", (((empty).as_ref().map(|__zr_tmp_1| (__zr_tmp_1.direccion).clone())).as_ref().map(|__zr_tmp_0| (__zr_tmp_0.calle).clone())).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", ((((empty).as_ref().map(|__zr_tmp_4| (__zr_tmp_4.direccion).clone())).as_ref().map(|__zr_tmp_3| (__zr_tmp_3.geo).clone())).as_ref().map(|__zr_tmp_2| __zr_tmp_2.numero)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let user: Option<Usuario> = Some(Usuario { direccion: Usuario_direccion { calle: String::from("Luna"), tipo: __zr_union_2::Case0, geo: Usuario_direccion_geo { numero: 4 } }, shape: __zr_union_1::Case0(Circle { radius: 5 }) });
    let street: Option<String> = ((user).as_ref().map(|__zr_tmp_6| (__zr_tmp_6.direccion).clone())).as_ref().map(|__zr_tmp_5| (__zr_tmp_5.calle).clone());
    println!("{}", (street).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", ((((user).as_ref().map(|__zr_tmp_9| (__zr_tmp_9.direccion).clone())).as_ref().map(|__zr_tmp_8| (__zr_tmp_8.geo).clone())).as_ref().map(|__zr_tmp_7| __zr_tmp_7.numero)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let kind: Option<__zr_union_2> = ((user).as_ref().map(|__zr_tmp_11| (__zr_tmp_11.direccion).clone())).as_ref().map(|__zr_tmp_10| __zr_tmp_10.tipo);
    if (kind).is_some() {
        '__zr_blk_12: {
            match &((kind).unwrap()) {
                __zr_union_2::Case0 => {
                    println!("casa");
                    break '__zr_blk_12;
                },
                __zr_union_2::Case1 => {
                    println!("oficina");
                },
            }
        }
    }
    let shape: Option<__zr_union_1> = (user).as_ref().map(|__zr_tmp_13| __zr_tmp_13.shape);
    if (shape).is_some() {
        let size: i32 = ('__zr_blk_14: {
    match &((shape).unwrap()) {
        __zr_union_1::Case0(shape) => {
            break '__zr_blk_14 shape.radius;
        },
        __zr_union_1::Case1(shape) => {
            break '__zr_blk_14 shape.width;
        },
    }
});
        println!("{}", size);
    }
    if (user).is_some() {
        println!("{}", (((user).as_ref().map(|__zr_tmp_16| (__zr_tmp_16.direccion).clone())).as_ref().map(|__zr_tmp_15| (__zr_tmp_15.calle).clone())).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        println!("{}", (user).as_ref().unwrap().direccion.calle);
    }
    let r#box: Option<Wrap<String>> = Some(Wrap::<String> { data: Wrap_data::<String> { value: String::from("sub genérico") } });
    println!("{}", (((r#box).as_ref().map(|__zr_tmp_18| (__zr_tmp_18.data).clone())).as_ref().map(|__zr_tmp_17| (__zr_tmp_17.value).clone())).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
