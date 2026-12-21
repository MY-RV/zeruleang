#![forbid(unsafe_code)]
// Generado por zer desde lock_grammar.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static + Send {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait>;
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait;
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait;
    fn errmsg(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn clone(&self) -> Self { self.__zr_clone_error() }
}
impl ZrErrorTrait for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait> { ZrErrorTrait::__zr_clone_error(&**self) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { &**self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { &mut **self }
    fn errmsg(&self) -> String { ZrErrorTrait::errmsg(&**self) }
}
pub(crate) type ZrError = ::std::boxed::Box<dyn ZrErrorTrait>;
#[derive(Clone)]
struct ZrBasicError(String);
impl ZrErrorTrait for ZrBasicError {
    fn __zr_clone_error(&self) -> ZrError { ::std::boxed::Box::new(self.clone()) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { self }
    fn errmsg(&self) -> String { self.0.clone() }
}
impl ::std::convert::From<String> for ZrError {
    fn from(message: String) -> Self { ::std::boxed::Box::new(ZrBasicError(message)) }
}
impl ::std::fmt::Display for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { f.write_str(&self.errmsg()) }
}
impl ::std::fmt::Debug for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { ::std::fmt::Display::fmt(self, f) }
}

mod zr_rt {
    pub(super) struct Failure { pub message: ::std::string::String }
    pub(super) fn fail(message: &str) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string() })
    }
    pub(super) fn raise(error: super::ZrError) -> ! { ::std::panic::panic_any(error) }
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        let payload = match payload.downcast::<super::ZrError>() { Ok(error) => return *error, Err(payload) => payload };
        super::ZrError::from(message(payload.as_ref()))
    }
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        if let Some(e) = payload.downcast_ref::<Failure>() { return e.message.clone(); }
        if let Some(e) = payload.downcast_ref::<super::ZrError>() { return e.to_string(); }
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
    impl<T, E> SharedValue for ::std::result::Result<T, E> { type Storage = Leaf<Self>; }
    impl<T0, T1> SharedValue for (T0, T1,) { type Storage = Leaf<Self>; }
}

