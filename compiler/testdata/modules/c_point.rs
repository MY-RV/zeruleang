#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let mut p: crate::c_points::point = crate::c_points::point { x: 2, y: 3 };
    {
        let q: crate::c_points::point = <crate::c_points::point as ::std::convert::From<_>>::from(::cbridge::call0(::cbridge::Record0::from(&p), 4));
        println!("{}", q.x);
        println!("{}", p.x);
        ::cbridge::call1((::zrrt::pointer::Ptr::__zr_addr(&raw mut p)).__zr_raw().cast(), 5);
        println!("{}", p.x);
        println!("{}", !(::std::ptr::NonNull::new((::cbridge::call2(::std::ptr::null_mut())).cast::<crate::c_points::point>()).map(|p| ::zrrt::pointer::Ptr::__zr_addr(p.as_ptr()))).is_some());
    };
}

mod c_points {

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct point {
        pub x: i32,
        pub y: i32,
    }
    impl ::std::convert::From<&point> for ::cbridge::Record0 {
        fn from(v: &point) -> Self { Self { f0: v.x, f1: v.y } }
    }
    impl ::std::convert::From<::cbridge::Record0> for point {
        fn from(v: ::cbridge::Record0) -> Self { Self { x: v.f0, y: v.f1 } }
    }
}
