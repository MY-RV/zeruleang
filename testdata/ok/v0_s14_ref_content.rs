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
        const PIECES: usize;
        fn new_at(value: Self::Value, next: &mut usize) -> Self;
        fn into_value(self) -> Self::Value;
        fn first_id(&self) -> usize;
        fn lock(&self, name: &'static str, explicit: bool) -> Result<Self::Held<'_>, String>;

        fn lock_implicit(&self, name: &'static str) -> Self::Held<'_> {
            self.lock(name, false).unwrap_or_else(|msg| panic!("{}", msg))
        }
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
        pub(crate) fn new(value: T) -> Self {
            let mut next = NEXT_PIECE.fetch_add(T::Storage::PIECES, ::std::sync::atomic::Ordering::Relaxed);
            let storage = T::Storage::new_at(value, &mut next);
            Self { inner: ::std::sync::Arc::new(SharedInner { storage: Some(storage) }) }
        }
    }
    pub(crate) struct Leaf<T> {
        slot: ::std::sync::Mutex<PieceSlot<T>>,
        ready: ::std::sync::Condvar,
        owner: ::std::sync::Arc<::std::sync::atomic::AtomicUsize>,
        id: usize,
    }
    struct PieceSlot<T> { value: Option<T>, waiters: usize }
    pub(crate) struct PieceGuard<'a, T> { leaf: &'a Leaf<T>, value: Option<T> }
    impl<T> Storage for Leaf<T> {
        type Value = T;
        type Held<'a> = PieceGuard<'a, T> where T: 'a;
        const PIECES: usize = 1;
        fn new_at(value: T, next: &mut usize) -> Self {
            let id = *next;
            *next += 1;
            Self {
                slot: ::std::sync::Mutex::new(PieceSlot { value: Some(value), waiters: 0 }),
                ready: ::std::sync::Condvar::new(),
                owner: ::std::sync::Arc::new(::std::sync::atomic::AtomicUsize::new(0)),
                id,
            }
        }
        fn into_value(self) -> T { self.slot.into_inner().unwrap_or_else(|e| e.into_inner()).value.unwrap() }
        fn first_id(&self) -> usize { self.id }
        fn lock(&self, name: &'static str, explicit: bool) -> Result<Self::Held<'_>, String> {
            use ::std::sync::atomic::Ordering;
            let me = shared_thread();
            let mut slot = self.slot.lock().unwrap_or_else(|e| e.into_inner());
            if slot.value.is_none() {
                slot.waiters += 1;
                let delay = ::std::time::Duration::from_secs(1);
                let deadline = ::std::time::Instant::now() + delay;
                let mut registered = false;
                while slot.value.is_none() {
                    let remaining = deadline.saturating_duration_since(::std::time::Instant::now());
                    if remaining.is_zero() {
                        let mut waits = lock_waits();
                        if !registered {
                            waits.insert(me, LockWait { id: self.id, name, explicit, owner: self.owner.clone() });
                            registered = true;
                        }
                        if let Some(msg) = deadlock(&waits, me) {
                            waits.remove(&me);
                            slot.waiters -= 1;
                            return Err(msg);
                        }
                    }
                    let timeout = if remaining.is_zero() { delay } else { remaining };
                    let (next, _) = self.ready.wait_timeout(slot, timeout).unwrap_or_else(|e| e.into_inner());
                    slot = next;
                }
                if registered {
                    lock_waits().remove(&me);
                }
                slot.waiters -= 1;
            }
            self.owner.store(me, Ordering::Release);
            Ok(PieceGuard { leaf: self, value: slot.value.take() })
        }
    }
    impl<T> Held for PieceGuard<'_, T> {
        type Value = T;
        fn take(&mut self) -> T { self.value.take().unwrap() }
        fn put(&mut self, value: T) { self.value = Some(value); }
    }
    impl<T> Drop for PieceGuard<'_, T> {
        fn drop(&mut self) {
            let mut slot = self.leaf.slot.lock().unwrap_or_else(|e| e.into_inner());
            self.leaf.owner.store(0, ::std::sync::atomic::Ordering::Release);
            slot.value = self.value.take();
            if slot.waiters > 0 {
                self.leaf.ready.notify_one();
            }
        }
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
    macro_rules! shared_leaf { ($($t:ty),*) => { $(impl SharedValue for $t { type Storage = Leaf<Self>; })* }; }
    shared_leaf!((), bool, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64, char, ::std::string::String);
    impl<T> SharedValue for Vec<T> { type Storage = Leaf<Self>; }
    impl<T> SharedValue for Option<T> { type Storage = Leaf<Self>; }
    impl<T: ?Sized> SharedValue for Box<T> { type Storage = Leaf<Self>; }
    impl<T: ?Sized> SharedValue for ::std::rc::Rc<T> { type Storage = Leaf<Self>; }
    impl<T: ?Sized> SharedValue for ::std::sync::Arc<T> { type Storage = Leaf<Self>; }
    impl<T: SharedValue> SharedValue for Shared<T> { type Storage = Leaf<Self>; }
    // A contiguous ID range per allocation orders whole objects and their pieces
    // consistently, even when other threads allocate objects concurrently.
    static NEXT_PIECE: ::std::sync::atomic::AtomicUsize = ::std::sync::atomic::AtomicUsize::new(1);
    fn shared_thread() -> usize {
        use ::std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT_THREAD: AtomicUsize = AtomicUsize::new(1);
        ::std::thread_local! { static ID: usize = NEXT_THREAD.fetch_add(1, Ordering::Relaxed); }
        ID.with(|id| *id)
    }

    // Lock bodies run synchronously, so a thread holds its pieces until it leaves
    // the block. Only waits that reach the timeout enter the graph.
    struct LockWait {
        id: usize,
        name: &'static str,
        explicit: bool,
        owner: ::std::sync::Arc<::std::sync::atomic::AtomicUsize>,
    }
    type LockWaits = ::std::collections::HashMap<usize, LockWait>;
    fn lock_waits() -> ::std::sync::MutexGuard<'static, LockWaits> {
        static WAITS: ::std::sync::OnceLock<::std::sync::Mutex<LockWaits>> = ::std::sync::OnceLock::new();
        WAITS.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
    }
    fn deadlock(waits: &LockWaits, me: usize) -> Option<String> {
        use ::std::sync::atomic::Ordering;
        let mut task = me;
        let mut chain = Vec::new();
        let mut has_explicit = false;
        for _ in 0..waits.len() {
            let waiting = waits.get(&task)?;
            let owner = waiting.owner.load(Ordering::Acquire);
            has_explicit |= waiting.explicit;
            chain.push((task, waiting, owner));
            if owner == me {
                // Prefer a lock with a Result over an implicit access without one.
                if has_explicit && !waits[&me].explicit {
                    return None;
                }
                let mut msg = String::from("deadlock:");
                for (task, waiting, owner) in chain {
                    msg.push_str(&format!(" tarea {} espera candado {} ({}) de tarea {};", task, waiting.id, waiting.name, owner));
                }
                return Some(msg);
            }
            task = owner;
        }
        None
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
    const PIECES: usize = <<i32 as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::PIECES;
    fn new_at(mut value: Self::Value, next: &mut usize) -> Self {
        let Value { n } = value;
        Self {
            n: crate::zr_rt::Storage::new_at(n, next),
        }
    }
    fn into_value(self) -> Self::Value {
        Value { n: crate::zr_rt::Storage::into_value(self.n) }
    }
    fn first_id(&self) -> usize { crate::zr_rt::Storage::first_id(&self.n) }
    fn lock(&self, name: &'static str, explicit: bool) -> ::std::result::Result<Self::Held<'_>, ::std::string::String> {
        ::std::result::Result::Ok(__zr_held_1 {
            n: crate::zr_rt::Storage::lock(&self.n, name, explicit)?,
        })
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
    println!("{} {}", { let __zr_eq_key_4 = (a).clone(); let __zr_eq_key_5 = (b).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_4.inner, &__zr_eq_key_5.inner) { let __zr_eq_guard_6 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_4).inner), "__zr_eq_key_4")); let __zr_eq_view_7 = &((*__zr_eq_guard_6)); { let __zr_tmp_8 = &(*__zr_eq_view_7); let __zr_tmp_9 = &(*__zr_eq_view_7); __zr_tmp_8.__zr_eq(__zr_tmp_9) } } else { { let __zr_tmp_10 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_4).inner), "__zr_eq_key_4"))); let __zr_tmp_11 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_5).inner), "__zr_eq_key_5"))); __zr_tmp_10.__zr_eq(__zr_tmp_11) } } }, { let __zr_eq_key_12 = (a).clone(); let __zr_eq_key_13 = (c).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_12.inner, &__zr_eq_key_13.inner) { let __zr_eq_guard_14 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_12).inner), "__zr_eq_key_12")); let __zr_eq_view_15 = &((*__zr_eq_guard_14)); { let __zr_tmp_16 = &(*__zr_eq_view_15); let __zr_tmp_17 = &(*__zr_eq_view_15); !__zr_tmp_16.__zr_eq(__zr_tmp_17) } } else { { let __zr_tmp_18 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_12).inner), "__zr_eq_key_12"))); let __zr_tmp_19 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_13).inner), "__zr_eq_key_13"))); !__zr_tmp_18.__zr_eq(__zr_tmp_19) } } });
    '__zr_acquire_20: {
        let __zr_key_21 = (b).clone();
        let __zr_held_22 = match crate::zr_rt::Storage::lock(&(**(__zr_key_21).inner), "b", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_20 };
        let mut __zr_lock_23 = crate::zr_rt::SharedGuard::new(__zr_held_22);
        let __zr_locked_24 = &mut *__zr_lock_23;
        {
            (*__zr_locked_24).n = 1;
        }
    };
    println!("{} {}", { let __zr_eq_key_25 = (a).clone(); let __zr_eq_key_26 = (b).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_25.inner, &__zr_eq_key_26.inner) { let __zr_eq_guard_27 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_25).inner), "__zr_eq_key_25")); let __zr_eq_view_28 = &((*__zr_eq_guard_27)); { let __zr_tmp_29 = &(*__zr_eq_view_28); let __zr_tmp_30 = &(*__zr_eq_view_28); __zr_tmp_29.__zr_eq(__zr_tmp_30) } } else { { let __zr_tmp_31 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_25).inner), "__zr_eq_key_25"))); let __zr_tmp_32 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_26).inner), "__zr_eq_key_26"))); __zr_tmp_31.__zr_eq(__zr_tmp_32) } } }, { let __zr_eq_key_33 = (b).clone(); let __zr_eq_key_34 = (c).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_33.inner, &__zr_eq_key_34.inner) { let __zr_eq_guard_35 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_33).inner), "__zr_eq_key_33")); let __zr_eq_view_36 = &((*__zr_eq_guard_35)); { let __zr_tmp_37 = &(*__zr_eq_view_36); let __zr_tmp_38 = &(*__zr_eq_view_36); __zr_tmp_37.__zr_eq(__zr_tmp_38) } } else { { let __zr_tmp_39 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_33).inner), "__zr_eq_key_33"))); let __zr_tmp_40 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_34).inner), "__zr_eq_key_34"))); __zr_tmp_39.__zr_eq(__zr_tmp_40) } } });
}
