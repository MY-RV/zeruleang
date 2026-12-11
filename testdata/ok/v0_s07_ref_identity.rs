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
    const PIECES: usize = <<Value as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::PIECES;
    fn new_at(mut value: Self::Value, next: &mut usize) -> Self {
        let Envelope { item } = value;
        Self {
            item: crate::zr_rt::Storage::new_at(item, next),
        }
    }
    fn into_value(self) -> Self::Value {
        Envelope { item: crate::zr_rt::Storage::into_value(self.item) }
    }
    fn first_id(&self) -> usize { crate::zr_rt::Storage::first_id(&self.item) }
    fn lock(&self, name: &'static str, explicit: bool) -> ::std::result::Result<Self::Held<'_>, ::std::string::String> {
        ::std::result::Result::Ok(__zr_held_5 {
            item: crate::zr_rt::Storage::lock(&self.item, name, explicit)?,
        })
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
    const PIECES: usize = <<i32 as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::PIECES;
    fn new_at(mut value: Self::Value, next: &mut usize) -> Self {
        let Unusual { n } = value;
        Self {
            n: crate::zr_rt::Storage::new_at(n, next),
        }
    }
    fn into_value(self) -> Self::Value {
        Unusual { n: crate::zr_rt::Storage::into_value(self.n) }
    }
    fn first_id(&self) -> usize { crate::zr_rt::Storage::first_id(&self.n) }
    fn lock(&self, name: &'static str, explicit: bool) -> ::std::result::Result<Self::Held<'_>, ::std::string::String> {
        ::std::result::Result::Ok(__zr_held_9 {
            n: crate::zr_rt::Storage::lock(&self.n, name, explicit)?,
        })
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
    println!("{} {} {} {} {}", { let __zr_eq_key_12 = (a).clone(); let __zr_eq_key_13 = (a).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_12.inner, &__zr_eq_key_13.inner) { let __zr_eq_guard_14 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_12).inner), "__zr_eq_key_12")); let __zr_eq_view_15 = &((*__zr_eq_guard_14)); { let __zr_tmp_16 = &(*__zr_eq_view_15); let __zr_tmp_17 = &(*__zr_eq_view_15); __zr_tmp_16.__zr_eq(__zr_tmp_17) } } else { { let __zr_tmp_18 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_12).inner), "__zr_eq_key_12"))); let __zr_tmp_19 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_13).inner), "__zr_eq_key_13"))); __zr_tmp_18.__zr_eq(__zr_tmp_19) } } }, { let __zr_eq_key_20 = (a).clone(); let __zr_eq_key_21 = (alias).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_20.inner, &__zr_eq_key_21.inner) { let __zr_eq_guard_22 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_20).inner), "__zr_eq_key_20")); let __zr_eq_view_23 = &((*__zr_eq_guard_22)); { let __zr_tmp_24 = &(*__zr_eq_view_23); let __zr_tmp_25 = &(*__zr_eq_view_23); __zr_tmp_24.__zr_eq(__zr_tmp_25) } } else { { let __zr_tmp_26 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_20).inner), "__zr_eq_key_20"))); let __zr_tmp_27 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_21).inner), "__zr_eq_key_21"))); __zr_tmp_26.__zr_eq(__zr_tmp_27) } } }, { let __zr_eq_key_28 = (a).clone(); let __zr_eq_key_29 = (alias).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_28.inner, &__zr_eq_key_29.inner) { let __zr_eq_guard_30 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_28).inner), "__zr_eq_key_28")); let __zr_eq_view_31 = &((*__zr_eq_guard_30)); { let __zr_tmp_32 = &(*__zr_eq_view_31); let __zr_tmp_33 = &(*__zr_eq_view_31); !__zr_tmp_32.__zr_eq(__zr_tmp_33) } } else { { let __zr_tmp_34 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_28).inner), "__zr_eq_key_28"))); let __zr_tmp_35 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_29).inner), "__zr_eq_key_29"))); !__zr_tmp_34.__zr_eq(__zr_tmp_35) } } }, { let __zr_eq_key_36 = (a).clone(); let __zr_eq_key_37 = (b).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_36.inner, &__zr_eq_key_37.inner) { let __zr_eq_guard_38 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_36).inner), "__zr_eq_key_36")); let __zr_eq_view_39 = &((*__zr_eq_guard_38)); { let __zr_tmp_40 = &(*__zr_eq_view_39); let __zr_tmp_41 = &(*__zr_eq_view_39); __zr_tmp_40.__zr_eq(__zr_tmp_41) } } else { { let __zr_tmp_42 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_36).inner), "__zr_eq_key_36"))); let __zr_tmp_43 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_37).inner), "__zr_eq_key_37"))); __zr_tmp_42.__zr_eq(__zr_tmp_43) } } }, { let __zr_eq_key_44 = (a).clone(); let __zr_eq_key_45 = (c).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_44.inner, &__zr_eq_key_45.inner) { let __zr_eq_guard_46 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_44).inner), "__zr_eq_key_44")); let __zr_eq_view_47 = &((*__zr_eq_guard_46)); { let __zr_tmp_48 = &(*__zr_eq_view_47); let __zr_tmp_49 = &(*__zr_eq_view_47); !__zr_tmp_48.__zr_eq(__zr_tmp_49) } } else { { let __zr_tmp_50 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_44).inner), "__zr_eq_key_44"))); let __zr_tmp_51 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_45).inner), "__zr_eq_key_45"))); !__zr_tmp_50.__zr_eq(__zr_tmp_51) } } });
    '__zr_acquire_52: {
        let __zr_key_53 = (a).clone();
        let __zr_held_54 = match crate::zr_rt::Storage::lock(&(**(__zr_key_53).inner), "a", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_52 };
        let mut __zr_lock_55 = crate::zr_rt::SharedGuard::new(__zr_held_54);
        let __zr_locked_56 = &mut *__zr_lock_55;
        {
            println!("{} {} {} {} {} {}", ::std::sync::Arc::ptr_eq(&(a).inner, &(alias).inner), { let __zr_eq_key_57 = (a).clone(); let __zr_eq_key_58 = (alias).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_57.inner, &__zr_eq_key_58.inner) { let __zr_eq_view_59 = &((*__zr_locked_56)); { let __zr_tmp_60 = &(*__zr_eq_view_59); let __zr_tmp_61 = &(*__zr_eq_view_59); __zr_tmp_60.__zr_eq(__zr_tmp_61) } } else { let __zr_eq_view_62 = &((*__zr_locked_56)); { let __zr_tmp_63 = &(*__zr_eq_view_62); let __zr_tmp_64 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_58).inner), "__zr_eq_key_58"))); __zr_tmp_63.__zr_eq(__zr_tmp_64) } } }, { let __zr_eq_key_65 = (alias).clone(); let __zr_eq_key_66 = (a).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_65.inner, &__zr_eq_key_66.inner) { let __zr_eq_view_67 = &((*__zr_locked_56)); { let __zr_tmp_68 = &(*__zr_eq_view_67); let __zr_tmp_69 = &(*__zr_eq_view_67); __zr_tmp_68.__zr_eq(__zr_tmp_69) } } else { let __zr_eq_view_70 = &((*__zr_locked_56)); { let __zr_tmp_71 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_65).inner), "__zr_eq_key_65"))); let __zr_tmp_72 = &(*__zr_eq_view_70); __zr_tmp_71.__zr_eq(__zr_tmp_72) } } }, { let __zr_eq_key_73 = (a).clone(); let __zr_eq_key_74 = (alias).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_73.inner, &__zr_eq_key_74.inner) { let __zr_eq_view_75 = &((*__zr_locked_56)); { let __zr_tmp_76 = &(*__zr_eq_view_75); let __zr_tmp_77 = &(*__zr_eq_view_75); !__zr_tmp_76.__zr_eq(__zr_tmp_77) } } else { let __zr_eq_view_78 = &((*__zr_locked_56)); { let __zr_tmp_79 = &(*__zr_eq_view_78); let __zr_tmp_80 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_74).inner), "__zr_eq_key_74"))); !__zr_tmp_79.__zr_eq(__zr_tmp_80) } } }, { let __zr_eq_key_81 = (a).clone(); let __zr_eq_key_82 = (b).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_81.inner, &__zr_eq_key_82.inner) { let __zr_eq_view_83 = &((*__zr_locked_56)); { let __zr_tmp_84 = &(*__zr_eq_view_83); let __zr_tmp_85 = &(*__zr_eq_view_83); __zr_tmp_84.__zr_eq(__zr_tmp_85) } } else { let __zr_eq_view_86 = &((*__zr_locked_56)); { let __zr_tmp_87 = &(*__zr_eq_view_86); let __zr_tmp_88 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_82).inner), "__zr_eq_key_82"))); __zr_tmp_87.__zr_eq(__zr_tmp_88) } } }, { let __zr_eq_key_89 = (b).clone(); let __zr_eq_key_90 = (a).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_89.inner, &__zr_eq_key_90.inner) { let __zr_eq_view_91 = &((*__zr_locked_56)); { let __zr_tmp_92 = &(*__zr_eq_view_91); let __zr_tmp_93 = &(*__zr_eq_view_91); __zr_tmp_92.__zr_eq(__zr_tmp_93) } } else { let __zr_eq_view_94 = &((*__zr_locked_56)); { let __zr_tmp_95 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_89).inner), "__zr_eq_key_89"))); let __zr_tmp_96 = &(*__zr_eq_view_94); __zr_tmp_95.__zr_eq(__zr_tmp_96) } } });
        }
    };
    let outer: crate::zr_rt::Shared<Envelope> = crate::zr_rt::Shared::new(Envelope { item: Value { n: 3 } });
    let outerAlias: crate::zr_rt::Shared<Envelope> = (outer).clone();
    println!("{} {}", { let __zr_eq_key_97 = (outer).clone(); let __zr_eq_key_98 = (outerAlias).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_97.inner, &__zr_eq_key_98.inner) { let __zr_eq_guard_99 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_97).inner).item, "__zr_eq_key_97.item")); let __zr_eq_view_100 = &((*__zr_eq_guard_99)); { let __zr_tmp_101 = &(*__zr_eq_view_100); let __zr_tmp_102 = &(*__zr_eq_view_100); __zr_tmp_101.__zr_eq(__zr_tmp_102) } } else { { let __zr_tmp_103 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_97).inner).item, "__zr_eq_key_97.item"))); let __zr_tmp_104 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_98).inner).item, "__zr_eq_key_98.item"))); __zr_tmp_103.__zr_eq(__zr_tmp_104) } } }, { let __zr_eq_key_105 = (outer).clone(); let __zr_eq_key_106 = (outer).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_105.inner, &__zr_eq_key_106.inner) { let __zr_eq_guard_107 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_105).inner).item, "__zr_eq_key_105.item")); let __zr_eq_view_108 = &((*__zr_eq_guard_107)); { let __zr_tmp_109 = &(*__zr_eq_view_108); let __zr_tmp_110 = &(*__zr_eq_view_108); __zr_tmp_109.__zr_eq(__zr_tmp_110) } } else { { let __zr_tmp_111 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_105).inner).item, "__zr_eq_key_105.item"))); let __zr_tmp_112 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_106).inner).item, "__zr_eq_key_106.item"))); __zr_tmp_111.__zr_eq(__zr_tmp_112) } } });
    '__zr_acquire_113: {
        let __zr_key_114 = (outer).clone();
        let __zr_held_115 = match crate::zr_rt::Storage::lock(&(**(__zr_key_114).inner).item, "outer.item", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_113 };
        let mut __zr_lock_116 = crate::zr_rt::SharedGuard::new(__zr_held_115);
        let __zr_locked_117 = &mut *__zr_lock_116;
        {
            println!("{} {}", { let __zr_eq_key_118 = (outer).clone(); let __zr_eq_key_119 = (outerAlias).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_118.inner, &__zr_eq_key_119.inner) { let __zr_eq_view_120 = &((*__zr_locked_117)); { let __zr_tmp_121 = &(*__zr_eq_view_120); let __zr_tmp_122 = &(*__zr_eq_view_120); __zr_tmp_121.__zr_eq(__zr_tmp_122) } } else { let __zr_eq_view_123 = &((*__zr_locked_117)); { let __zr_tmp_124 = &(*__zr_eq_view_123); let __zr_tmp_125 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_119).inner).item, "__zr_eq_key_119.item"))); __zr_tmp_124.__zr_eq(__zr_tmp_125) } } }, { let __zr_eq_key_126 = (outerAlias).clone(); let __zr_eq_key_127 = (outer).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_126.inner, &__zr_eq_key_127.inner) { let __zr_eq_view_128 = &((*__zr_locked_117)); { let __zr_tmp_129 = &(*__zr_eq_view_128); let __zr_tmp_130 = &(*__zr_eq_view_128); __zr_tmp_129.__zr_eq(__zr_tmp_130) } } else { let __zr_eq_view_131 = &((*__zr_locked_117)); { let __zr_tmp_132 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_126).inner).item, "__zr_eq_key_126.item"))); let __zr_tmp_133 = &(*__zr_eq_view_131); __zr_tmp_132.__zr_eq(__zr_tmp_133) } } });
        }
    };
    '__zr_acquire_134: {
        let __zr_key_135 = (outer).clone();
        let __zr_held_136 = match crate::zr_rt::Storage::lock(&(**(__zr_key_135).inner), "outer", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_134 };
        let mut __zr_lock_137 = crate::zr_rt::SharedGuard::new(__zr_held_136);
        let __zr_locked_138 = &mut *__zr_lock_137;
        {
            println!("{} {}", { let __zr_eq_key_139 = (outer).clone(); let __zr_eq_key_140 = (outerAlias).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_139.inner, &__zr_eq_key_140.inner) { let __zr_eq_view_141 = &((*__zr_locked_138).item); { let __zr_tmp_142 = &(*__zr_eq_view_141); let __zr_tmp_143 = &(*__zr_eq_view_141); __zr_tmp_142.__zr_eq(__zr_tmp_143) } } else { let __zr_eq_view_144 = &((*__zr_locked_138).item); { let __zr_tmp_145 = &(*__zr_eq_view_144); let __zr_tmp_146 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_140).inner).item, "__zr_eq_key_140.item"))); __zr_tmp_145.__zr_eq(__zr_tmp_146) } } }, { let __zr_eq_key_147 = (outerAlias).clone(); let __zr_eq_key_148 = (outer).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_147.inner, &__zr_eq_key_148.inner) { let __zr_eq_view_149 = &((*__zr_locked_138).item); { let __zr_tmp_150 = &(*__zr_eq_view_149); let __zr_tmp_151 = &(*__zr_eq_view_149); __zr_tmp_150.__zr_eq(__zr_tmp_151) } } else { let __zr_eq_view_152 = &((*__zr_locked_138).item); { let __zr_tmp_153 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_147).inner).item, "__zr_eq_key_147.item"))); let __zr_tmp_154 = &(*__zr_eq_view_152); __zr_tmp_153.__zr_eq(__zr_tmp_154) } } });
        }
    };
    let odd: crate::zr_rt::Shared<Unusual> = crate::zr_rt::Shared::new(Unusual { n: 0 });
    let oddAlias: crate::zr_rt::Shared<Unusual> = (odd).clone();
    println!("{} {} {}", ::std::sync::Arc::ptr_eq(&(odd).inner, &(oddAlias).inner), { let __zr_eq_key_155 = (odd).clone(); let __zr_eq_key_156 = (oddAlias).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_155.inner, &__zr_eq_key_156.inner) { let __zr_eq_guard_157 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_155).inner), "__zr_eq_key_155")); let __zr_eq_view_158 = &((*__zr_eq_guard_157)); { let __zr_tmp_159 = &(*__zr_eq_view_158); let __zr_tmp_160 = &(*__zr_eq_view_158); __zr_tmp_159.__zr_eq2(__zr_tmp_160) } } else { { let __zr_tmp_161 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_155).inner), "__zr_eq_key_155"))); let __zr_tmp_162 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_156).inner), "__zr_eq_key_156"))); __zr_tmp_161.__zr_eq2(__zr_tmp_162) } } }, { let __zr_eq_key_163 = (odd).clone(); let __zr_eq_key_164 = (oddAlias).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_163.inner, &__zr_eq_key_164.inner) { let __zr_eq_guard_165 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_163).inner), "__zr_eq_key_163")); let __zr_eq_view_166 = &((*__zr_eq_guard_165)); { let __zr_tmp_167 = &(*__zr_eq_view_166); let __zr_tmp_168 = &(*__zr_eq_view_166); !__zr_tmp_167.__zr_eq2(__zr_tmp_168) } } else { { let __zr_tmp_169 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_163).inner), "__zr_eq_key_163"))); let __zr_tmp_170 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_164).inner), "__zr_eq_key_164"))); !__zr_tmp_169.__zr_eq2(__zr_tmp_170) } } });
    let number: crate::zr_rt::Shared<i32> = crate::zr_rt::Shared::new(7);
    let numberAlias: crate::zr_rt::Shared<i32> = (number).clone();
    let otherNumber: crate::zr_rt::Shared<i32> = crate::zr_rt::Shared::new(7);
    println!("{} {} {}", ::std::sync::Arc::ptr_eq(&(number).inner, &(numberAlias).inner), ::std::sync::Arc::ptr_eq(&(number).inner, &(otherNumber).inner), { let __zr_read_key_171 = (number).clone(); let guard = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_read_key_171).inner), "__zr_read_key_171")); let value = (*guard).clone(); value } == { let __zr_read_key_172 = (numberAlias).clone(); let guard = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_read_key_172).inner), "__zr_read_key_172")); let value = (*guard).clone(); value });
    let items: crate::zr_rt::Shared<Vec<i32>> = crate::zr_rt::Shared::new(vec![1, 2]);
    let itemsAlias: crate::zr_rt::Shared<Vec<i32>> = (items).clone();
    let otherItems: crate::zr_rt::Shared<Vec<i32>> = crate::zr_rt::Shared::new(vec![1, 2]);
    println!("{} {}", ::std::sync::Arc::ptr_eq(&(items).inner, &(itemsAlias).inner), ::std::sync::Arc::ptr_eq(&(items).inner, &(otherItems).inner));
    println!("{}", { let __zr_eq_key_173 = (keyOf(&a, "left")).clone(); let __zr_eq_key_174 = (keyOf(&alias, "right")).clone(); if ::std::sync::Arc::ptr_eq(&__zr_eq_key_173.inner, &__zr_eq_key_174.inner) { let __zr_eq_guard_175 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_173).inner), "__zr_eq_key_173")); let __zr_eq_view_176 = &((*__zr_eq_guard_175)); { let __zr_tmp_177 = &(*__zr_eq_view_176); let __zr_tmp_178 = &(*__zr_eq_view_176); __zr_tmp_177.__zr_eq(__zr_tmp_178) } } else { { let __zr_tmp_179 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_173).inner), "__zr_eq_key_173"))); let __zr_tmp_180 = &(*crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_eq_key_174).inner), "__zr_eq_key_174"))); __zr_tmp_179.__zr_eq(__zr_tmp_180) } } });
    println!("{}", ::std::sync::Arc::ptr_eq(&(keyOf(&a, "identity-left")).inner, &(keyOf(&alias, "identity-right")).inner));
}
