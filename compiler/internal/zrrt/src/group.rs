//! Una ronda toma las palabras en orden físico o devuelve el prefijo entero
//! antes de esperar. La evaluación y el orden de los préstamos son de zer.

#[path = "condition.rs"]
mod condition;
#[path = "active.rs"]
mod active;
pub use active::{ActiveLock, Batch, Options, dynamic, dynamic_async};

use super::{Acquired, Acquisition, Held, Mode, RefLock, Seen, Source, WordPermit, WriteLock};
use crate::{lock, lock_word::LockWord, task};
use std::cell::{OnceCell, RefCell};
use std::collections::BTreeMap;
use std::ops::Deref;
use std::rc::Weak;
use std::sync::Arc;

#[doc(hidden)]
#[derive(Clone, Copy, Default)]
pub struct LockOptions<'a> {
    pub immediate: bool,
    pub poisoned_error: bool,
    pub token: Option<&'a LockToken>,
}

// El número no contiene direcciones ni da acceso por sí solo. Solo la tarea
// que emitió el token puede resolverlo, mientras siga registrado su permiso.
#[doc(hidden)]
#[derive(Debug, Eq, PartialEq)]
pub struct LockToken(u64);

struct Record {
    task: Arc<task::Task>,
    parent: Option<u64>,
    words: BTreeMap<usize, Share>,
}

struct Share {
    mode: Mode,
    acquired: Weak<Acquisition>,
    identity: Identity,
}

enum Identity {
    Box(u64),
    Bare(Arc<lock::Bare>),
}

thread_local! {
    // Con permiso no hay suspensión ni cambio de hilo. La identidad de
    // tarea distingue dos fibras que se ejecutan en el mismo trabajador.
    static TOKENS: RefCell<BTreeMap<u64, Record>> = RefCell::default();
}

const STALE: &str = "token de lock vencido o de otra tarea";

impl LockToken {
    fn with_chain<R>(&self, f: impl FnOnce(&[&Record]) -> R) -> Result<R, &'static str> {
        TOKENS.with(|table| {
            let table = table.borrow();
            let task = task::current();
            let mut chain = Vec::new();
            let mut next = Some(self.0);
            while let Some(t) = next {
                let rec = table.get(&t).ok_or(STALE)?;
                if !Arc::ptr_eq(&rec.task, &task) {
                    return Err(STALE);
                }
                chain.push(rec);
                next = rec.parent;
            }
            Ok(f(&chain))
        })
    }
}

#[derive(Clone)]
enum Word<'a> {
    Shared(&'a LockWord, u64),
    Bare(Arc<lock::Bare>),
    Frozen,
}

#[doc(hidden)]
#[derive(Clone)]
pub struct Target<'a> {
    word: Word<'a>,
    mode: Mode,
}

impl Target<'_> {
    // El revisor mantiene vivo el lugar. Un entero solo identifica una
    // palabra de la tabla, nunca permite obtener un préstamo de una caja.
    pub fn address(addr: usize) -> Self {
        if let Some(key) = crate::global::key_at(addr) {
            return key.__zr_target();
        }
        Self { word: Word::Bare(Arc::new(lock::bare(addr))), mode: Mode::Write }
    }

    pub fn __zr_local(self, scope: &lock::Local) -> Self {
        if let Word::Bare(entry) = &self.word {
            scope.track(entry);
        }
        self
    }

    fn word(&self) -> &LockWord {
        match &self.word {
            Word::Shared(word, _) => word,
            Word::Bare(entry) => entry.word(),
            Word::Frozen => unreachable!("un destino congelado no entra en la ronda"),
        }
    }

    fn id(&self) -> usize {
        self.word() as *const LockWord as usize
    }

    fn share(&self, chain: &[&Record]) -> Result<Option<WordPermit<'_>>, &'static str> {
        // Cuenta el permiso más cercano. Una lectura intermedia no
        // autoriza a recuperar la escritura de un antepasado.
        let Some(p) = chain.iter().find_map(|r| r.words.get(&self.id())) else {
            return Ok(None);
        };
        match (&self.word, &p.identity) {
            (Word::Shared(_, a), Identity::Box(b)) if a == b => {}
            (Word::Bare(a), Identity::Bare(b)) if std::ptr::eq(a.word(), b.word()) => {}
            _ => return Err(STALE),
        }
        if p.mode == Mode::Read && self.mode == Mode::Write {
            return Err("no se puede subir un permiso de lectura a escritura");
        }
        let acquired = p.acquired.upgrade().ok_or(STALE)?;
        Ok(Some(WordPermit {
            word: self.word(), mode: self.mode, acquired: Acquired::Shared(acquired), own: false,
        }))
    }
}

