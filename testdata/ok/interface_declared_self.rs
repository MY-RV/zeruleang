#![forbid(unsafe_code)]
// Generado por zer desde interface_declared_self.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

pub(crate) trait Source: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Source>;
    fn __zr_tmp_1(&self) -> &dyn Source;
    fn __zr_tmp_2(&mut self) -> &mut dyn Source;
    fn read<'zr>(&'zr self) -> ::std::result::Result<&'zr Self_, Self_>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Source> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Source for ::std::boxed::Box<dyn Source> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Source> { Source::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> &dyn Source { &**self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Source { &mut **self }
    fn read<'zr>(&'zr self) -> ::std::result::Result<&'zr Self_, Self_> { Source::read(&**self) }
}

#[derive(Clone, Copy)]
struct Self_ {
    value: i32,
}

#[derive(Clone, Copy)]
struct SourceImpl {
}

impl SourceImpl {
    fn read(&self) -> Self_ {
        return Self_ { value: 42 };
    }
}

impl Source for SourceImpl {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Source> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Source { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Source { self }
    fn read<'zr>(&'zr self) -> ::std::result::Result<&'zr Self_, Self_> { ::std::result::Result::Err(SourceImpl::read(self)) }
}

fn main() {
    let source: ::std::boxed::Box<dyn Source> = ::std::boxed::Box::new(SourceImpl {  });
    println!("{}", (match &(Source::read(::std::convert::AsRef::<dyn Source>::as_ref(&source))) { Ok(__zr_view_3) => *__zr_view_3, Err(__zr_owned_4) => __zr_owned_4 }).value);
}
