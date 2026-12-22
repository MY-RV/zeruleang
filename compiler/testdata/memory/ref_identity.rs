#![forbid(unsafe_code)]
// Generado por zer desde ref_identity.zr. No editar.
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
struct Dato {
    n: i32,
}

fn marcar<'zr>(r: &'zr ::zrrt::refs::Ref<Dato>, lado: &str) -> &'zr ::zrrt::refs::Ref<Dato> {
    println!("{}", lado);
    return r;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r: ::zrrt::refs::Ref<Dato> = ::zrrt::refs::Ref::__zr_new(Dato { n: 1 });
    let alias: ::zrrt::refs::Ref<Dato> = <::zrrt::refs::Ref<Dato> as ::std::clone::Clone>::clone(&(r));
    let otro: ::zrrt::refs::Ref<Dato> = ::zrrt::refs::Ref::__zr_new(Dato { n: 1 });
    let vista: ::zrrt::refs::VRef<Dato> = r.__zr_view();
    let hielo: ::zrrt::refs::IRef<Dato> = ::zrrt::refs::IRef::__zr_new(Dato { n: 1 });
    let vistaFria: ::zrrt::refs::VRef<Dato> = hielo.__zr_view();
    println!("{} {} {} {}", ((r).__zr_read()).__zr_same_box((r).__zr_read()), ::std::ptr::eq(::std::ptr::from_ref(&(r)).cast::<()>(), ::std::ptr::from_ref(&(r)).cast::<()>()), ((r).__zr_read()).__zr_same_box((alias).__zr_read()), ::std::ptr::eq(::std::ptr::from_ref(&(r)).cast::<()>(), ::std::ptr::from_ref(&(alias)).cast::<()>()));
    println!("{} {} {}", ((r).__zr_read()).__zr_same_box((otro).__zr_read()), !(((r).__zr_read()).__zr_same_box((otro).__zr_read())), ::std::ptr::eq(::std::ptr::from_ref(&(r)).cast::<()>(), ::std::ptr::from_ref(&(otro)).cast::<()>()));
    println!("{} {} {} {}", ((r).__zr_read()).__zr_same_box((vista).__zr_read()), ((vista).__zr_read()).__zr_same_box((r).__zr_read()), ((hielo).__zr_read()).__zr_same_box((vistaFria).__zr_read()), ((vistaFria).__zr_read()).__zr_same_box((hielo).__zr_read()));
    println!("{} {} {}", ((r).__zr_read()).__zr_same_box((hielo).__zr_read()), ((hielo).__zr_read()).__zr_same_box((r).__zr_read()), ((vista).__zr_read()).__zr_same_box((vistaFria).__zr_read()));
    println!("{} {} {}", (&((*(r).__zr_read()))).__zr_same_box(&((*(vista).__zr_read()))), (&((*(r).__zr_read()))).__zr_same_box(((*(r).__zr_write())).__zr_read()), !((((*(r).__zr_write())).__zr_read()).__zr_same_box(&((*(hielo).__zr_read())))));
    println!("{} {} {}", ::std::ptr::eq(::std::ptr::from_ref(&((*(r).__zr_read()))).cast::<()>(), ::std::ptr::from_ref(&((*(r).__zr_read()))).cast::<()>()), ::std::ptr::eq(::std::ptr::from_ref(&((*(r).__zr_read()))).cast::<()>(), ::std::ptr::from_ref(&((*(alias).__zr_read()))).cast::<()>()), ::std::ptr::eq(::std::ptr::from_ref(&((*(r).__zr_write()))).cast::<()>(), ::std::ptr::from_ref(&((*(alias).__zr_write()))).cast::<()>()));
    '__zr_acquire_0: {
        let __zr_port_2 = &(r);
        let __zr_port_2 = __zr_port_2.__zr_write();
        let __zr_permit_3 = match __zr_port_2.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 };
        let __zr_locked_1 = &mut *__zr_permit_3.__zr_get_mut();
        let __zr_permit_3_body = __zr_permit_3.__zr_body();
        {
            (*__zr_locked_1).n += 1;
            println!("{} {} {}", ((r).__zr_read()).__zr_same_box((alias).__zr_read()), ::std::ptr::eq(::std::ptr::from_ref(&(r)).cast::<()>(), ::std::ptr::from_ref(&(alias)).cast::<()>()), (((*(alias).__zr_write())).__zr_read()).__zr_same_box(&((*(vista).__zr_read()))));
        }
    };
    println!("{}", ((marcar(&r, "izquierda ==")).__zr_read()).__zr_same_box((marcar(&alias, "derecha ==")).__zr_read()));
    let izquierda = marcar(&r, "izquierda ===");
    let derecha = marcar(&r, "derecha ===");
    println!("{}", ::std::ptr::eq(::std::ptr::from_ref(&*(izquierda)).cast::<()>(), ::std::ptr::from_ref(&*(derecha)).cast::<()>()));
}
