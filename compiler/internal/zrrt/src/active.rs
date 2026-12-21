//! Un permiso manual conserva los destinos, no el vector local de Group.
//! Cada pieza comparte la adquisición y su contador de préstamos con
//! WordPermit. No se prolonga ninguna referencia al devolver un [lock].
use super::{condition, task, Acquired, Acquisition, Group, GroupPermit, LockKey, LockOptions, LockToken, Mode, Target, WordPermit, TOKENS};
use crate::wait::{block, Deadline, TIMEOUT};
use std::cell::OnceCell;
use std::mem::ManuallyDrop;
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct Options<'a> {
    options: LockOptions<'a>,
    deadline: Deadline,
}

impl<'a> Options<'a> {
    pub fn new(options: LockOptions<'a>, timeout: Option<i128>) -> Self {
        Self { options, deadline: Deadline::new(timeout) }
    }
}

// El vector de destinos puede mudarse. El préstamo de una palabra suelta
// se reconstruye desde su Arc solo mientras está prestado el vector.
struct Share {
    acquired: Rc<Acquisition>,
    own: bool,
}

impl Share {
    fn permit<'a>(&self, target: &'a Target<'_>) -> WordPermit<'a> {
        WordPermit {
            word: target.word(), mode: target.mode, own: self.own,
            acquired: Acquired::Shared(self.acquired.clone()),
        }
    }
}

pub struct Batch<'a> {
    targets: Vec<Target<'a>>,
    shares: Vec<Share>,
    parent: Option<u64>,
    task: Arc<task::Task>,
    pending: bool,
}

impl Drop for Batch<'_> {
    fn drop(&mut self) {
        // Construir todos los guardianes antes de soltar el primero, por si
        // falla un despertador. Un intento fallido no anuncia escrituras.
        let guards: Vec<_> = self.targets.iter().zip(&self.shares).map(|(t, s)| s.permit(t)).collect();
        self.shares.clear();
        if self.pending {
            for p in &guards {
                if p.own && p.mode == Mode::Write {
                    p.word.discard_write();
                }
            }
        }
    }
}

impl<'a> Batch<'a> {
    pub fn new(options: Options<'_>) -> Self {
        Self {
            targets: Vec::new(), shares: Vec::new(),
            parent: options.options.token.map(|t| t.0), task: task::current(), pending: true,
        }
    }

    fn guards(&self) -> Vec<WordPermit<'_>> {
        self.targets.iter().zip(&self.shares).map(|(t, s)| s.permit(t)).collect()
    }

    pub fn __zr_permit(&self) -> GroupPermit<'_> {
        assert!(task::is_current(&self.task));
        GroupPermit {
            held: self.guards(), targets: &self.targets, parent: self.parent,
            task: self.task.clone(), token: OnceCell::new(),
        }
    }

    pub fn adopt(&mut self, mut manual: ActiveLock<'a>) -> Result<(), &'static str> {
        let mut other = manual.take().ok_or("el permiso de [lock] ya se soltó")?;
        other.pending = true;
        if !Arc::ptr_eq(&self.task, &other.task) {
            return Err("permiso de otra tarea");
        }
        for t in &other.targets {
            if let Ok(i) = self.targets.binary_search_by_key(&t.id(), Target::id) {
                if t.mode == Mode::Write || self.targets[i].mode == Mode::Write {
                    return Err("deadlock consigo misma");
                }
            }
        }
        self.targets.reserve(other.targets.len());
        self.shares.reserve(other.shares.len());
        for (t, share) in other.targets.drain(..).zip(other.shares.drain(..)) {
            match self.targets.binary_search_by_key(&t.id(), Target::id) {
                Ok(_) => drop(share),
                Err(i) => {
                    self.targets.insert(i, t);
                    self.shares.insert(i, share);
                }
            }
        }
        Ok(())
    }
}

pub struct ActiveLock<'a> {
    // No hay Drop que suelte implícitamente, ni siquiera durante un fallo.
    inner: Option<ManuallyDrop<Batch<'a>>>,
    block: Option<&'a GroupPermit<'a>>,
    token: OnceCell<LockToken>,
}

impl<'a> ActiveLock<'a> {
    fn take(&mut self) -> Option<Batch<'a>> {
        if let Some(token) = self.token.take() {
            TOKENS.with(|table| table.borrow_mut().remove(&token.0));
        }
        self.inner.take().map(ManuallyDrop::into_inner)
    }

    pub fn __zr_release(&mut self) {
        drop(self.take());
    }

    pub fn __zr_permit(&self) -> GroupPermit<'_> {
        self.inner.as_ref().expect("permiso ya suelto").__zr_permit()
    }

    pub fn __zr_key(&self) -> LockKey<'a> {
        if let Some(block) = self.block {
            return LockKey(block.targets.to_vec());
        }
        LockKey(self.inner.as_ref().expect("permiso ya suelto").targets.clone())
    }

    pub fn __zr_token(&self) -> &LockToken {
        if let Some(block) = self.block {
            return block.__zr_token();
        }
        self.token.get_or_init(|| {
            let mut permit = self.__zr_permit();
            permit.__zr_token();
            permit.token.take().unwrap()
        })
    }
}

impl GroupPermit<'_> {
    pub fn __zr_active(&self) -> ActiveLock<'_> {
        ActiveLock { inner: None, block: Some(self), token: OnceCell::new() }
    }
}

