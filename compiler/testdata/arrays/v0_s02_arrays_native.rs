#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_arrays_native.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static {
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
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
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

#[derive(Clone)]
struct Holder {
    values: Vec<i32>,
}
pub(crate) struct __zr_pieces_0 {
    pub(crate) values: <Vec<i32> as crate::zr_rt::SharedValue>::Storage,
}
pub(crate) struct __zr_held_1<'a> {
    values: <<Vec<i32> as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::Held<'a>,
}
impl crate::zr_rt::SharedValue for Holder { type Storage = __zr_pieces_0; }
impl crate::zr_rt::Storage for __zr_pieces_0 {
    type Value = Holder;
    type Held<'a> = __zr_held_1<'a> where Self: 'a;
    const PIECES: usize = <<Vec<i32> as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::PIECES;
    fn new_at(mut value: Self::Value, next: &mut usize) -> Self {
        let Holder { values } = value;
        Self {
            values: crate::zr_rt::Storage::new_at(values, next),
        }
    }
    fn into_value(self) -> Self::Value {
        Holder { values: crate::zr_rt::Storage::into_value(self.values) }
    }
    fn first_id(&self) -> usize { crate::zr_rt::Storage::first_id(&self.values) }
    fn lock(&self, name: &'static str, explicit: bool) -> ::std::result::Result<Self::Held<'_>, ::std::string::String> {
        ::std::result::Result::Ok(__zr_held_1 {
            values: crate::zr_rt::Storage::lock(&self.values, name, explicit)?,
        })
    }
}
impl<'a> crate::zr_rt::Held for __zr_held_1<'a> {
    type Value = Holder;
    fn take(&mut self) -> Self::Value {
        Holder { values: crate::zr_rt::Held::take(&mut self.values) }
    }
    fn put(&mut self, mut value: Self::Value) {
        let Holder { values } = value;
        crate::zr_rt::Held::put(&mut self.values, values);
    }
}

fn mutate(values: &mut Vec<i32>) {
    { let __zr_tmp_4 = 6; let __zr_tmp_5 = 7; let __zr_tmp_6 = &mut (*(values)); __zr_tmp_6.extend([__zr_tmp_4, __zr_tmp_5]);  };
    {
        let __zr_tmp_7 = 8;
        let __zr_tmp_8 = (0) as usize;
        let _ = &((values)[__zr_tmp_8]);
        (values)[__zr_tmp_8] = __zr_tmp_7;
    }
    println!("exclusive {} {}", (values).capacity() >= ((values).len()), { let __zr_tmp_9 = &mut (*(values)); __zr_tmp_9.pop().expect("arreglo vacío: usa tryPop()") });
}

fn own(mut values: Vec<i32>) {
    { let __zr_tmp_10 = 10; let __zr_tmp_11 = &mut (values); __zr_tmp_11.push(__zr_tmp_10);  };
    println!("owned {}", { let __zr_tmp_12 = &mut (values); __zr_tmp_12.pop().expect("arreglo vacío: usa tryPop()") });
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut xs: Vec<i32> = ::std::vec::Vec::<i32>::with_capacity(5usize);
    println!("new {} {}", ((xs).len()), (xs).capacity() >= 5usize);
    let (empty, emptyErr) = (match { let __zr_tmp_13 = &mut (xs); __zr_tmp_13.pop().ok_or_else(|| ZrError::from(String::from("arreglo vacío: comprueba len()"))) } { ::std::result::Result::Ok(__zr_value_14) => (Some(__zr_value_14), None), ::std::result::Result::Err(__zr_error_15) => (None, Some(__zr_error_15)) });
    let (_, emptyStartErr) = (match { let __zr_tmp_16 = &mut (xs); (if __zr_tmp_16.is_empty() { None } else { Some(__zr_tmp_16.remove(0)) }).ok_or_else(|| ZrError::from(String::from("arreglo vacío: comprueba len()"))) } { ::std::result::Result::Ok(__zr_value_17) => (Some(__zr_value_17), None), ::std::result::Result::Err(__zr_error_18) => (None, Some(__zr_error_18)) });
    println!("empty {} {}", !(empty).is_some() && (emptyErr).is_some(), (emptyStartErr).is_some());
    { let __zr_tmp_19 = 1; let __zr_tmp_20 = &mut (xs); __zr_tmp_20.push(__zr_tmp_19);  };
    { let __zr_tmp_21 = 2; let __zr_tmp_22 = 3; let __zr_tmp_23 = &mut (xs); __zr_tmp_23.extend([__zr_tmp_21, __zr_tmp_22]);  };
    let ys: Vec<i32> = vec![4, 5];
    { let __zr_tmp_24 = &(ys); let __zr_tmp_25 = &mut (xs); __zr_tmp_25.extend_from_slice(__zr_tmp_24);  };
    println!("push {} {} {} source {}", ((xs).len()), (xs)[(0) as usize], (xs)[(4) as usize], ((ys).len()));
    let mut mixed: Vec<i32> = vec![1];
    { let __zr_tmp_26 = 2; let __zr_tmp_27 = &(ys); let __zr_tmp_28 = 6; let __zr_tmp_29 = &mut (mixed); __zr_tmp_29.push(__zr_tmp_26); __zr_tmp_29.extend_from_slice(__zr_tmp_27); __zr_tmp_29.push(__zr_tmp_28);  };
    println!("mixed {} {} {} {} {}", ((mixed).len()), (mixed)[(0) as usize], (mixed)[(1) as usize], (mixed)[(2) as usize], (mixed)[(4) as usize]);
    { let __zr_tmp_30 = (&(xs)).to_vec(); let __zr_tmp_31 = &mut (xs); __zr_tmp_31.extend(__zr_tmp_30);  };
    println!("self {} {}", ((xs).len()), (xs)[(5) as usize]);
    let oldCap: usize = (xs).capacity();
    { let __zr_tmp_32 = 30usize; let __zr_tmp_33 = &mut (xs); __zr_tmp_33.reserve(__zr_tmp_32);  };
    println!("reserve {} {}", (xs).capacity() >= ((xs).len()) + 30usize, (xs).capacity() >= oldCap);
    let before: usize = (xs).capacity();
    println!("pop {}", { let __zr_tmp_34 = &mut (xs); __zr_tmp_34.pop().expect("arreglo vacío: usa tryPop()") });
    println!("keeps {}", (xs).capacity() == before);
    let mut copy: Vec<i32> = (&(xs)).to_vec();
    {
        let __zr_tmp_35 = 99;
        let __zr_tmp_36 = (0) as usize;
        let _ = &((copy)[__zr_tmp_36]);
        (copy)[__zr_tmp_36] = __zr_tmp_35;
    }
    { let __zr_tmp_37 = 9; let __zr_tmp_38 = &mut (copy); __zr_tmp_38.push(__zr_tmp_37);  };
    println!("clone {} {} {}", (xs)[(0) as usize], (copy)[(0) as usize], ((copy).len()) == ((xs).len()) + 1usize);
    { let __zr_tmp_39 = &mut (xs); __zr_tmp_39.clear();  };
    let (_, clearErr) = (match { let __zr_tmp_40 = &mut (xs); __zr_tmp_40.pop().ok_or_else(|| ZrError::from(String::from("arreglo vacío: comprueba len()"))) } { ::std::result::Result::Ok(__zr_value_41) => (Some(__zr_value_41), None), ::std::result::Result::Err(__zr_error_42) => (None, Some(__zr_error_42)) });
    println!("clear {} {} {}", ((xs).len()), (xs).capacity() == before, (clearErr).is_some());
    let mut filled: Vec<i32> = { let __zr_tmp_43 = 3usize; let __zr_tmp_44 = 4; vec![__zr_tmp_44; __zr_tmp_43] };
    println!("fill {} {} {}", ((filled).len()), (filled)[(0) as usize], (filled)[(2) as usize]);
    let filledZero: Vec<i32> = { let __zr_tmp_45 = 0usize; let __zr_tmp_46 = 9; vec![__zr_tmp_46; __zr_tmp_45] };
    println!("zero {} {}", ((filledZero).len()), (filledZero).capacity() >= ((filledZero).len()));
    mutate(&mut filled);
    println!("after {} {}", (filled)[(0) as usize], ((filled).len()));
    own(vec![1]);
    let mut holder: Holder = Holder { values: vec![1] };
    { let __zr_tmp_47 = 2; let __zr_tmp_48 = 3; let __zr_tmp_49 = &mut (holder.values); __zr_tmp_49.extend([__zr_tmp_47, __zr_tmp_48]);  };
    { let __zr_tmp_50 = 10usize; let __zr_tmp_51 = &mut (holder.values); __zr_tmp_51.reserve(__zr_tmp_50);  };
    println!("field {} {}", ((holder.values).len()), { let __zr_tmp_52 = &mut (holder.values); __zr_tmp_52.pop().expect("arreglo vacío: usa tryPop()") });
    let shared: crate::zr_rt::Shared<Holder> = crate::zr_rt::Shared::new(Holder { values: ::std::vec::Vec::<i32>::with_capacity(8usize) });
    '__zr_acquire_53: {
        let __zr_key_54 = (shared).clone();
        let __zr_held_55 = match crate::zr_rt::Storage::lock(&(**(__zr_key_54).inner), "shared", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_53 };
        let mut __zr_lock_56 = crate::zr_rt::SharedGuard::new(__zr_held_55);
        let __zr_locked_57 = &mut *__zr_lock_56;
        {
            println!("shared {}", ((*__zr_locked_57).values).capacity() >= 8usize);
        }
    };
}
