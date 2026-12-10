#![forbid(unsafe_code)]
// Generado por zer desde v0_s07_ref_identity.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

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
    // Each leaf owns its value behind a mutex. Aggregate guards move the values
    // out while all descendant mutexes are held, then restore them before unlocking.
    pub(crate) trait SharedValue: Sized { type Storage: Storage<Value = Self>; }
    pub(crate) trait Storage: Sized {
        type Value;
        type Held<'a>: Held<Value = Self::Value> where Self: 'a;
        fn new(value: Self::Value) -> Self;
        fn into_value(self) -> Self::Value;
        fn lock(&self, name: &'static str) -> Self::Held<'_>;
    }
    pub(crate) trait Held {
        type Value;
        fn take(&mut self) -> Self::Value;
        fn put(&mut self, value: Self::Value);
    }
    pub(crate) struct Shared<T: SharedValue> { pub(crate) inner: ::std::sync::Arc<SharedInner<T>> }
    pub(crate) struct SharedInner<T: SharedValue> { storage: Option<T::Storage> }
    impl<T: SharedValue> ::std::ops::Deref for SharedInner<T> {
        type Target = T::Storage;
        fn deref(&self) -> &Self::Target { self.storage.as_ref().unwrap() }
    }
    impl<T: SharedValue> Drop for SharedInner<T> {
        fn drop(&mut self) { drop(self.storage.take().unwrap().into_value()); }
    }
    impl<T: SharedValue> Clone for Shared<T> { fn clone(&self) -> Self { Self { inner: self.inner.clone() } } }
    impl<T: SharedValue> Shared<T> {
        pub(crate) fn new(value: T) -> Self { Self { inner: ::std::sync::Arc::new(SharedInner { storage: Some(T::Storage::new(value)) }) } }
    }
    pub(crate) struct Leaf<T> { value: ::std::sync::Mutex<Option<T>>, #[cfg(debug_assertions)] id: usize }
    pub(crate) struct PieceGuard<'a, T> { held: ::std::sync::MutexGuard<'a, Option<T>>, #[cfg(debug_assertions)] id: usize }
    impl<T> Storage for Leaf<T> {
        type Value = T;
        type Held<'a> = PieceGuard<'a, T> where T: 'a;
        fn new(value: T) -> Self { Self { value: ::std::sync::Mutex::new(Some(value)), #[cfg(debug_assertions)] id: NEXT_PIECE.fetch_add(1, ::std::sync::atomic::Ordering::Relaxed) } }
        fn into_value(self) -> T { self.value.into_inner().unwrap_or_else(|e| e.into_inner()).unwrap() }
        fn lock(&self, name: &'static str) -> Self::Held<'_> {
            #[cfg(debug_assertions)] before_piece(self.id, name);
            let held = self.value.lock().unwrap_or_else(|e| e.into_inner());
            #[cfg(debug_assertions)] acquired_piece(self.id, name);
            PieceGuard { held, #[cfg(debug_assertions)] id: self.id }
        }
    }
    impl<T> Held for PieceGuard<'_, T> {
        type Value = T;
        fn take(&mut self) -> T { self.held.take().unwrap() }
        fn put(&mut self, value: T) { *self.held = Some(value); }
    }
    pub(crate) struct SharedGuard<H: Held> { value: Option<H::Value>, held: H }
    impl<H: Held> SharedGuard<H> {
        pub(crate) fn new(mut held: H) -> Self { let value = Some(held.take()); Self { value, held } }
    }
    impl<H: Held> ::std::ops::Deref for SharedGuard<H> {
        type Target = H::Value;
        fn deref(&self) -> &Self::Target { self.value.as_ref().unwrap() }
    }
    impl<H: Held> ::std::ops::DerefMut for SharedGuard<H> {
        fn deref_mut(&mut self) -> &mut Self::Target { self.value.as_mut().unwrap() }
    }
    impl<H: Held> Drop for SharedGuard<H> {
        fn drop(&mut self) { self.held.put(self.value.take().unwrap()); }
    }
    #[cfg(debug_assertions)]
    impl<T> Drop for PieceGuard<'_, T> {
        fn drop(&mut self) { graph().lock().unwrap_or_else(|e| e.into_inner()).owners.remove(&self.id); }
    }
    macro_rules! shared_leaf { ($($t:ty),*) => { $(impl SharedValue for $t { type Storage = Leaf<Self>; })* }; }
    shared_leaf!((), bool, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64, char, ::std::string::String);
    impl<T> SharedValue for Vec<T> { type Storage = Leaf<Self>; }
    impl<T> SharedValue for Option<T> { type Storage = Leaf<Self>; }
    impl<T: ?Sized> SharedValue for Box<T> { type Storage = Leaf<Self>; }
    impl<T: ?Sized> SharedValue for ::std::rc::Rc<T> { type Storage = Leaf<Self>; }
    impl<T: ?Sized> SharedValue for ::std::sync::Arc<T> { type Storage = Leaf<Self>; }
    impl<T: SharedValue> SharedValue for Shared<T> { type Storage = Leaf<Self>; }
    #[cfg(debug_assertions)]
    static NEXT_PIECE: ::std::sync::atomic::AtomicUsize = ::std::sync::atomic::AtomicUsize::new(1);
    #[cfg(debug_assertions)]
    static NEXT_SHARED_TASK: ::std::sync::atomic::AtomicUsize = ::std::sync::atomic::AtomicUsize::new(1);
    #[cfg(debug_assertions)]
    ::std::thread_local! { static SHARED_TASK: ::std::cell::Cell<usize> = const { ::std::cell::Cell::new(0) }; }
    #[cfg(debug_assertions)]
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    struct SharedTaskId { task: usize, thread: ::std::thread::ThreadId }
    #[cfg(debug_assertions)]
    impl ::std::fmt::Display for SharedTaskId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { write!(f, "{} (hilo {:?})", self.task, self.thread) }
    }
    #[cfg(debug_assertions)]
    fn shared_task_id() -> SharedTaskId { SharedTaskId { task: SHARED_TASK.with(|id| id.get()), thread: ::std::thread::current().id() } }
    #[cfg(debug_assertions)]
    pub(super) struct SharedTask<F> { future: ::std::pin::Pin<Box<F>>, id: usize }
    #[cfg(debug_assertions)]
    pub(super) fn shared_task<F>(future: F) -> SharedTask<F> {
        SharedTask { future: Box::pin(future), id: NEXT_SHARED_TASK.fetch_add(1, ::std::sync::atomic::Ordering::Relaxed) }
    }
    #[cfg(not(debug_assertions))]
    pub(super) fn shared_task<F>(future: F) -> F { future }
    #[cfg(debug_assertions)]
    impl<F: ::std::future::Future> ::std::future::Future for SharedTask<F> {
        type Output = F::Output;
        fn poll(self: ::std::pin::Pin<&mut Self>, cx: &mut ::std::task::Context<'_>) -> ::std::task::Poll<Self::Output> {
            struct Restore(usize);
            impl Drop for Restore { fn drop(&mut self) { SHARED_TASK.with(|id| id.set(self.0)); } }
            let this = self.get_mut();
            let _restore = Restore(SHARED_TASK.with(|id| id.replace(this.id)));
            this.future.as_mut().poll(cx)
        }
    }
    #[cfg(debug_assertions)]
    #[derive(Default)]
    struct LockGraph {
        owners: ::std::collections::HashMap<usize, (SharedTaskId, &'static str)>,
        waits: ::std::collections::HashMap<SharedTaskId, (usize, &'static str)>,
    }
    #[cfg(debug_assertions)]
    fn graph() -> &'static ::std::sync::Mutex<LockGraph> {
        static GRAPH: ::std::sync::OnceLock<::std::sync::Mutex<LockGraph>> = ::std::sync::OnceLock::new();
        GRAPH.get_or_init(Default::default)
    }
    #[cfg(debug_assertions)]
    fn before_piece(id: usize, name: &'static str) {
        let me = shared_task_id();
        let mut g = graph().lock().unwrap_or_else(|e| e.into_inner());
        g.waits.insert(me, (id, name));
        let mut next = id;
        while let Some(&(owner, _)) = g.owners.get(&next) {
            if owner == me {
                let mut chain = format!("deadlock: tarea {} espera candado {} ({})", me, id, name);
                let mut lock = id;
                while let Some(&(task, held_name)) = g.owners.get(&lock) {
                    chain.push_str(&format!("; candado {} ({}) pertenece a tarea {}", lock, held_name, task));
                    if task == me { break; }
                    match g.waits.get(&task) {
                        Some(&(waiting, waiting_name)) => { lock = waiting; chain.push_str(&format!(" que espera candado {} ({})", lock, waiting_name)); }
                        None => break,
                    }
                }
                g.waits.remove(&me); drop(g); panic!("{}", chain);
            }
            match g.waits.get(&owner) { Some(&(lock, _)) => next = lock, None => break }
        }
    }
    #[cfg(debug_assertions)]
    fn acquired_piece(id: usize, name: &'static str) {
        let me = shared_task_id();
        let mut g = graph().lock().unwrap_or_else(|e| e.into_inner());
        g.waits.remove(&me);
        g.owners.insert(id, (me, name));
    }
}

#[derive(Clone, Copy)]
struct Value {
    n: i32,
}
pub(crate) struct __zr_pieces_0 {
    pub(crate) n: <i32 as crate::zr_rt::SharedValue>::Storage,
}
pub(crate) struct __zr_held_1<'a> {
    n: <<i32 as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::Held<'a>,
}
impl crate::zr_rt::SharedValue for Value { type Storage = __zr_pieces_0; }
impl crate::zr_rt::Storage for __zr_pieces_0 {
    type Value = Value;
    type Held<'a> = __zr_held_1<'a> where Self: 'a;
    fn new(mut value: Self::Value) -> Self {
        let Value { n } = value;
        Self {
            n: crate::zr_rt::Storage::new(n),
        }
    }
    fn into_value(self) -> Self::Value {
        Value { n: crate::zr_rt::Storage::into_value(self.n) }
    }
    fn lock(&self, name: &'static str) -> Self::Held<'_> {
        __zr_held_1 {
            n: crate::zr_rt::Storage::lock(&self.n, name),
        }
    }
}
impl<'a> crate::zr_rt::Held for __zr_held_1<'a> {
    type Value = Value;
    fn take(&mut self) -> Self::Value {
        Value { n: crate::zr_rt::Held::take(&mut self.n) }
    }
    fn put(&mut self, mut value: Self::Value) {
        let Value { n } = value;
        crate::zr_rt::Held::put(&mut self.n, n);
    }
}

#[derive(Clone)]
struct Envelope {
    item: Value,
}
pub(crate) struct __zr_pieces_4 {
    pub(crate) item: <Value as crate::zr_rt::SharedValue>::Storage,
}
pub(crate) struct __zr_held_5<'a> {
    item: <<Value as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::Held<'a>,
}
impl crate::zr_rt::SharedValue for Envelope { type Storage = __zr_pieces_4; }
impl crate::zr_rt::Storage for __zr_pieces_4 {
    type Value = Envelope;
    type Held<'a> = __zr_held_5<'a> where Self: 'a;
    fn new(mut value: Self::Value) -> Self {
        let Envelope { item } = value;
        Self {
            item: crate::zr_rt::Storage::new(item),
        }
    }
    fn into_value(self) -> Self::Value {
        Envelope { item: crate::zr_rt::Storage::into_value(self.item) }
    }
    fn lock(&self, name: &'static str) -> Self::Held<'_> {
        __zr_held_5 {
            item: crate::zr_rt::Storage::lock(&self.item, name),
        }
    }
}
impl<'a> crate::zr_rt::Held for __zr_held_5<'a> {
    type Value = Envelope;
    fn take(&mut self) -> Self::Value {
        Envelope { item: crate::zr_rt::Held::take(&mut self.item) }
    }
    fn put(&mut self, mut value: Self::Value) {
        let Envelope { item } = value;
        crate::zr_rt::Held::put(&mut self.item, item);
    }
}

#[derive(Clone, Copy)]
struct Unusual {
    n: i32,
}
pub(crate) struct __zr_pieces_8 {
    pub(crate) n: <i32 as crate::zr_rt::SharedValue>::Storage,
}
pub(crate) struct __zr_held_9<'a> {
    n: <<i32 as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::Held<'a>,
}
impl crate::zr_rt::SharedValue for Unusual { type Storage = __zr_pieces_8; }
impl crate::zr_rt::Storage for __zr_pieces_8 {
    type Value = Unusual;
    type Held<'a> = __zr_held_9<'a> where Self: 'a;
    fn new(mut value: Self::Value) -> Self {
        let Unusual { n } = value;
        Self {
            n: crate::zr_rt::Storage::new(n),
        }
    }
    fn into_value(self) -> Self::Value {
        Unusual { n: crate::zr_rt::Storage::into_value(self.n) }
    }
    fn lock(&self, name: &'static str) -> Self::Held<'_> {
        __zr_held_9 {
            n: crate::zr_rt::Storage::lock(&self.n, name),
        }
    }
}
impl<'a> crate::zr_rt::Held for __zr_held_9<'a> {
    type Value = Unusual;
    fn take(&mut self) -> Self::Value {
        Unusual { n: crate::zr_rt::Held::take(&mut self.n) }
    }
    fn put(&mut self, mut value: Self::Value) {
        let Unusual { n } = value;
        crate::zr_rt::Held::put(&mut self.n, n);
    }
}

impl Value {
    fn __zr_eq(&self, other: &Value) -> bool {
        return self.n == other.n;
    }
}

impl Unusual {
    fn __zr_eq2(&self, other: &Unusual) -> bool {
        return false;
    }
}

impl ::std::cmp::PartialEq for Value {
    fn eq(&self, other: &Self) -> bool { self.__zr_eq(other) }
}

impl ::std::cmp::PartialEq for Unusual {
    fn eq(&self, other: &Self) -> bool { self.__zr_eq2(other) }
}

fn keyOf(key: &crate::zr_rt::Shared<Value>, label: &str) -> crate::zr_rt::Shared<Value> {
    println!("{}", label);
    return (key).clone();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let a: crate::zr_rt::Shared<Value> = crate::zr_rt::Shared::new(Value { n: 1 });
    let alias: crate::zr_rt::Shared<Value> = (a).clone();
    let b: crate::zr_rt::Shared<Value> = crate::zr_rt::Shared::new(Value { n: 1 });
    let c: crate::zr_rt::Shared<Value> = crate::zr_rt::Shared::new(Value { n: 2 });
    println!("{} {} {}", ::std::sync::Arc::ptr_eq(&(a).inner, &(a).inner), ::std::sync::Arc::ptr_eq(&(a).inner, &(alias).inner), ::std::sync::Arc::ptr_eq(&(a).inner, &(b).inner));
    println!("{} {} {} {} {}", { let __zr_eq_key_12 = (a).clone(); let __zr_eq_key_13 = (a).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_12.inner, &__zr_eq_key_13.inner) { let __zr_eq_guard_14 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_12).inner), "__zr_eq_key_12")); let __zr_eq_view_15 = &((*__zr_eq_guard_14)); { let __zr_tmp_16 = &(*__zr_eq_view_15); let __zr_tmp_17 = &(*__zr_eq_view_15); __zr_tmp_16.__zr_eq(__zr_tmp_17) } } else { { let __zr_tmp_18 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_12).inner), "__zr_eq_key_12"))); let __zr_tmp_19 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_13).inner), "__zr_eq_key_13"))); __zr_tmp_18.__zr_eq(__zr_tmp_19) } } }, { let __zr_eq_key_20 = (a).clone(); let __zr_eq_key_21 = (alias).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_20.inner, &__zr_eq_key_21.inner) { let __zr_eq_guard_22 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_20).inner), "__zr_eq_key_20")); let __zr_eq_view_23 = &((*__zr_eq_guard_22)); { let __zr_tmp_24 = &(*__zr_eq_view_23); let __zr_tmp_25 = &(*__zr_eq_view_23); __zr_tmp_24.__zr_eq(__zr_tmp_25) } } else { { let __zr_tmp_26 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_20).inner), "__zr_eq_key_20"))); let __zr_tmp_27 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_21).inner), "__zr_eq_key_21"))); __zr_tmp_26.__zr_eq(__zr_tmp_27) } } }, { let __zr_eq_key_28 = (a).clone(); let __zr_eq_key_29 = (alias).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_28.inner, &__zr_eq_key_29.inner) { let __zr_eq_guard_30 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_28).inner), "__zr_eq_key_28")); let __zr_eq_view_31 = &((*__zr_eq_guard_30)); { let __zr_tmp_32 = &(*__zr_eq_view_31); let __zr_tmp_33 = &(*__zr_eq_view_31); !__zr_tmp_32.__zr_eq(__zr_tmp_33) } } else { { let __zr_tmp_34 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_28).inner), "__zr_eq_key_28"))); let __zr_tmp_35 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_29).inner), "__zr_eq_key_29"))); !__zr_tmp_34.__zr_eq(__zr_tmp_35) } } }, { let __zr_eq_key_36 = (a).clone(); let __zr_eq_key_37 = (b).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_36.inner, &__zr_eq_key_37.inner) { let __zr_eq_guard_38 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_36).inner), "__zr_eq_key_36")); let __zr_eq_view_39 = &((*__zr_eq_guard_38)); { let __zr_tmp_40 = &(*__zr_eq_view_39); let __zr_tmp_41 = &(*__zr_eq_view_39); __zr_tmp_40.__zr_eq(__zr_tmp_41) } } else { { let __zr_tmp_42 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_36).inner), "__zr_eq_key_36"))); let __zr_tmp_43 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_37).inner), "__zr_eq_key_37"))); __zr_tmp_42.__zr_eq(__zr_tmp_43) } } }, { let __zr_eq_key_44 = (a).clone(); let __zr_eq_key_45 = (c).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_44.inner, &__zr_eq_key_45.inner) { let __zr_eq_guard_46 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_44).inner), "__zr_eq_key_44")); let __zr_eq_view_47 = &((*__zr_eq_guard_46)); { let __zr_tmp_48 = &(*__zr_eq_view_47); let __zr_tmp_49 = &(*__zr_eq_view_47); !__zr_tmp_48.__zr_eq(__zr_tmp_49) } } else { { let __zr_tmp_50 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_44).inner), "__zr_eq_key_44"))); let __zr_tmp_51 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_45).inner), "__zr_eq_key_45"))); !__zr_tmp_50.__zr_eq(__zr_tmp_51) } } });
    {
        let __zr_key_53 = (a).clone();
        let mut __zr_lock_52 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_53).inner), "__zr_key_53"));
        let __zr_locked_54 = &mut *__zr_lock_52;
        {
            println!("{} {} {} {} {} {}", ::std::sync::Arc::ptr_eq(&(a).inner, &(alias).inner), { let __zr_eq_key_55 = (a).clone(); let __zr_eq_key_56 = (alias).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_55.inner, &__zr_eq_key_56.inner) { let __zr_eq_view_57 = &((*__zr_locked_54)); { let __zr_tmp_58 = &(*__zr_eq_view_57); let __zr_tmp_59 = &(*__zr_eq_view_57); __zr_tmp_58.__zr_eq(__zr_tmp_59) } } else { let __zr_eq_view_60 = &((*__zr_locked_54)); { let __zr_tmp_61 = &(*__zr_eq_view_60); let __zr_tmp_62 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_56).inner), "__zr_eq_key_56"))); __zr_tmp_61.__zr_eq(__zr_tmp_62) } } }, { let __zr_eq_key_63 = (alias).clone(); let __zr_eq_key_64 = (a).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_63.inner, &__zr_eq_key_64.inner) { let __zr_eq_view_65 = &((*__zr_locked_54)); { let __zr_tmp_66 = &(*__zr_eq_view_65); let __zr_tmp_67 = &(*__zr_eq_view_65); __zr_tmp_66.__zr_eq(__zr_tmp_67) } } else { let __zr_eq_view_68 = &((*__zr_locked_54)); { let __zr_tmp_69 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_63).inner), "__zr_eq_key_63"))); let __zr_tmp_70 = &(*__zr_eq_view_68); __zr_tmp_69.__zr_eq(__zr_tmp_70) } } }, { let __zr_eq_key_71 = (a).clone(); let __zr_eq_key_72 = (alias).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_71.inner, &__zr_eq_key_72.inner) { let __zr_eq_view_73 = &((*__zr_locked_54)); { let __zr_tmp_74 = &(*__zr_eq_view_73); let __zr_tmp_75 = &(*__zr_eq_view_73); !__zr_tmp_74.__zr_eq(__zr_tmp_75) } } else { let __zr_eq_view_76 = &((*__zr_locked_54)); { let __zr_tmp_77 = &(*__zr_eq_view_76); let __zr_tmp_78 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_72).inner), "__zr_eq_key_72"))); !__zr_tmp_77.__zr_eq(__zr_tmp_78) } } }, { let __zr_eq_key_79 = (a).clone(); let __zr_eq_key_80 = (b).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_79.inner, &__zr_eq_key_80.inner) { let __zr_eq_view_81 = &((*__zr_locked_54)); { let __zr_tmp_82 = &(*__zr_eq_view_81); let __zr_tmp_83 = &(*__zr_eq_view_81); __zr_tmp_82.__zr_eq(__zr_tmp_83) } } else { let __zr_eq_view_84 = &((*__zr_locked_54)); { let __zr_tmp_85 = &(*__zr_eq_view_84); let __zr_tmp_86 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_80).inner), "__zr_eq_key_80"))); __zr_tmp_85.__zr_eq(__zr_tmp_86) } } }, { let __zr_eq_key_87 = (b).clone(); let __zr_eq_key_88 = (a).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_87.inner, &__zr_eq_key_88.inner) { let __zr_eq_view_89 = &((*__zr_locked_54)); { let __zr_tmp_90 = &(*__zr_eq_view_89); let __zr_tmp_91 = &(*__zr_eq_view_89); __zr_tmp_90.__zr_eq(__zr_tmp_91) } } else { let __zr_eq_view_92 = &((*__zr_locked_54)); { let __zr_tmp_93 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_87).inner), "__zr_eq_key_87"))); let __zr_tmp_94 = &(*__zr_eq_view_92); __zr_tmp_93.__zr_eq(__zr_tmp_94) } } });
        }
    };
    let outer: crate::zr_rt::Shared<Envelope> = crate::zr_rt::Shared::new(Envelope { item: Value { n: 3 } });
    let outerAlias: crate::zr_rt::Shared<Envelope> = (outer).clone();
    println!("{} {}", { let __zr_eq_key_95 = (outer).clone(); let __zr_eq_key_96 = (outerAlias).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_95.inner, &__zr_eq_key_96.inner) { let __zr_eq_guard_97 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_95).inner).item, "__zr_eq_key_95.item")); let __zr_eq_view_98 = &((*__zr_eq_guard_97)); { let __zr_tmp_99 = &(*__zr_eq_view_98); let __zr_tmp_100 = &(*__zr_eq_view_98); __zr_tmp_99.__zr_eq(__zr_tmp_100) } } else { { let __zr_tmp_101 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_95).inner).item, "__zr_eq_key_95.item"))); let __zr_tmp_102 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_96).inner).item, "__zr_eq_key_96.item"))); __zr_tmp_101.__zr_eq(__zr_tmp_102) } } }, { let __zr_eq_key_103 = (outer).clone(); let __zr_eq_key_104 = (outer).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_103.inner, &__zr_eq_key_104.inner) { let __zr_eq_guard_105 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_103).inner).item, "__zr_eq_key_103.item")); let __zr_eq_view_106 = &((*__zr_eq_guard_105)); { let __zr_tmp_107 = &(*__zr_eq_view_106); let __zr_tmp_108 = &(*__zr_eq_view_106); __zr_tmp_107.__zr_eq(__zr_tmp_108) } } else { { let __zr_tmp_109 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_103).inner).item, "__zr_eq_key_103.item"))); let __zr_tmp_110 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_104).inner).item, "__zr_eq_key_104.item"))); __zr_tmp_109.__zr_eq(__zr_tmp_110) } } });
    {
        let __zr_key_112 = (outer).clone();
        let mut __zr_lock_111 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_112).inner).item, "__zr_key_112.item"));
        let __zr_locked_113 = &mut *__zr_lock_111;
        {
            println!("{} {}", { let __zr_eq_key_114 = (outer).clone(); let __zr_eq_key_115 = (outerAlias).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_114.inner, &__zr_eq_key_115.inner) { let __zr_eq_view_116 = &((*__zr_locked_113)); { let __zr_tmp_117 = &(*__zr_eq_view_116); let __zr_tmp_118 = &(*__zr_eq_view_116); __zr_tmp_117.__zr_eq(__zr_tmp_118) } } else { let __zr_eq_view_119 = &((*__zr_locked_113)); { let __zr_tmp_120 = &(*__zr_eq_view_119); let __zr_tmp_121 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_115).inner).item, "__zr_eq_key_115.item"))); __zr_tmp_120.__zr_eq(__zr_tmp_121) } } }, { let __zr_eq_key_122 = (outerAlias).clone(); let __zr_eq_key_123 = (outer).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_122.inner, &__zr_eq_key_123.inner) { let __zr_eq_view_124 = &((*__zr_locked_113)); { let __zr_tmp_125 = &(*__zr_eq_view_124); let __zr_tmp_126 = &(*__zr_eq_view_124); __zr_tmp_125.__zr_eq(__zr_tmp_126) } } else { let __zr_eq_view_127 = &((*__zr_locked_113)); { let __zr_tmp_128 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_122).inner).item, "__zr_eq_key_122.item"))); let __zr_tmp_129 = &(*__zr_eq_view_127); __zr_tmp_128.__zr_eq(__zr_tmp_129) } } });
        }
    };
    {
        let __zr_key_131 = (outer).clone();
        let mut __zr_lock_130 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_131).inner), "__zr_key_131"));
        let __zr_locked_132 = &mut *__zr_lock_130;
        {
            println!("{} {}", { let __zr_eq_key_133 = (outer).clone(); let __zr_eq_key_134 = (outerAlias).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_133.inner, &__zr_eq_key_134.inner) { let __zr_eq_view_135 = &((*__zr_locked_132).item); { let __zr_tmp_136 = &(*__zr_eq_view_135); let __zr_tmp_137 = &(*__zr_eq_view_135); __zr_tmp_136.__zr_eq(__zr_tmp_137) } } else { let __zr_eq_view_138 = &((*__zr_locked_132).item); { let __zr_tmp_139 = &(*__zr_eq_view_138); let __zr_tmp_140 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_134).inner).item, "__zr_eq_key_134.item"))); __zr_tmp_139.__zr_eq(__zr_tmp_140) } } }, { let __zr_eq_key_141 = (outerAlias).clone(); let __zr_eq_key_142 = (outer).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_141.inner, &__zr_eq_key_142.inner) { let __zr_eq_view_143 = &((*__zr_locked_132).item); { let __zr_tmp_144 = &(*__zr_eq_view_143); let __zr_tmp_145 = &(*__zr_eq_view_143); __zr_tmp_144.__zr_eq(__zr_tmp_145) } } else { let __zr_eq_view_146 = &((*__zr_locked_132).item); { let __zr_tmp_147 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_141).inner).item, "__zr_eq_key_141.item"))); let __zr_tmp_148 = &(*__zr_eq_view_146); __zr_tmp_147.__zr_eq(__zr_tmp_148) } } });
        }
    };
    let odd: crate::zr_rt::Shared<Unusual> = crate::zr_rt::Shared::new(Unusual { n: 0 });
    let oddAlias: crate::zr_rt::Shared<Unusual> = (odd).clone();
    println!("{} {} {}", ::std::sync::Arc::ptr_eq(&(odd).inner, &(oddAlias).inner), { let __zr_eq_key_149 = (odd).clone(); let __zr_eq_key_150 = (oddAlias).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_149.inner, &__zr_eq_key_150.inner) { let __zr_eq_guard_151 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_149).inner), "__zr_eq_key_149")); let __zr_eq_view_152 = &((*__zr_eq_guard_151)); { let __zr_tmp_153 = &(*__zr_eq_view_152); let __zr_tmp_154 = &(*__zr_eq_view_152); __zr_tmp_153.__zr_eq2(__zr_tmp_154) } } else { { let __zr_tmp_155 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_149).inner), "__zr_eq_key_149"))); let __zr_tmp_156 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_150).inner), "__zr_eq_key_150"))); __zr_tmp_155.__zr_eq2(__zr_tmp_156) } } }, { let __zr_eq_key_157 = (odd).clone(); let __zr_eq_key_158 = (oddAlias).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_157.inner, &__zr_eq_key_158.inner) { let __zr_eq_guard_159 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_157).inner), "__zr_eq_key_157")); let __zr_eq_view_160 = &((*__zr_eq_guard_159)); { let __zr_tmp_161 = &(*__zr_eq_view_160); let __zr_tmp_162 = &(*__zr_eq_view_160); !__zr_tmp_161.__zr_eq2(__zr_tmp_162) } } else { { let __zr_tmp_163 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_157).inner), "__zr_eq_key_157"))); let __zr_tmp_164 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_158).inner), "__zr_eq_key_158"))); !__zr_tmp_163.__zr_eq2(__zr_tmp_164) } } });
    let number: crate::zr_rt::Shared<i32> = crate::zr_rt::Shared::new(7);
    let numberAlias: crate::zr_rt::Shared<i32> = (number).clone();
    let otherNumber: crate::zr_rt::Shared<i32> = crate::zr_rt::Shared::new(7);
    println!("{} {} {}", ::std::sync::Arc::ptr_eq(&(number).inner, &(numberAlias).inner), ::std::sync::Arc::ptr_eq(&(number).inner, &(otherNumber).inner), { let __zr_read_key_165 = (number).clone(); let guard = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_read_key_165).inner), "__zr_read_key_165")); let value = (*guard).clone(); value } == { let __zr_read_key_166 = (numberAlias).clone(); let guard = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_read_key_166).inner), "__zr_read_key_166")); let value = (*guard).clone(); value });
    let items: crate::zr_rt::Shared<Vec<i32>> = crate::zr_rt::Shared::new(vec![1, 2]);
    let itemsAlias: crate::zr_rt::Shared<Vec<i32>> = (items).clone();
    let otherItems: crate::zr_rt::Shared<Vec<i32>> = crate::zr_rt::Shared::new(vec![1, 2]);
    println!("{} {}", ::std::sync::Arc::ptr_eq(&(items).inner, &(itemsAlias).inner), ::std::sync::Arc::ptr_eq(&(items).inner, &(otherItems).inner));
    println!("{}", { let __zr_eq_key_167 = (keyOf(&a, "left")).clone(); let __zr_eq_key_168 = (keyOf(&alias, "right")).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_167.inner, &__zr_eq_key_168.inner) { let __zr_eq_guard_169 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_167).inner), "__zr_eq_key_167")); let __zr_eq_view_170 = &((*__zr_eq_guard_169)); { let __zr_tmp_171 = &(*__zr_eq_view_170); let __zr_tmp_172 = &(*__zr_eq_view_170); __zr_tmp_171.__zr_eq(__zr_tmp_172) } } else { { let __zr_tmp_173 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_167).inner), "__zr_eq_key_167"))); let __zr_tmp_174 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_168).inner), "__zr_eq_key_168"))); __zr_tmp_173.__zr_eq(__zr_tmp_174) } } });
    println!("{}", ::std::sync::Arc::ptr_eq(&(keyOf(&a, "identity-left")).inner, &(keyOf(&alias, "identity-right")).inner));
}
