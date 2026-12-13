#![forbid(unsafe_code)]
// Generado por zer desde v0_batch14_interfaces.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

pub(crate) trait Valor: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Valor>;
    fn __zr_tmp_1(&self) -> &dyn Valor;
    fn __zr_tmp_2(&mut self) -> &mut dyn Valor;
    fn leer(&self) -> i32;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Valor> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Valor for ::std::boxed::Box<dyn Valor> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Valor> { Valor::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> &dyn Valor { &**self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Valor { &mut **self }
    fn leer(&self) -> i32 { Valor::leer(&**self) }
}

#[derive(Clone, Copy)]
struct Numero {
    n: i32,
}

#[derive(Clone)]
struct Caja {
    campo: Numero,
}

impl Numero {
    fn leer(&self) -> i32 {
        return self.n;
    }
}

impl Valor for Numero {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Valor> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Valor { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Valor { self }
    fn leer(&self) -> i32 { Numero::leer(self) }
}

fn elegir<'zr, __zr_tmp_3: Valor + ?Sized, __zr_tmp_4: Valor + ?Sized>(a: &'zr __zr_tmp_3, b: &'zr __zr_tmp_4, primero: bool) -> &'zr dyn Valor {
    if primero {
        return (a).__zr_tmp_1();
    }
    return (b).__zr_tmp_1();
}

fn borrar<'zr>(n: &'zr Numero) -> &'zr dyn Valor {
    return (n).__zr_tmp_1();
}

fn extraer<'zr>(c: &'zr Caja) -> &'zr dyn Valor {
    return (&c.campo).__zr_tmp_1();
}

fn guardar(x: ::std::boxed::Box<dyn Valor>) {
    println!("{}", Valor::leer(::std::convert::AsRef::<dyn Valor>::as_ref(&x)));
}

fn mostrar<__zr_tmp_5: Valor + ?Sized>(x: &__zr_tmp_5) {
    println!("{}", Valor::leer(x));
}

fn identidad<'zr, __zr_tmp_6: Valor + ?Sized>(x: &'zr __zr_tmp_6) -> &'zr dyn Valor {
    return (x).__zr_tmp_1();
}

fn aplicar<'zr, __zr_tmp_7: Valor + ?Sized>(f: &impl for<'zr_cb> Fn(&'zr_cb dyn Valor) -> ::std::result::Result<&'zr_cb dyn Valor, ::std::boxed::Box<dyn Valor>>, x: &'zr __zr_tmp_7) -> ::std::result::Result<&'zr dyn Valor, ::std::boxed::Box<dyn Valor>> {
    return (f)((x).__zr_tmp_1());
}

fn main() {
    let a: Numero = Numero { n: 3 };
    let mut b: Numero = Numero { n: 7 };
    let vista = (elegir(&a, &b, false)).__zr_tmp_1();
    mostrar(vista);
    mostrar((match &(aplicar(&({ let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb dyn Valor) -> ::std::result::Result<&'zr_cb dyn Valor, ::std::boxed::Box<dyn Valor>>> = ::std::boxed::Box::new(|__zr_arg_8: &dyn Valor| ::std::result::Result::Ok((identidad)(__zr_arg_8))); __zr_callback }), vista)) { Ok(__zr_view_9) => *__zr_view_9, Err(__zr_owned_10) => __zr_owned_10.as_ref() }));
    let copia: ::std::boxed::Box<dyn Valor> = (elegir(&a, &(Numero { n: 9 }), false)).__zr_tmp_0();
    mostrar(::std::convert::AsRef::<dyn Valor>::as_ref(&copia));
    guardar((identidad(&b)).__zr_tmp_0());
    mostrar(borrar(&b));
    let caja: Caja = Caja { campo: Numero { n: 11 } };
    mostrar(extraer(&caja));
    let mut reasignada: ::std::result::Result<&'_ dyn Valor, ::std::boxed::Box<dyn Valor>> = ::std::result::Result::Err(::std::boxed::Box::new(Numero { n: 0 }));
    mostrar((match &(reasignada) { Ok(__zr_view_11) => *__zr_view_11, Err(__zr_owned_12) => __zr_owned_12.as_ref() }));
    reasignada = ::std::result::Result::Ok((elegir(&a, &b, true)).__zr_tmp_1());
    mostrar((match &(reasignada) { Ok(__zr_view_13) => *__zr_view_13, Err(__zr_owned_14) => __zr_owned_14.as_ref() }));
    b.n = 12;
    mostrar(&b);
}