// La vista congelada viene de la manija. Solo una caja mutable debe
// conservar un préstamo dinámico de la palabra que tomó el grupo.
#[doc(hidden)]
pub enum GroupRead<'a, T> {
    Shared(Seen<'a, T>),
    Frozen(&'a T),
}

impl<T> Deref for GroupRead<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        match self {
            Self::Shared(value) => value,
            Self::Frozen(value) => value,
        }
    }
}

impl<T> RefLock<T> {
    pub fn __zr_target(&self) -> Target<'_> {
        let word = match &self.0 {
            Source::Shared(b) => Word::Shared(&b.word, b.1),
            Source::Frozen(_) => Word::Frozen,
        };
        Target { word, mode: Mode::Read }
    }

    pub fn __zr_get<'a>(&'a self, permit: &'a GroupPermit<'_>) -> GroupRead<'a, T> {
        match &self.0 {
            Source::Shared(b) => GroupRead::Shared(permit.find(&b.word).get(b)),
            Source::Frozen(b) => GroupRead::Frozen(b),
        }
    }
}

impl<T> WriteLock<T> {
    pub fn __zr_target(&self) -> Target<'_> {
        let b = self.boxed();
        Target { word: Word::Shared(&b.word, b.1), mode: Mode::Write }
    }

    pub fn __zr_get_mut<'a>(&'a self, permit: &'a GroupPermit<'_>) -> Held<'a, T> {
        let b = self.boxed();
        permit.find(&b.word).get_mut(b)
    }
}

/// Un hijo conserva el préstamo del token que lo autorizó.
///
/// ```compile_fail
/// use zrrt::refs::{Group, LockOptions, Ref};
/// let r = Ref::__zr_new(0);
/// let g = Group::new(vec![r.__zr_write().__zr_target()]);
/// let parent = g.__zr_lock().unwrap();
/// let h = Group::new(vec![r.__zr_read().__zr_target()])
///     .__zr_options(LockOptions { token: Some(parent.__zr_token()), ..Default::default() });
/// let child = h.__zr_lock().unwrap();
/// drop(parent);
/// drop(child);
/// ```
///
/// El permiso entero queda en la tarea y los préstamos no sobreviven a él.
///
/// ```compile_fail
/// use zrrt::refs::{Group, Ref};
/// let r = Ref::__zr_new(0);
/// let w = r.__zr_write();
/// let g = Group::new(vec![w.__zr_target()]);
/// let p = g.__zr_lock().unwrap();
/// let mut v = w.__zr_get_mut(&p);
/// drop(p);
/// *v = 3;
/// ```
#[doc(hidden)]
pub struct GroupPermit<'a> {
    held: Vec<WordPermit<'a>>,
    targets: &'a [Target<'a>],
    parent: Option<u64>,
    task: Arc<task::Task>,
    token: OnceCell<LockToken>,
}

impl Drop for GroupPermit<'_> {
    fn drop(&mut self) {
        // Retirar antes de soltar la primera palabra: el aviso puede
        // ejecutar código del usuario, incluso durante un pánico.
        if let Some(token) = self.token.get() {
            TOKENS.with(|table| table.borrow_mut().remove(&token.0));
        }
    }
}

