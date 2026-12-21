#![forbid(unsafe_code)]
// Generado por zer desde generic_interfaces.zr. No editar.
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

pub(crate) trait Fuente<T: ::std::clone::Clone + 'static>: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Fuente<T>>;
    fn __zr_tmp_1(&self) -> &dyn Fuente<T>;
    fn __zr_tmp_2(&mut self) -> &mut dyn Fuente<T>;
    fn siguiente<'zr>(&'zr mut self) -> ::std::result::Result<&'zr Option<T>, Option<T>>;
}
impl<T: ::std::clone::Clone + 'static> ::std::clone::Clone for ::std::boxed::Box<dyn Fuente<T>> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl<T: ::std::clone::Clone + 'static> Fuente<T> for ::std::boxed::Box<dyn Fuente<T>> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Fuente<T>> { Fuente::<T>::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> &dyn Fuente<T> { &**self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Fuente<T> { &mut **self }
    fn siguiente<'zr>(&'zr mut self) -> ::std::result::Result<&'zr Option<T>, Option<T>> { Fuente::<T>::siguiente(&mut **self) }
}

pub(crate) trait Destino<T: ::std::clone::Clone + 'static>: 'static {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Destino<T>>;
    fn __zr_tmp_4(&self) -> &dyn Destino<T>;
    fn __zr_tmp_5(&mut self) -> &mut dyn Destino<T>;
    fn poner(&mut self, valor: &T);
}
impl<T: ::std::clone::Clone + 'static> ::std::clone::Clone for ::std::boxed::Box<dyn Destino<T>> {
    fn clone(&self) -> Self { self.__zr_tmp_3() }
}
impl<T: ::std::clone::Clone + 'static> Destino<T> for ::std::boxed::Box<dyn Destino<T>> {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Destino<T>> { Destino::<T>::__zr_tmp_3(&**self) }
    fn __zr_tmp_4(&self) -> &dyn Destino<T> { &**self }
    fn __zr_tmp_5(&mut self) -> &mut dyn Destino<T> { &mut **self }
    fn poner(&mut self, valor: &T) { Destino::<T>::poner(&mut **self, valor) }
}

#[derive(Clone, Copy)]
struct Caja<T: ::std::clone::Clone + 'static> {
    valor: T,
}

#[derive(Clone, Copy)]
struct Contador {
    n: i32,
}

#[derive(Clone)]
struct Lector<T: ::std::clone::Clone + 'static> {
    fuente: ::std::boxed::Box<dyn Fuente<T>>,
}

impl<T: ::std::clone::Clone + 'static> Caja<T> {
    fn siguiente(&mut self) -> Option<T> {
        return Some((self.valor).clone());
    }
}

impl Contador {
    fn siguiente(&mut self) -> Option<i32> {
        self.n += 1;
        return Some(self.n);
    }

    fn poner(&mut self, valor: i32) {
        self.n = valor;
    }
}

impl<T: ::std::clone::Clone + 'static> Lector<T> {
    fn abrir<'zr>(&'zr mut self) -> &'zr mut ::std::boxed::Box<dyn Fuente<T>> {
        return &mut (self.fuente);
    }
}

impl Fuente<i32> for Contador {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Fuente<i32>> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Fuente<i32> { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Fuente<i32> { self }
    fn siguiente<'zr>(&'zr mut self) -> ::std::result::Result<&'zr Option<i32>, Option<i32>> { ::std::result::Result::Err(Contador::siguiente(self)) }
}

impl<T: ::std::clone::Clone + 'static> Fuente<T> for Caja<T> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Fuente<T>> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Fuente<T> { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Fuente<T> { self }
    fn siguiente<'zr>(&'zr mut self) -> ::std::result::Result<&'zr Option<T>, Option<T>> { ::std::result::Result::Err(<Caja<T>>::siguiente(self)) }
}

impl Destino<i32> for Contador {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Destino<i32>> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_4(&self) -> &dyn Destino<i32> { self }
    fn __zr_tmp_5(&mut self) -> &mut dyn Destino<i32> { self }
    fn poner(&mut self, valor: &i32) { Contador::poner(self, *valor) }
}

pub(crate) trait ZrExtensionTomar<T: ::std::clone::Clone + 'static> {
    fn tomar<'zr>(&'zr mut self) -> ::std::result::Result<&'zr Option<T>, Option<T>>;
}
impl<__zr_tmp_6: Fuente<T> + ?Sized, T: ::std::clone::Clone + 'static> ZrExtensionTomar<T> for __zr_tmp_6 {
    fn tomar<'zr>(&'zr mut self) -> ::std::result::Result<&'zr Option<T>, Option<T>> {
        return Fuente::<T>::siguiente(&mut *self);
    }
}

