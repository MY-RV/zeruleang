package rust

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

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

func (e *emitter) refSupport() {
	e.runtimeLines(refRuntime)
	e.runtimeLines(lockRuntime)
	if e.usesAtomic {
		e.line("impl<T: ::zrrt::atomic::Value> SharedValue for ::zrrt::atomic::Atomic<T> { type Storage = Leaf<Self>; }")
	}
	if e.needsZrrt {
		e.line("impl<T> SharedValue for ::zrrt::pointer::Ptr<T> { type Storage = Leaf<Self>; }")
	}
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
	for _, n := range e.sharedTuples {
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
`
