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
func (e *emitter) sharedAcquire(a *ir.SharedAccess) string {
	p := sharedPath(a)
	projection := "(**(" + e.expr(a.Key, natural) + ").inner)"
	for _, f := range a.Fields {
		projection += "." + ident(f.Name)
	}
	name := "ref"
	if v, ok := a.Key.(*ir.VarRef); ok {
		name = v.Var.Name
	}
	if p != "" {
		name += "." + p
	}
	return "crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&" + projection + ", " + quote(name) + "))"
}
func (e *emitter) sharedPlace(a *ir.SharedAccess, mutable bool) string {
	if p, ok := e.sharedHeldMode(a, mutable); ok {
		return p
	}
	return "(*" + e.sharedAcquire(a) + ")"
}

func sharedBase(x ir.Expr) *ir.SharedAccess {
	switch x := x.(type) {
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
		e.line("{")
		e.ind++
		n := e.fresh("lock")
		// The guard retains its own key even when the source key moves to a task.
		key := &ir.Var{Name: e.fresh("key"), Type: l.Access.Key.Type()}
		e.line("let %s = (%s).clone();", key.Name, e.expr(l.Access.Key, natural))
		access := *l.Access
		access.Key = &ir.VarRef{Var: key}
		e.line("let mut %s = %s;", n, e.sharedAcquire(&access))
		view := e.fresh("locked")
		e.line("let %s = &mut *%s;", view, n)
		old := e.sharedLocks
		e.sharedLocks = append(append([]sharedGuard{}, old...), sharedGuard{l.Access, view})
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
	for _, line := range strings.Split(strings.TrimSpace(refRuntime), "\n") {
		e.line("%s", line)
	}
	if e.usesText {
		for _, name := range []string{"Utf16", "Utf32"} {
			e.line("impl SharedValue for crate::"+e.textModule+"::%s { type Storage = Leaf<Self>; }", name)
		}
	}
	if e.usesIterator {
		for _, suffix := range []string{"Iterator", "Iterable"} {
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
		e.line("%s", e.expr(call, owned))
		e.async = priorAsync
		e.sharedLocks = old
		e.ind--
		e.line("}")
	})
	return e.valueAdapt(strings.TrimSpace(code), call.Type(), c), true
}