pub(crate) trait ZrExtensionEntero {
    fn entero(&mut self) -> i32;
}
impl<__zr_tmp_7: Fuente<i32> + ?Sized> ZrExtensionEntero for __zr_tmp_7 {
    fn entero(&mut self) -> i32 {
        return (match (match ZrExtensionTomar::tomar(&mut *self) { Ok(__zr_view_9) => (__zr_view_9).to_owned(), Err(__zr_owned_10) => __zr_owned_10 }) { Some(__zr_tmp_8) => __zr_tmp_8, None => 0 });
    }
}

fn obtener<'zr, T: ::std::clone::Clone + 'static, __zr_tmp_11: Fuente<T> + ?Sized>(f: &'zr mut __zr_tmp_11) -> ::std::result::Result<&'zr Option<T>, Option<T>> {
    return Fuente::<T>::siguiente(&mut *f);
}

fn leer<__zr_tmp_12: Fuente<i32> + ?Sized>(f: &mut __zr_tmp_12) -> i32 {
    let n = Fuente::<i32>::siguiente(&mut *f);
    if !((match &(n) { Ok(__zr_view_13) => *__zr_view_13, Err(__zr_owned_14) => __zr_owned_14 })).is_some() {
        return -1;
    }
    return ((match &(n) { Ok(__zr_view_15) => *__zr_view_15, Err(__zr_owned_16) => __zr_owned_16 })).unwrap();
}

fn sacar<F: ::std::clone::Clone + 'static + Fuente<i32>>(f: &mut F) -> i32 {
    let n = Fuente::<i32>::siguiente(f);
    if !((match &(n) { Ok(__zr_view_17) => *__zr_view_17, Err(__zr_owned_18) => __zr_owned_18 })).is_some() {
        return -1;
    }
    return ((match &(n) { Ok(__zr_view_19) => *__zr_view_19, Err(__zr_owned_20) => __zr_owned_20 })).unwrap();
}

fn poner<__zr_tmp_21: Destino<i32> + ?Sized>(d: &mut __zr_tmp_21, n: i32) {
    Destino::<i32>::poner(&mut *d, &(n));
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut c: Contador = Contador { n: 0 };
    poner(&mut c, 4);
    println!("{}", leer(&mut c));
    println!("{}", sacar::<Contador>(&mut (c)));
    let mut caja: Caja<i32> = Caja::<i32> { valor: 7 };
    println!("{}", sacar::<Caja<i32>>(&mut (caja)));
    let dato = obtener::<i32, _>(&mut caja);
    if ((match &(dato) { Ok(__zr_view_22) => *__zr_view_22, Err(__zr_owned_23) => __zr_owned_23 })).is_some() {
        println!("{}", ((match &(dato) { Ok(__zr_view_24) => *__zr_view_24, Err(__zr_owned_25) => __zr_owned_25 })).unwrap());
    }
    let mut l: Lector<i32> = Lector::<i32> { fuente: ::std::boxed::Box::new(caja) };
    println!("{}", leer(::std::convert::AsMut::<dyn Fuente<i32>>::as_mut(&mut (l.fuente))));
    let mut prestada = l.abrir();
    println!("{}", (match (match Fuente::<i32>::siguiente(::std::convert::AsMut::<dyn Fuente<i32>>::as_mut(&mut (prestada))) { Ok(__zr_view_27) => (__zr_view_27).to_owned(), Err(__zr_owned_28) => __zr_owned_28 }) { Some(__zr_tmp_26) => __zr_tmp_26, None => 0 }));
    let mut fs: Vec<::std::boxed::Box<dyn Fuente<i32>>> = vec![::std::boxed::Box::new(c), ::std::boxed::Box::new(Caja::<i32> { valor: 9 })];
    println!("{}", leer(::std::convert::AsMut::<dyn Fuente<i32>>::as_mut(&mut ((fs)[(0) as usize]))));
    println!("{}", leer(::std::convert::AsMut::<dyn Fuente<i32>>::as_mut(&mut ((fs)[(1) as usize]))));
    println!("{}", ZrExtensionEntero::entero(::std::convert::AsMut::<dyn Fuente<i32>>::as_mut(&mut ((fs)[(1) as usize]))));
    let mut otra: Caja<i32> = Caja::<i32> { valor: 10 };
    println!("{}", (match (match ZrExtensionTomar::tomar(&mut (otra)) { Ok(__zr_view_30) => (__zr_view_30).to_owned(), Err(__zr_owned_31) => __zr_owned_31 }) { Some(__zr_tmp_29) => __zr_tmp_29, None => 0 }));
    let mut t: ::std::boxed::Box<dyn Fuente<String>> = ::std::boxed::Box::new(Caja::<String> { valor: String::from("texto") });
    let s = Fuente::<String>::siguiente(::std::convert::AsMut::<dyn Fuente<String>>::as_mut(&mut (t)));
    if ((match &(s) { Ok(__zr_view_32) => *__zr_view_32, Err(__zr_owned_33) => __zr_owned_33 })).is_some() {
        println!("{}", ((match &(s) { Ok(__zr_view_34) => *__zr_view_34, Err(__zr_owned_35) => __zr_owned_35 })).as_deref().unwrap());
    }
}
