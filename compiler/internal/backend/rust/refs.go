package rust

import (
	"fmt"
	"github.com/my-rv/zeruleang/internal/ir"
	"sort"
	"strings"
)

type sharedGuard struct {
	Access *ir.SharedAccess
	Name   string
}

func sharedPath(a *ir.SharedAccess) string {
	var p []string
	for _, f := range a.Fields {
		p = append(p, f.Name)
	}
	return strings.Join(p, ".")
}
func sameSharedKey(a, b ir.Expr) bool { return ir.SameSharedKey(a, b) }
func (e *emitter) sharedHeld(a *ir.SharedAccess) (string, bool) {
	return e.sharedHeldMode(a, false)
}
func (e *emitter) sharedHeldMode(a *ir.SharedAccess, mutable bool) (string, bool) {
	view, prefix := "", -1
	for parent, name := range e.disposableViews {
		if p, ok := parent.(*ir.SharedAccess); ok && sameSharedKey(p.Key, a.Key) && len(a.Fields) > len(p.Fields) && len(p.Fields) > prefix {
			match := true
			for i, f := range p.Fields {
				if f != a.Fields[i] {
					match = false
					break
				}
			}
			if match {
				view, prefix = name, len(p.Fields)
			}
		}
	}
	if prefix >= 0 {
		return e.sharedFieldPlace(view, a, prefix, mutable), true
	}

	p := sharedPath(a)
	for i := len(e.sharedLocks) - 1; i >= 0; i-- {
		g := e.sharedLocks[i]
		gp := sharedPath(g.Access)
		if sameSharedKey(a.Key, g.Access.Key) && (gp == "" || gp == p || strings.HasPrefix(p, gp+".")) {
			return e.sharedFieldPlace("(*"+g.Name+")", a, len(g.Access.Fields), mutable), true
		}
	}
	return "", false
}
func (e *emitter) sharedFieldPlace(base string, a *ir.SharedAccess, start int, mutable bool) string {
	owner := a.Key.Type().(*ir.Ref).Elem
	for i, field := range a.Fields {
		if i >= start {
			base = e.fieldPlace(base, owner, field, mutable)
		}
		owner = field.Type
	}
	return base
}
func (e *emitter) sharedProjection(a *ir.SharedAccess) string {
	projection := "(**(" + e.expr(a.Key, natural) + ").inner)"
	for _, f := range a.Fields {
		projection += "." + ident(f.Name)
	}
	return "&" + projection
}
func (e *emitter) sharedLabel(a *ir.SharedAccess) string {
	name := "ref"
	if v, ok := a.Key.(*ir.VarRef); ok {
		name = v.Var.Name
	}
	if p := sharedPath(a); p != "" {
		name += "." + p
	}
	return quote(name)
}
func (e *emitter) sharedAcquire(a *ir.SharedAccess) string {
	return "crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(" + e.sharedProjection(a) + ", " + e.sharedLabel(a) + "))"
}
func (e *emitter) sharedPlace(a *ir.SharedAccess, mutable bool) string {
	if p, ok := e.sharedHeldMode(a, mutable); ok {
		return p
	}
	return "(*" + e.sharedAcquire(a) + ")"
}

func sharedBase(x ir.Expr) *ir.SharedAccess {
	switch x := x.(type) {
	case *ir.Call:
		if x.Func.ReturnBorrow != nil && x.Func.ReturnBorrow.Mutable {
			return sharedBase(x.Receiver)
		}
	case *ir.SharedAccess:
		return x
	case *ir.Index:
		return sharedBase(x.X)
	case *ir.FieldRef:
		return sharedBase(x.X)
	}
	return nil
}

// Keep implicit guards inside the operation that borrows them. In particular,
// two indexed reads in one expression must not retain two overlapping guards.
func (e *emitter) withShared(a *ir.SharedAccess, body func()) {
	if _, held := e.sharedHeld(a); held {
		body()
		return
	}
	e.line("{")
	e.ind++
	key := &ir.Var{Name: e.fresh("access_key"), Type: a.Key.Type()}
	e.line("let %s = (%s).clone();", key.Name, e.expr(a.Key, natural))
	access := *a
	access.Key = &ir.VarRef{Var: key}
	guard, view := e.fresh("access"), e.fresh("borrow")
	e.line("let mut %s = %s;", guard, e.sharedAcquire(&access))
	e.line("let %s = &mut *%s;", view, guard)
	old := e.sharedLocks
	e.sharedLocks = append(append([]sharedGuard{}, old...), sharedGuard{a, view})
	priorAsync := e.async
	e.async = false
	body()
	e.async = priorAsync
	e.sharedLocks = old
	e.ind--
	e.line("}")
}