impl GroupPermit<'_> {
    pub fn __zr_body(&self) -> super::Body<'_> {
        super::Body(&self.held, std::thread::panicking())
    }

    pub fn __zr_key(&self) -> LockKey<'_> {
        LockKey(self.targets.to_vec())
    }

    pub fn __zr_token(&self) -> &LockToken {
        assert!(task::is_current(&self.task), "permiso de otra tarea");
        self.token.get_or_init(|| {
            let token = LockToken(super::next_id());
            let words = self.targets.iter().zip(&self.held).map(|(t, p)| {
                let identity = match &t.word {
                    Word::Shared(_, id) => Identity::Box(*id),
                    Word::Bare(entry) => Identity::Bare(entry.clone()),
                    Word::Frozen => unreachable!(),
                };
                let Acquired::Shared(acquired) = &p.acquired else {
                    unreachable!("una portilla directa no entrega token");
                };
                let share = Share {
                    mode: p.mode,
                    acquired: std::rc::Rc::downgrade(acquired),
                    identity,
                };
                (t.id(), share)
            }).collect();
            let record = Record { task: self.task.clone(), parent: self.parent, words };
            TOKENS.with(|table| table.borrow_mut().insert(token.0, record));
            token
        })
    }

    fn find(&self, word: &LockWord) -> &WordPermit<'_> {
        let index = self.held.binary_search_by_key(
            &(word as *const LockWord as usize),
            |p| p.word as *const LockWord as usize,
        ).expect("permiso de otra caja");
        &self.held[index]
    }
}

/// Conservar el orden y los duplicados hasta la toma, incluso al combinar
/// varias llaves. La consulta y la limpieza no toman permisos.
///
/// ```compile_fail
/// use zrrt::refs::{LockKey, Ref};
/// let r = Ref::__zr_new(0);
/// let k = LockKey::__zr_keys(vec![r.__zr_read().__zr_target()]);
/// drop(r);
/// k.__zr_clear_poison();
/// ```
#[doc(hidden)]
pub struct LockKey<'a>(Vec<Target<'a>>);

impl<'a> LockKey<'a> {
    pub fn __zr_keys(mut targets: Vec<Target<'a>>) -> Self {
        targets.retain(|t| !matches!(t.word, Word::Frozen));
        Self(targets)
    }

    pub fn __zr_targets(&self) -> Vec<Target<'a>> {
        self.0.clone()
    }

    pub fn __zr_any_poisoned(&self) -> bool {
        self.0.iter().any(|t| t.word().poisoned())
    }

    pub fn __zr_clear_poison(&self) {
        for t in &self.0 {
            t.word().clear_poison();
        }
    }
}

#[doc(hidden)]
pub struct Group<'a> {
    targets: Vec<Target<'a>>,
    conflict: bool,
    options: LockOptions<'a>,
}

enum Round<'a> {
    Ready(GroupPermit<'a>),
    Wait(usize),
}

impl<'a> Group<'a> {
    pub fn new(mut targets: Vec<Target<'a>>) -> Self {
        targets.retain(|t| !matches!(t.word, Word::Frozen));
        targets.sort_unstable_by_key(Target::id);
        let conflict = targets.windows(2).any(|pair| {
            pair[0].id() == pair[1].id()
                && (pair[0].mode == Mode::Write || pair[1].mode == Mode::Write)
        });
        targets.dedup_by_key(|t| t.id());
        Self { targets, conflict, options: LockOptions::default() }
    }

    pub fn __zr_options(mut self, options: LockOptions<'a>) -> Self {
        self.options = options;
        self
    }

