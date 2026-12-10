#![forbid(unsafe_code)]
// Generado por zer desde v0_s14_ref_content.zr. No editar.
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

impl Value {
    fn __zr_eq(&self, other: &Value) -> bool {
        return self.n == other.n;
    }
}

impl ::std::cmp::PartialEq for Value {
    fn eq(&self, other: &Self) -> bool { self.__zr_eq(other) }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let a: crate::zr_rt::Shared<Value> = crate::zr_rt::Shared::new(Value { n: 0 });
    let b: crate::zr_rt::Shared<Value> = crate::zr_rt::Shared::new(Value { n: 0 });
    let c: crate::zr_rt::Shared<Value> = crate::zr_rt::Shared::new(Value { n: 1 });
    println!("{} {}", { let __zr_eq_key_4 = (a).clone(); let __zr_eq_key_5 = (b).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_4.inner, &__zr_eq_key_5.inner) { let __zr_eq_guard_6 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_4).inner), "__zr_eq_key_4")); let __zr_eq_view_7 = &((*__zr_eq_guard_6)); { let __zr_tmp_8 = &(*__zr_eq_view_7); let __zr_tmp_9 = &(*__zr_eq_view_7); __zr_tmp_8.__zr_eq(__zr_tmp_9) } } else { { let __zr_tmp_10 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_4).inner), "__zr_eq_key_4"))); let __zr_tmp_11 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_5).inner), "__zr_eq_key_5"))); __zr_tmp_10.__zr_eq(__zr_tmp_11) } } }, { let __zr_eq_key_12 = (a).clone(); let __zr_eq_key_13 = (c).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_12.inner, &__zr_eq_key_13.inner) { let __zr_eq_guard_14 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_12).inner), "__zr_eq_key_12")); let __zr_eq_view_15 = &((*__zr_eq_guard_14)); { let __zr_tmp_16 = &(*__zr_eq_view_15); let __zr_tmp_17 = &(*__zr_eq_view_15); !__zr_tmp_16.__zr_eq(__zr_tmp_17) } } else { { let __zr_tmp_18 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_12).inner), "__zr_eq_key_12"))); let __zr_tmp_19 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_13).inner), "__zr_eq_key_13"))); !__zr_tmp_18.__zr_eq(__zr_tmp_19) } } });
    {
        let __zr_key_21 = (b).clone();
        let mut __zr_lock_20 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_21).inner), "__zr_key_21"));
        let __zr_locked_22 = &mut *__zr_lock_20;
        {
            (*__zr_locked_22).n = 1;
        }
    };
    println!("{} {}", { let __zr_eq_key_23 = (a).clone(); let __zr_eq_key_24 = (b).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_23.inner, &__zr_eq_key_24.inner) { let __zr_eq_guard_25 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_23).inner), "__zr_eq_key_23")); let __zr_eq_view_26 = &((*__zr_eq_guard_25)); { let __zr_tmp_27 = &(*__zr_eq_view_26); let __zr_tmp_28 = &(*__zr_eq_view_26); __zr_tmp_27.__zr_eq(__zr_tmp_28) } } else { { let __zr_tmp_29 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_23).inner), "__zr_eq_key_23"))); let __zr_tmp_30 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_24).inner), "__zr_eq_key_24"))); __zr_tmp_29.__zr_eq(__zr_tmp_30) } } }, { let __zr_eq_key_31 = (b).clone(); let __zr_eq_key_32 = (c).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_31.inner, &__zr_eq_key_32.inner) { let __zr_eq_guard_33 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_31).inner), "__zr_eq_key_31")); let __zr_eq_view_34 = &((*__zr_eq_guard_33)); { let __zr_tmp_35 = &(*__zr_eq_view_34); let __zr_tmp_36 = &(*__zr_eq_view_34); __zr_tmp_35.__zr_eq(__zr_tmp_36) } } else { { let __zr_tmp_37 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_31).inner), "__zr_eq_key_31"))); let __zr_tmp_38 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_eq_key_32).inner), "__zr_eq_key_32"))); __zr_tmp_37.__zr_eq(__zr_tmp_38) } } });
}