func (e *emitter) sharedRead(x ir.Expr, a *ir.SharedAccess, c ctx) string {
	code := e.buffered(func() {
		e.withShared(a, func() {
			value := e.fresh("read")
			e.line("let %s = %s;", value, e.expr(x, owned))
			e.line("%s", value)
		})
	})
	return e.valueAdapt(strings.TrimSpace(code), x.Type(), c)
}
func (e *emitter) sharedValue(a *ir.SharedAccess, c ctx) string {
	var code string
	if p, ok := e.sharedHeld(a); ok {
		code = "(" + p + ").clone()"
	} else {
		key := &ir.Var{Name: e.fresh("read_key"), Type: a.Key.Type()}
		copy := *a
		copy.Key = &ir.VarRef{Var: key}
		code = "{ let " + key.Name + " = (" + e.expr(a.Key, natural) + ").clone(); let guard = " + e.sharedAcquire(&copy) + "; let value = (*guard).clone(); value }"
	}
	if a.Type() == ir.String {
		return adapt(code, c, true)
	}
	if c == view && !ir.IsCopy(a.Type()) {
		return "&(" + code + ")"
	}
	return code
}
func (e *emitter) lockValue(l *ir.Lock, c ctx) string {
	code := e.buffered(func() {
		exit := e.fresh("acquire")
		e.line("'%s: {", exit)
		e.ind++
		type lockTarget struct {
			access *ir.SharedAccess
			proj   string
			held   string
		}
		var targets []lockTarget
		for _, a := range l.Accesses {
			covered := false
			path := sharedPath(a)
			for _, parent := range l.Accesses {
				prefix := sharedPath(parent)
				if parent != a && sameSharedKey(a.Key, parent.Key) && (prefix == "" && path != "" || strings.HasPrefix(path, prefix+".")) {
					covered = true
					break
				}
			}
			if covered {
				continue
			}
			// Retain the key even when the body moves the source key to a task.
			key := &ir.Var{Name: e.fresh("key"), Type: a.Key.Type()}
			e.line("let %s = (%s).clone();", key.Name, e.expr(a.Key, natural))
			access := *a
			access.Key = &ir.VarRef{Var: key}
			targets = append(targets, lockTarget{a, e.sharedProjection(&access), e.fresh("held")})
		}
		acquire := func(t lockTarget) string {
			return "crate::zr_rt::Storage::lock(" + t.proj + ", " + e.sharedLabel(t.access) + ", true)"
		}
		failed := "::std::result::Result::Err(_) => break '" + exit
		if l.Value {
			failed = "::std::result::Result::Err(msg) => break '" + exit + " ::std::result::Result::Err(" + e.basicError("msg") + ")"
		}
		held := func(t lockTarget) string {
			return "match " + acquire(t) + " { ::std::result::Result::Ok(held) => held, " + failed + " }"
		}
		if len(targets) == 1 {
			t := targets[0]
			e.line("let %s = %s;", t.held, held(t))
		} else {
			order := e.fresh("order")
			var entries []string
			for i, t := range targets {
				e.line("let mut %s = ::std::option::Option::None;", t.held)
				entries = append(entries, fmt.Sprintf("(crate::zr_rt::Storage::first_id(%s), %d)", t.proj, i))
			}
			e.line("let mut %s = [%s];", order, strings.Join(entries, ", "))
			e.line("%s.sort_unstable();", order)
			e.line("for (_, index) in %s {", order)
			e.ind++
			e.line("match index {")
			e.ind++
			for i, t := range targets {
				e.line("%d => %s = ::std::option::Option::Some(%s),", i, t.held, held(t))
			}
			e.line("_ => unreachable!(),")
			e.ind--
			e.line("}")
			e.ind--
			e.line("}")
		}
		old := e.sharedLocks
		e.sharedLocks = append([]sharedGuard{}, old...)
		for _, t := range targets {
			held := t.held
			if len(targets) > 1 {
				held += ".unwrap()"
			}
			guard, view := e.fresh("lock"), e.fresh("locked")
			e.line("let mut %s = crate::zr_rt::SharedGuard::new(%s);", guard, held)
			e.line("let %s = &mut *%s;", view, guard)
			e.sharedLocks = append(e.sharedLocks, sharedGuard{t.access, view})
		}
		priorAsync := e.async
		e.async = false // Even rescue must use a synchronous catch while holding a guard.
		if l.Value {
			e.line("::std::result::Result::<_, %s>::Ok({", e.errorName())
			e.ind++
			e.rescueValue(l.Body, l.T, l.Label)
			e.ind--
			e.line("})")
		} else {
			e.stmt(l.Body)
		}
		e.async = priorAsync
		e.sharedLocks = old
		e.ind--
		e.line("}")
	})
	return e.valueAdapt(strings.TrimSpace(code), l.Type(), c)
}
func (e *emitter) refSupport() {
	e.runtimeLines(refRuntime)
	if e.usesText {
		for _, name := range []string{"Utf16", "Utf32"} {
			e.line("impl SharedValue for crate::"+e.textModule+"::%s { type Storage = Leaf<Self>; }", name)
		}
	}
	if e.usesIterator {
		for _, suffix := range []string{"Iterator", "Iterable", "Traversal"} {
			e.line("impl<T: 'static> SharedValue for crate::%s%s<T> { type Storage = Leaf<Self>; }", e.iteratorRuntime, suffix)
		}
	}
	if e.usesResult {
		e.line("impl<T, E> SharedValue for ::std::result::Result<T, E> { type Storage = Leaf<Self>; }")
	}
	if e.usesTasks {
		e.line("impl<T> SharedValue for Task<T> { type Storage = Leaf<Self>; }")
	}
	if e.usesYield {
		e.line("impl<'a, T> SharedValue for Yield<'a, T> { type Storage = Leaf<Self>; }")
	}
	var arities []int
	for n := range e.sharedTuples {
		arities = append(arities, n)
	}
	sort.Ints(arities)
	for _, n := range arities {
		var names []string
		for i := 0; i < n; i++ {
			names = append(names, fmt.Sprintf("T%d", i))
		}
		args := strings.Join(names, ", ")
		e.line("impl<%s> SharedValue for (%s,) { type Storage = Leaf<Self>; }", args, args)
	}

}