    fn round(&self, waited: Option<usize>, conditional: bool) -> Result<Round<'_>, &'static str> {
        if self.conflict {
            return Err("deadlock consigo misma");
        }
        // No mantener prestado el registro al soltar un prefijo fallido:
        // los despertadores pueden volver a entrar en el runtime.
        let mut attempt = condition::Attempt(GroupPermit {
            held: Vec::with_capacity(self.targets.len()),
            targets: &self.targets,
            parent: self.options.token.map(|t| t.0),
            task: task::current(),
            token: OnceCell::new(),
        });
        let route = attempt.0.task.route(
            !conditional && waited.is_none() && self.options.token.is_none() && !self.targets.is_empty(),
        );
        let held = &mut attempt.0.held;
        let mut take = |chain: &[&Record]| {
            for (i, t) in self.targets.iter().enumerate() {
                if let Some(shared) = t.share(chain)? {
                    held.push(shared);
                    continue;
                }
                let Some(permit) = WordPermit::try_take(
                    t.word(), t.mode, waited == Some(i), Some(route),
                )? else {
                    return if self.options.immediate {
                        Err("candado ocupado")
                    } else {
                        Ok(Some(i))
                    };
                };
                held.push(permit);
            }
            Ok(None)
        };
        let blocked = match self.options.token {
            Some(token) => token.with_chain(take)?,
            None => take(&[]),
        }?;
        Ok(match blocked {
            Some(index) => Round::Wait(index),
            None if self.options.poisoned_error && held.iter().any(|p| p.word.poisoned()) => {
                return Err("candado envenenado");
            }
            None => Round::Ready(attempt.accept()),
        })
    }

    pub fn __zr_lock(&self) -> Result<GroupPermit<'_>, &'static str> {
        let mut waited = None;
        let mut _queued = None;
        loop {
            let index = match self.round(waited, false)? {
                Round::Ready(permit) => return Ok(permit),
                Round::Wait(index) => index,
            };
            let t = &self.targets[index];
            // Al volver al mismo destino conserva su turno en la fila.
            let again = waited == Some(index);
            if !again {
                _queued = Some(t.word().queue(t.mode));
            }
            task::wait(t.word(), t.mode, again)?;
            waited = Some(index);
        }
    }