#[derive(Clone, Copy)]
struct State {
    a: i32,
    b: i32,
}
pub(crate) struct __zr_pieces_0 {
    pub(crate) a: <i32 as crate::zr_rt::SharedValue>::Storage,
    pub(crate) b: <i32 as crate::zr_rt::SharedValue>::Storage,
}
pub(crate) struct __zr_held_1<'a> {
    a: <<i32 as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::Held<'a>,
    b: <<i32 as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::Held<'a>,
}
impl crate::zr_rt::SharedValue for State { type Storage = __zr_pieces_0; }
impl crate::zr_rt::Storage for __zr_pieces_0 {
    type Value = State;
    type Held<'a> = __zr_held_1<'a> where Self: 'a;
    const PIECES: usize = <<i32 as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::PIECES + <<i32 as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::PIECES;
    fn new_at(mut value: Self::Value, next: &mut usize) -> Self {
        let State { a, b } = value;
        Self {
            a: crate::zr_rt::Storage::new_at(a, next),
            b: crate::zr_rt::Storage::new_at(b, next),
        }
    }
    fn into_value(self) -> Self::Value {
        State { a: crate::zr_rt::Storage::into_value(self.a), b: crate::zr_rt::Storage::into_value(self.b) }
    }
    fn first_id(&self) -> usize { crate::zr_rt::Storage::first_id(&self.a) }
    fn lock(&self, name: &'static str, explicit: bool) -> ::std::result::Result<Self::Held<'_>, ::std::string::String> {
        ::std::result::Result::Ok(__zr_held_1 {
            a: crate::zr_rt::Storage::lock(&self.a, name, explicit)?,
            b: crate::zr_rt::Storage::lock(&self.b, name, explicit)?,
        })
    }
}
impl<'a> crate::zr_rt::Held for __zr_held_1<'a> {
    type Value = State;
    fn take(&mut self) -> Self::Value {
        State { a: crate::zr_rt::Held::take(&mut self.a), b: crate::zr_rt::Held::take(&mut self.b) }
    }
    fn put(&mut self, mut value: Self::Value) {
        let State { a, b } = value;
        crate::zr_rt::Held::put(&mut self.a, a);
        crate::zr_rt::Held::put(&mut self.b, b);
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let p: crate::zr_rt::Shared<State> = crate::zr_rt::Shared::new(State { a: 0, b: 0 });
    '__zr_acquire_4: {
        let __zr_key_5 = (p).clone();
        let __zr_held_6 = match crate::zr_rt::Storage::lock(&(**(__zr_key_5).inner), "p", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_4 };
        let mut __zr_lock_7 = crate::zr_rt::SharedGuard::new(__zr_held_6);
        let __zr_locked_8 = &mut *__zr_lock_7;
        {
            (*__zr_locked_8).a += 1;
        }
    };
    '__zr_acquire_9: {
        let __zr_key_10 = (p).clone();
        let __zr_key_12 = (p).clone();
        let mut __zr_held_11 = ::std::option::Option::None;
        let mut __zr_held_13 = ::std::option::Option::None;
        let mut __zr_order_14 = [(crate::zr_rt::Storage::first_id(&(**(__zr_key_10).inner).a), 0), (crate::zr_rt::Storage::first_id(&(**(__zr_key_12).inner).b), 1)];
        __zr_order_14.sort_unstable();
        for (_, index) in __zr_order_14 {
            match index {
                0 => __zr_held_11 = ::std::option::Option::Some(match crate::zr_rt::Storage::lock(&(**(__zr_key_10).inner).a, "p.a", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_9 }),
                1 => __zr_held_13 = ::std::option::Option::Some(match crate::zr_rt::Storage::lock(&(**(__zr_key_12).inner).b, "p.b", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_9 }),
                _ => unreachable!(),
            }
        }
        let mut __zr_lock_15 = crate::zr_rt::SharedGuard::new(__zr_held_11.unwrap());
        let __zr_locked_16 = &mut *__zr_lock_15;
        let mut __zr_lock_17 = crate::zr_rt::SharedGuard::new(__zr_held_13.unwrap());
        let __zr_locked_18 = &mut *__zr_lock_17;
        {
            (*__zr_locked_16) += 2;
            (*__zr_locked_18) += 4;
        }
    };
    '__zr_acquire_19: {
        let __zr_key_20 = (p).clone();
        let __zr_key_22 = (p).clone();
        let mut __zr_held_21 = ::std::option::Option::None;
        let mut __zr_held_23 = ::std::option::Option::None;
        let mut __zr_order_24 = [(crate::zr_rt::Storage::first_id(&(**(__zr_key_20).inner).a), 0), (crate::zr_rt::Storage::first_id(&(**(__zr_key_22).inner).b), 1)];
        __zr_order_24.sort_unstable();
        for (_, index) in __zr_order_24 {
            match index {
                0 => __zr_held_21 = ::std::option::Option::Some(match crate::zr_rt::Storage::lock(&(**(__zr_key_20).inner).a, "p.a", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_19 }),
                1 => __zr_held_23 = ::std::option::Option::Some(match crate::zr_rt::Storage::lock(&(**(__zr_key_22).inner).b, "p.b", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_19 }),
                _ => unreachable!(),
            }
        }
        let mut __zr_lock_25 = crate::zr_rt::SharedGuard::new(__zr_held_21.unwrap());
        let __zr_locked_26 = &mut *__zr_lock_25;
        let mut __zr_lock_27 = crate::zr_rt::SharedGuard::new(__zr_held_23.unwrap());
        let __zr_locked_28 = &mut *__zr_lock_27;
        {
            (*__zr_locked_26) += 8;
            (*__zr_locked_28) += 16;
        }
    };
    '__zr_acquire_29: {
        let __zr_key_30 = (p).clone();
        let __zr_held_31 = match crate::zr_rt::Storage::lock(&(**(__zr_key_30).inner).a, "p.a", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_29 };
        let mut __zr_lock_32 = crate::zr_rt::SharedGuard::new(__zr_held_31);
        let __zr_locked_33 = &mut *__zr_lock_32;
        {
            (*__zr_locked_33) += 32;
        }
    };
    '__zr_acquire_34: {
        let __zr_key_35 = (p).clone();
        let __zr_held_36 = match crate::zr_rt::Storage::lock(&(**(__zr_key_35).inner).b, "p.b", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_34 };
        let mut __zr_lock_37 = crate::zr_rt::SharedGuard::new(__zr_held_36);
        let __zr_locked_38 = &mut *__zr_lock_37;
        {
            println!("{}", ((*__zr_locked_38)).clone());
        }
    };
    let (n, err) = (match '__zr_acquire_39: {
        let __zr_key_40 = (p).clone();
        let __zr_held_41 = match crate::zr_rt::Storage::lock(&(**(__zr_key_40).inner), "p", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(msg) => break '__zr_acquire_39 ::std::result::Result::Err(ZrError::from(msg)) };
        let mut __zr_lock_42 = crate::zr_rt::SharedGuard::new(__zr_held_41);
        let __zr_locked_43 = &mut *__zr_lock_42;
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_44: {
                break '__zr_blk_44 ((*__zr_locked_43).a).clone() + ((*__zr_locked_43).b).clone();
            }
        })
    } { ::std::result::Result::Ok(__zr_value_45) => (Some(__zr_value_45), None), ::std::result::Result::Err(__zr_error_46) => (None, Some(__zr_error_46)) });
    if (err).is_some() {
        crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
    }
    println!("{}", (n).unwrap());
}