const refRuntime = `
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

`

// Calls release their implicit guards when the call returns, rather than at the
// end of the enclosing statement (which can contain another call on the key).
func (e *emitter) sharedCall(call *ir.Call, c ctx) (string, bool) {
	var accesses []*ir.SharedAccess
	add := func(x ir.Expr) {
		if a := sharedBase(x); a != nil {
			if _, held := e.sharedHeld(a); !held {
				for i := 0; i < len(accesses); {
					prior := accesses[i]
					if sameSharedKey(a.Key, prior.Key) {
						p, q := sharedPath(a), sharedPath(prior)
						if q == "" || q == p || strings.HasPrefix(p, q+".") {
							return
						}
						if p == "" || strings.HasPrefix(q, p+".") {
							accesses = append(accesses[:i], accesses[i+1:]...)
							continue
						}
					}
					i++
				}
				accesses = append(accesses, a)
			}
		}
	}
	add(call.Receiver)
	for i, arg := range call.Args {
		if call.Func.Params[i].Mode != "*" && (call.Func.Params[i].Generic || !ir.IsCopy(arg.Type()) || arg.Type().Kind() == ir.KStruct) {
			add(arg)
		}
	}
	if len(accesses) == 0 {
		return "", false
	}
	code := e.buffered(func() {
		e.line("{")
		e.ind++
		old := e.sharedLocks
		e.sharedLocks = append([]sharedGuard{}, old...)
		for _, a := range accesses {
			if _, held := e.sharedHeld(a); held {
				continue
			}
			n := e.fresh("access")
			access := a
			if _, ok := a.Key.(*ir.VarRef); !ok {
				key := &ir.Var{Name: e.fresh("key"), Type: a.Key.Type()}
				e.line("let %s = %s;", key.Name, "("+e.expr(a.Key, natural)+").clone()")
				copy := *a
				copy.Key = &ir.VarRef{Var: key}
				access = &copy
			}
			e.line("let mut %s = %s;", n, e.sharedAcquire(access))
			view := e.fresh("borrow")
			e.line("let %s = &mut *%s;", view, n)
			e.sharedLocks = append(e.sharedLocks, sharedGuard{a, view})
		}
		priorAsync := e.async
		e.async = false
		if c == discarded && call.Func.ReturnBorrow != nil && call.Func.ReturnBorrow.Mutable {
			e.line("%s;", e.expr(call, discarded))
		} else {
			e.line("%s", e.expr(call, owned))
		}
		e.async = priorAsync
		e.sharedLocks = old
		e.ind--
		e.line("}")
	})
	return e.valueAdapt(strings.TrimSpace(code), call.Type(), c), true
}