    pub async fn __zr_lock_async(&self) -> Result<GroupPermit<'_>, &'static str> {
        let mut waited = None;
        let mut _queued = None;
        loop {
            let index = match self.round(waited, false)? {
                Round::Ready(permit) => return Ok(permit),
                Round::Wait(index) => index,
            };
            let t = &self.targets[index];
            // Al volver al mismo destino conserva su turno en la fila.
            let again = waited == Some(index);
            if !again {
                _queued = Some(t.word().queue(t.mode));
            }
            task::wait_async(t.word(), t.mode, again).await?;
            waited = Some(index);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{refs::{IRef, Ref}, task::__zr_task};
    use std::future::Future;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    use std::task::{Context, Waker};

    // Simular una copia caducada desde el interior del runtime. El código
    // generado solo puede recibir el préstamo de __zr_token.
    fn saved(p: &GroupPermit<'_>) -> LockToken {
        LockToken(p.__zr_token().0)
    }

    fn immediate(token: Option<&LockToken>) -> LockOptions<'_> {
        LockOptions { token, immediate: true, ..Default::default() }
    }

    #[test]
    fn solo_marca_al_cruzar_el_cuerpo_y_antes_de_soltar() {
        let x = Ref::__zr_new(1);
        let y = Ref::__zr_new(2);
        let z = Ref::__zr_new(3);
        let alias = x.clone();
        let keys = LockKey::__zr_keys(vec![
            alias.__zr_read().__zr_target(), y.__zr_read().__zr_target(),
        ]);
        let g = Group::new(vec![
            x.__zr_write().__zr_target(), y.__zr_write().__zr_target(),
            z.__zr_read().__zr_target(),
        ]);
        let p = g.__zr_lock().unwrap();
        {
            let _body = p.__zr_body();
            assert!(catch_unwind(|| panic!("rescue interior")).is_err());
        }
        assert!(!keys.__zr_any_poisoned());
        assert!(catch_unwind(AssertUnwindSafe(|| {
            let _body = p.__zr_body();
            panic!("sale del cuerpo");
        })).is_err());
        assert!(p.__zr_key().__zr_any_poisoned());
        assert!(x.boxed().word.poisoned() && y.boxed().word.poisoned());
        assert!(!z.boxed().word.poisoned());
        drop(p);

        let strict = Group::new(keys.__zr_targets()).__zr_options(LockOptions {
            poisoned_error: true, ..Default::default()
        });
        assert_eq!(strict.__zr_lock().err(), Some("candado envenenado"));
        assert!(g.__zr_lock().is_ok());
        assert!(keys.__zr_any_poisoned());
        keys.__zr_clear_poison();
        assert!(!keys.__zr_any_poisoned());
        assert!(strict.__zr_lock().is_ok());
    }

    #[test]
    fn el_hijo_no_marca_ni_descarta_lo_prestado() {
        let x = Ref::__zr_new(1);
        let y = Ref::__zr_new(2);
        let outer = Group::new(vec![x.__zr_write().__zr_target()]);
        let parent = outer.__zr_lock().unwrap();
        let child = Group::new(vec![
            x.__zr_write().__zr_target(), y.__zr_write().__zr_target(),
        ]).__zr_options(immediate(Some(parent.__zr_token())));
        assert!(catch_unwind(AssertUnwindSafe(|| {
            let p = child.__zr_lock().unwrap();
            let _body = p.__zr_body();
            panic!("hijo");
        })).is_err());
        assert!(!parent.__zr_key().__zr_any_poisoned());
        assert!(y.boxed().word.poisoned());
        let strict = child.__zr_options(LockOptions {
            poisoned_error: true, ..immediate(Some(parent.__zr_token()))
        });
        assert_eq!(strict.__zr_lock().err(), Some("candado envenenado"));
        assert!(x.__zr_read().__zr_lock().is_err());
        assert_eq!(y.boxed().word.version(), 1);
        assert_eq!(x.boxed().word.version(), 0);
        drop(strict);
        drop(parent);
        assert_eq!(x.boxed().word.version(), 1);
        assert!(y.__zr_write().__zr_lock().is_ok());
    }

    // h17: una limpieza que entra durante otro fallo y termina bien.
    #[test]
    fn panico_previo_no_envenena() {
        struct Cleanup(Ref<i32>);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let p = self.0.__zr_write().__zr_lock().unwrap();
                let _body = p.__zr_body();
                *p.__zr_get_mut() = 1;
            }
        }
        let r = Ref::__zr_new(0);
        assert!(catch_unwind(AssertUnwindSafe(|| {
            let _cleanup = Cleanup(r.clone());
            panic!("ajeno");
        })).is_err());
        assert!(!r.boxed().word.poisoned());
        assert_eq!(*r.__zr_read().__zr_lock().unwrap().__zr_get(), 1);
    }

    #[test]
    fn inmediato_sin_fila_y_sin_retener_el_prefijo() {
        let a = Ref::__zr_new(0);
        let b = Ref::__zr_new(1);
        let (a, b) = if a.boxed().addr() < b.boxed().addr() { (a, b) } else { (b, a) };
        let group = Group::new(vec![a.__zr_write().__zr_target(), b.__zr_write().__zr_target()])
            .__zr_options(immediate(None));
        let read = b.__zr_read().__zr_lock().unwrap();
        let mut cx = Context::from_waker(Waker::noop());
        let mut attempt = Box::pin(__zr_task(group.__zr_lock_async()));
        assert!(matches!(attempt.as_mut().poll(&mut cx), std::task::Poll::Ready(Err(_))));
        assert_eq!(lock::waiting(&b.boxed().word), 0);
        assert!(a.__zr_write().__zr_lock().is_ok());
        let mut reader = Box::pin(__zr_task(b.__zr_read().__zr_lock_async()));
        assert!(matches!(reader.as_mut().poll(&mut cx), std::task::Poll::Ready(Ok(_))));
        drop(read);
        assert!(group.__zr_lock().is_ok());
    }

    #[test]
    fn inmediato_anidado_no_cede_el_turno_al_escritor() {
        let a = Ref::__zr_new(0);
        let b = Ref::__zr_new(1);
        let _writer = b.boxed().word.queue(Mode::Write);
        let read = Group::new(vec![b.__zr_read().__zr_target()])
            .__zr_options(immediate(None));
        assert!(read.__zr_lock().is_err());
        let _parent = a.__zr_write().__zr_lock().unwrap();
        assert!(read.__zr_lock().is_ok());
        assert_eq!(lock::waiting(&b.boxed().word), 0);
    }

    #[test]
    fn al_fallar_con_token_solo_se_suelta_el_prefijo_propio() {
        let x = Ref::__zr_new(0);
        let a = Ref::__zr_new(1);
        let b = Ref::__zr_new(2);
        let (a, b) = if a.boxed().addr() < b.boxed().addr() { (a, b) } else { (b, a) };
        let outer = Group::new(vec![x.__zr_write().__zr_target()]);
        let parent = outer.__zr_lock().unwrap();
        let child = Group::new(vec![
            x.__zr_write().__zr_target(), a.__zr_write().__zr_target(),
            b.__zr_read().__zr_target(),
        ]).__zr_options(immediate(Some(parent.__zr_token())));
        let mut cx = Context::from_waker(Waker::noop());
        let mut other = Box::pin(__zr_task(b.__zr_write().__zr_lock_async()));
        let std::task::Poll::Ready(Ok(busy)) = other.as_mut().poll(&mut cx) else {
            panic!("se esperaba la toma de b");
        };
        assert_eq!(child.__zr_lock().err(), Some("candado ocupado"));
        assert!(a.__zr_write().__zr_lock().is_ok());
        assert!(x.__zr_read().__zr_lock().is_err());
        drop(busy);
        *x.__zr_write().__zr_get_mut(&parent) += 1;
        // Lo escrito arriba se publica aunque el intento de abajo falle.
        assert_eq!(x.boxed().word.version(), 0);
        drop(child);
        drop(parent);
        assert_eq!(x.boxed().word.version(), 1);
        assert_eq!(a.boxed().word.version(), 1);
        assert_eq!(b.boxed().word.version(), 1);
    }

    #[test]
    fn el_token_comparte_solo_la_cadena_y_caduca_al_salir() {
        let x = Ref::__zr_new(0);
        let y = Ref::__zr_new(1);
        let z = Ref::__zr_new(2);
        let a = Ref::__zr_new(3);
        let b = Ref::__zr_new(4);
        let xyz = Group::new(vec![
            x.__zr_write().__zr_target(), y.__zr_write().__zr_target(),
            z.__zr_write().__zr_target(),
        ]);
        let parent = xyz.__zr_lock().unwrap();
        let token = &saved(&parent);
        let xab = Group::new(vec![
            x.__zr_write().__zr_target(), a.__zr_write().__zr_target(),
            b.__zr_write().__zr_target(),
        ]).__zr_options(immediate(Some(token)));
        fn send(_: impl Send) {}
        send(xab.__zr_lock_async());
        let child = xab.__zr_lock().unwrap();
        let child_token = saved(&child);
        let grandchild = Group::new(vec![y.__zr_write().__zr_target(), a.__zr_write().__zr_target()])
            .__zr_options(immediate(Some(&child_token)));
        assert!(grandchild.__zr_lock().is_ok());
        assert_eq!(xab.__zr_lock().err(), Some("deadlock consigo misma"));
        drop(child);
        assert_eq!(grandchild.__zr_lock().err(), Some(STALE));

        let mut cx = Context::from_waker(Waker::noop());
        let mut other = Box::pin(__zr_task(async {
            assert_eq!(xab.__zr_lock().err(), Some(STALE));
            assert!(a.__zr_write().__zr_lock().is_ok());
            assert!(b.__zr_write().__zr_lock().is_ok());
            assert!(x.boxed().try_lock(Mode::Read, false).unwrap().is_none());
        }));
        assert!(other.as_mut().poll(&mut cx).is_ready());
        drop(parent);
        let _again = xyz.__zr_lock().unwrap();
        assert_eq!(xab.__zr_lock().err(), Some(STALE));
        TOKENS.with(|table| assert!(table.borrow().is_empty()));
    }

    #[test]
    fn ni_subida_por_alias_ni_dos_prestamos_incompatibles() {
        let x = Ref::__zr_new(0);
        let alias = x.clone();
        let g = Group::new(vec![x.__zr_write().__zr_target()]);
        let parent = g.__zr_lock().unwrap();
        let token = &saved(&parent);
        let read = Group::new(vec![alias.__zr_read().__zr_target()])
            .__zr_options(immediate(Some(token)));
        let child = read.__zr_lock().unwrap();
        let upgrade = Group::new(vec![x.__zr_write().__zr_target()])
            .__zr_options(immediate(Some(child.__zr_token())));
        assert!(upgrade.__zr_lock().is_err());
        let value = x.__zr_write().__zr_get_mut(&parent);
        assert!(catch_unwind(AssertUnwindSafe(|| {
            drop(alias.__zr_read().__zr_get(&child));
        })).is_err());
        drop(value);
        let view = alias.__zr_read().__zr_get(&child);
        assert!(catch_unwind(AssertUnwindSafe(|| {
            drop(x.__zr_write().__zr_get_mut(&parent));
        })).is_err());
        // Aun si Rust destruye primero al padre, la vista conserva la
        // exclusión física. Su token, en cambio, ya no autoriza reentrar.
        drop(parent);
        assert_eq!(read.__zr_lock().err(), Some(STALE));
        let mut cx = Context::from_waker(Waker::noop());
        let mut other = Box::pin(__zr_task(async {
            assert!(x.boxed().try_lock(Mode::Read, false).unwrap().is_none());
        }));
        assert!(other.as_mut().poll(&mut cx).is_ready());
        assert_eq!(*view, 0);
        drop(view);
        drop(child);
        assert!(x.__zr_write().__zr_lock().is_ok());
    }

    #[test]
    fn token_sobre_una_direccion_suelta_y_un_grupo_vacio() {
        let outer = Group::new(vec![Target::address(1)]);
        let p = outer.__zr_lock().unwrap();
        let token = saved(&p);
        let empty = Group::new(vec![]).__zr_options(immediate(Some(&token)));
        let e = empty.__zr_lock().unwrap();
        let inner = Group::new(vec![Target::address(1)])
            .__zr_options(immediate(Some(e.__zr_token())));
        assert!(inner.__zr_lock().is_ok());
        drop(e);
        drop(p);
        assert_eq!(empty.__zr_lock().err(), Some(STALE));
        assert!(outer.__zr_lock().is_ok());
    }

    #[test]
    fn alias_lectores_y_escritores() {
        let a = Ref::__zr_new(1);
        let b = a.clone();
        let i = IRef::__zr_new(2);
        let g = Group::new(vec![
            a.__zr_read().__zr_target(),
            i.__zr_read().__zr_target(),
            b.__zr_read().__zr_target(),
        ]);
        let p = g.__zr_lock().unwrap();
        assert_eq!(p.held.len(), 1);
        let x = a.__zr_read().__zr_get(&p);
        let y = b.__zr_read().__zr_get(&p);
        assert!(std::ptr::eq(&*x, &*y));
        assert_eq!(*i.__zr_read().__zr_get(&p), 2);
        assert!(catch_unwind(AssertUnwindSafe(|| {
            drop(a.__zr_write().__zr_get_mut(&p));
        })).is_err());
        drop((x, y));
        drop(p);

        for target in [b.__zr_write().__zr_target(), b.__zr_read().__zr_target()] {
            let dup = Group::new(vec![a.__zr_write().__zr_target(), target]);
            assert!(dup.__zr_lock().is_err());
            assert!(a.__zr_write().__zr_lock().is_ok());
        }
    }

    #[test]
    fn una_direccion_suelta_no_da_acceso_a_una_caja() {
        let r = Ref::__zr_new(1);
        let addr = r.boxed().addr();
        let g = Group::new(vec![Target::address(addr)]);
        let same = Group::new(vec![Target::address(addr)]);
        let p = g.__zr_lock().unwrap();
        assert!(same.__zr_lock().is_err());
        assert!(catch_unwind(AssertUnwindSafe(|| {
            drop(r.__zr_write().__zr_get_mut(&p));
        })).is_err());
        drop(p);
        assert!(same.__zr_lock().is_ok());
    }

    #[test]
    fn el_ultimo_ocupado_no_retiene_el_prefijo_ni_suelta_al_padre() {
        let a = Ref::__zr_new(0);
        let b = Ref::__zr_new(0);
        let (a, b) = if a.boxed().addr() < b.boxed().addr() {
            (a, b)
        } else {
            (b, a)
        };
        let group = Group::new(vec![
            b.__zr_write().__zr_target(),
            a.__zr_write().__zr_target(),
        ]);
        let parent = b.__zr_write().__zr_lock().unwrap();
        assert!(group.__zr_lock().is_err());
        let mut cx = Context::from_waker(Waker::noop());
        let mut probe = Box::pin(__zr_task(async {
            assert!(a.boxed().try_lock(Mode::Write, false).unwrap().is_some());
            assert!(b.boxed().try_lock(Mode::Read, false).unwrap().is_none());
        }));
        assert!(probe.as_mut().poll(&mut cx).is_ready());
        assert!(b.__zr_read().__zr_lock().is_err());

        // Otra tarea se estaciona al llegar al último. La primera debe
        // poder tomar el prefijo incluso antes de reanudar la segunda.
        let mut attempt = Box::pin(__zr_task(async {
            let p = group.__zr_lock_async().await.unwrap();
            *a.__zr_write().__zr_get_mut(&p) += 1;
            *b.__zr_write().__zr_get_mut(&p) += 2;
        }));
        fn send(_: impl Send) {}
        send(group.__zr_lock_async());
        assert!(attempt.as_mut().poll(&mut cx).is_pending());
        assert_eq!(lock::waiting(&b.boxed().word), 1);
        assert!(a.boxed().try_lock(Mode::Write, false).unwrap().is_some());
        drop(parent);
        assert!(attempt.as_mut().poll(&mut cx).is_ready());
        let p = group.__zr_lock().unwrap();
        let x = a.__zr_write().__zr_get_mut(&p);
        assert_eq!(*x, 1);
        assert_eq!(*b.__zr_write().__zr_get_mut(&p), 2);
        assert!(catch_unwind(AssertUnwindSafe(|| {
            drop(a.__zr_write().__zr_get_mut(&p));
        })).is_err());
    }

    #[test]
    fn cancelar_la_espera_retira_la_preferencia_del_escritor() {
        let r = Ref::__zr_new(1);
        let group = Group::new(vec![r.__zr_write().__zr_target()]);
        let _reader = r.__zr_read().__zr_lock().unwrap();
        let mut cx = Context::from_waker(Waker::noop());
        let mut attempt = Box::pin(__zr_task(group.__zr_lock_async()));
        assert!(attempt.as_mut().poll(&mut cx).is_pending());
        let word = &r.boxed().word;
        assert!(!word.try_acquire(Mode::Read, false));
        drop(attempt);
        assert_eq!(lock::waiting(word), 0);
        assert!(word.try_acquire(Mode::Read, false));
        word.release(Mode::Read);
    }
}
