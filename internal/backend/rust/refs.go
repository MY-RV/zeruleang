package rust

import (
	"github.com/my-rv/zeruleang/internal/ir"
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
func sharedPieces(t ir.Type) []string {
	var paths []string
	var walk func(ir.Type, string)
	walk = func(t ir.Type, p string) {
		if st, ok := t.(*ir.Struct); ok && len(st.Fields) > 0 {
			for _, f := range st.Fields {
				n := f.Name
				if p != "" {
					n = p + "." + n
				}
				walk(f.Type, n)
			}
			return
		}
		paths = append(paths, p)
	}
	walk(t, "")
	return paths
}
func sameSharedKey(a, b ir.Expr) bool { return ir.SameSharedKey(a, b) }
func (e *emitter) sharedHeld(a *ir.SharedAccess) (string, bool) {
	p := sharedPath(a)
	for i := len(e.sharedLocks) - 1; i >= 0; i-- {
		g := e.sharedLocks[i]
		gp := sharedPath(g.Access)
		if sameSharedKey(a.Key, g.Access.Key) && (gp == "" || gp == p || strings.HasPrefix(p, gp+".")) {
			suffix := strings.TrimPrefix(p, gp)
			suffix = strings.TrimPrefix(suffix, ".")
			out := "(*" + g.Name + ")"
			if suffix != "" {
				for _, part := range strings.Split(suffix, ".") {
					out += "." + ident(part)
				}
			}
			return out, true
		}
	}
	return "", false
}
func (e *emitter) sharedAcquire(a *ir.SharedAccess) string {
	p := sharedPath(a)
	projection := "p"
	if len(a.Fields) > 0 {
		projection = "::std::ptr::addr_of_mut!((*p)"
		for _, f := range a.Fields {
			projection += "." + ident(f.Name)
		}
		projection += ")"
	}
	name := "ref"
	if v, ok := a.Key.(*ir.VarRef); ok {
		name = v.Var.Name
	}
	if p != "" {
		name += "." + p
	}
	return "unsafe { (" + e.expr(a.Key, natural) + ").project(" + quote(p) + ", |p| " + projection + ", " + quote(name) + ") }"
}
func (e *emitter) sharedPlace(a *ir.SharedAccess) string {
	if p, ok := e.sharedHeld(a); ok {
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
			e.rescueValue(l.Body, l.T, l.Label)
		} else {
			e.stmt(l.Body)
		}
		e.async = priorAsync
		e.sharedLocks = old
		e.ind--
		e.line("}")
	})
	return e.valueAdapt(strings.TrimSpace(code), l.T, c)
}
func (e *emitter) refSupport() {
	for _, line := range strings.Split(strings.TrimSpace(refRuntime), "\n") {
		e.line("%s", line)
	}
}

const refRuntime = `
// Shared storage is reachable only through generated projections. Each leaf field
// has its own mutex; aggregate projections lock every descendant in field order.
// Arrays, optional payloads and nested keys are indivisible leaves. A projection
// uses addr_of_mut!, never a temporary reference to an unlocked aggregate.
pub(crate) struct Shared<T> { inner: ::std::sync::Arc<SharedInner<T>> }
struct SharedInner<T> {
    value: ::std::cell::UnsafeCell<T>,
    locks: Vec<PieceLock>,
}
struct PieceLock { path: &'static str, mutex: ::std::sync::Mutex<()>, #[cfg(debug_assertions)] id: usize }
// All reads and writes hold exclusive piece mutexes. No access to T is exposed
// without these guards, so T needs Send, not Sync, to move between execution lanes.
unsafe impl<T: Send> Send for SharedInner<T> {}
unsafe impl<T: Send> Sync for SharedInner<T> {}
impl<T> Clone for Shared<T> { fn clone(&self) -> Self { Self { inner: self.inner.clone() } } }
impl<T> Shared<T> {
    pub(crate) fn new(value: T, pieces: &[&'static str]) -> Self {
        let locks = pieces.iter().map(|&path| PieceLock {
            path,
            mutex: ::std::sync::Mutex::new(()),
            #[cfg(debug_assertions)] id: NEXT_PIECE.fetch_add(1, ::std::sync::atomic::Ordering::Relaxed),
        }).collect();
        Self { inner: ::std::sync::Arc::new(SharedInner { value: ::std::cell::UnsafeCell::new(value), locks }) }
    }
    // SAFETY: compiler supplies the field route matching the projection. Routes
    // are matched against the concrete allocation, including generic payloads.
    // It never projects outside the allocation, retains the guard across await,
    // or returns a reference after the guard drops. The Arc borrow keeps storage
    // alive; MutexGuard makes this guard non-Send. Nested projections reuse an
    // existing guard only when the checker proves that its route contains them.
    pub(crate) unsafe fn project<U>(&self, path: &str, project: impl FnOnce(*mut T) -> *mut U, name: &'static str) -> SharedGuard<'_, U> {
        let mut held = Vec::new();
        for piece in &self.inner.locks {
            if path.is_empty() || piece.path == path || piece.path.strip_prefix(path).is_some_and(|rest| rest.starts_with('.')) {
                held.push(piece.acquire(name));
            }
        }
        assert!(!held.is_empty(), "proyección compartida sin candado");
        SharedGuard { pointer: project(self.inner.value.get()), _held: held, _life: ::std::marker::PhantomData }
    }
}
pub(crate) struct SharedGuard<'a, T> {
    pointer: *mut T,
    _held: Vec<PieceGuard<'a>>,
    _life: ::std::marker::PhantomData<&'a mut T>,
}
impl<T> ::std::ops::Deref for SharedGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T { unsafe { &*self.pointer } }
}
impl<T> ::std::ops::DerefMut for SharedGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T { unsafe { &mut *self.pointer } }
}
struct PieceGuard<'a> { _held: ::std::sync::MutexGuard<'a, ()>, #[cfg(debug_assertions)] id: usize }
impl PieceLock {
    fn acquire(&self, name: &'static str) -> PieceGuard<'_> {
        #[cfg(debug_assertions)] before_piece(self.id, name);
        let held = self.mutex.lock().unwrap_or_else(|e| e.into_inner());
        #[cfg(debug_assertions)] acquired_piece(self.id, name);
        PieceGuard { _held: held, #[cfg(debug_assertions)] id: self.id }
    }
}
#[cfg(debug_assertions)]
impl Drop for PieceGuard<'_> {
    fn drop(&mut self) { graph().lock().unwrap_or_else(|e| e.into_inner()).owners.remove(&self.id); }
}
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
    let mut chain = format!("deadlock: tarea {} espera candado {} ({})", me, id, name);
    while let Some(&(owner, held_name)) = g.owners.get(&next) {
        chain.push_str(&format!("; candado {} ({}) pertenece a tarea {}", next, held_name, owner));
        if owner == me { g.waits.remove(&me); drop(g); panic!("{}", chain); }
        match g.waits.get(&owner) { Some(&(lock, waiting_name)) => { next = lock; chain.push_str(&format!(" que espera candado {} ({})", lock, waiting_name)); }, None => break }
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