impl<'a> LockKey<'a> {
    pub async fn __zr_manual_async(
        &self, opts: Options<'_>, condition: impl FnMut(&condition::View<'_, '_>) -> bool,
    ) -> Result<ActiveLock<'a>, &'static str> {
        let group = Group::new(self.__zr_targets()).__zr_options(opts.options);
        let permit = if self.0.is_empty() {
            opts.deadline.check()?;
            let permit = group.__zr_lock()?;
            let mut test = condition;
            if !test(&condition::View(&permit)) {
                return Err(TIMEOUT);
            }
            opts.deadline.check()?;
            permit
        } else {
            group.acquire_until(opts.deadline, condition).await?
        };
        let mut batch = Batch::new(opts);
        // La vida de los destinos viene de las llaves originales. La del
        // token puede ser más corta y solo se conserva su identidad.
        batch.targets = Group::new(self.__zr_targets()).targets;
        batch.shares = permit.held.iter().map(|p| Share {
            acquired: p.acquired.shared().clone(), own: p.own,
        }).collect();
        batch.pending = false;
        Ok(ActiveLock { block: None, inner: Some(ManuallyDrop::new(batch)), token: OnceCell::new() })
    }

    pub fn __zr_manual(
        &self, opts: Options<'_>, condition: impl FnMut(&condition::View<'_, '_>) -> bool,
    ) -> Result<ActiveLock<'a>, &'static str> {
        block(self.__zr_manual_async(opts, condition))
    }
}

// La condición se prueba una sola vez, después de adoptar todo el grupo.
// No conservar Rc ni permisos entre una prueba falsa y el siguiente sondeo.
enum Probe<'a> {
    Ready(Batch<'a>),
    Retry(Vec<(Target<'a>, u64)>),
}

fn probe<'a, E: From<String>>(
    opts: Options<'_>, take: &mut impl FnMut(Options<'_>) -> Result<Batch<'a>, E>,
    test: &mut impl FnMut(&condition::View<'_, '_>) -> bool,
) -> Result<Probe<'a>, E> {
    opts.deadline.check().map_err(String::from)?;
    let mut batch = take(opts)?;
    opts.deadline.check().map_err(String::from)?;
    let enter = test(&condition::View(&batch.__zr_permit()));
    opts.deadline.check().map_err(String::from)?;
    if enter {
        batch.pending = false;
        return Ok(Probe::Ready(batch));
    }
    if batch.targets.is_empty() || matches!(opts.deadline, Deadline::Immediate) {
        return Err(TIMEOUT.to_string().into());
    }
    Ok(Probe::Retry(batch.targets.iter().map(|t| (t.clone(), t.word().version())).collect()))
}

pub async fn dynamic_async<'a, E: From<String>>(
    opts: Options<'_>, mut take: impl FnMut(Options<'_>) -> Result<Batch<'a>, E>,
    mut test: impl FnMut(&condition::View<'_, '_>) -> bool,
) -> Result<Batch<'a>, E> {
    loop {
        let targets = match probe(opts, &mut take, &mut test)? {
            Probe::Ready(batch) => return Ok(batch),
            Probe::Retry(targets) => targets,
        };
        if task::holding() {
            return Err("no se espera una condición con otro candado tomado".to_string().into());
        }
        let watch: Vec<_> = targets.iter().map(|(t, version)| (t.word(), *version)).collect();
        opts.deadline.wait(condition::wait_change(&watch)).await.map_err(String::from)?;
    }
}

pub fn dynamic<'a, E: From<String>>(
    opts: Options<'_>, take: impl FnMut(Options<'_>) -> Result<Batch<'a>, E>,
    test: impl FnMut(&condition::View<'_, '_>) -> bool,
) -> Result<Batch<'a>, E> {
    block(dynamic_async(opts, take, test))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::refs::Ref;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    #[test]
    fn only_manual_release_unlocks() {
        let r = Ref::__zr_new(0);
        let w = r.__zr_write();
        let group = Group::new(vec![w.__zr_target()]);
        {
            let permit = group.__zr_lock().unwrap();
            let mut active = permit.__zr_active();
            active.__zr_release();
            assert_eq!(active.__zr_token(), permit.__zr_token());
            assert!(w.__zr_lock().is_err());
        }
        let opts = Options::new(LockOptions::default(), None);
        let keys = LockKey::__zr_keys(vec![w.__zr_target()]);
        let mut active = keys.__zr_manual(opts, |_| true).unwrap();
        active.__zr_release();
        active.__zr_release();
        assert!(Batch::new(opts).adopt(active).is_err());
        assert!(w.__zr_lock().is_ok());
    }

    #[test]
    fn failed_adoption_discards_only_its_own_writes() {
        let x = Ref::__zr_new(1);
        let y = Ref::__zr_new(2);
        let a = x.__zr_write().__zr_target();
        let b = y.__zr_write().__zr_target();
        let initial = (a.word().version(), b.word().version());
        let parent = Group::new(vec![a.clone()]);
        let guard = parent.__zr_lock().unwrap();
        let opts = Options::new(LockOptions {
            token: Some(guard.__zr_token()), ..Default::default()
        }, Some(0));
        let keys = LockKey::__zr_keys(vec![a.clone(), b.clone()]);
        let take = |o: Options<'_>| {
            let mut batch = Batch::new(o);
            batch.adopt(keys.__zr_manual(o, |_| true)?)?;
            Ok(batch)
        };
        assert!(dynamic::<String>(opts, take, |_| false).is_err());
        assert!(catch_unwind(AssertUnwindSafe(|| {
            let _ = dynamic::<String>(opts, take, |_| panic!("falló la condición"));
        })).is_err());
        assert!(dynamic::<String>(opts, |o| {
            let _first = take(o)?;
            Err("falló el segundo".to_owned())
        }, |_| true).is_err());
        assert!(x.__zr_write().__zr_lock().is_err());
        assert_eq!(initial.1, b.word().version());
        assert!(!keys.__zr_any_poisoned());
        drop(guard);
        assert_ne!(initial.0, a.word().version());
        assert!(y.__zr_write().__zr_lock().is_ok());
    }
}
