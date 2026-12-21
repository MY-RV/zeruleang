//! Una palabra por caja. Las esperas usan el mismo registro que los atómicos.

use crate::lock;
use std::sync::atomic::{AtomicU64, Ordering::*};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Read,
    Write,
}

const WRITER: u64 = 1;
const POISONED: u64 = 2;
const PARKED: u64 = 4;
const READER_ONE: u64 = 1 << 3;
const READER_MASK: u64 = ((1 << 17) - 1) << 3;
// Escritores que esperan. Un lector nuevo les cede el turno.
const QUEUED_ONE: u64 = 1 << 20;
const QUEUED_MASK: u64 = ((1 << 11) - 1) << 20;
const WATCHED: u64 = 1 << 31;
const VERSION_ONE: u64 = 1 << 32;

#[repr(transparent)]
#[derive(Default)]
pub(crate) struct LockWord(AtomicU64);

// Un lector que ya esperó una vez compite de igual a igual: sin eso, una fila
// continua de escritores dejaría a los lectores sin turno.
fn available(bits: u64, mode: Mode, waited: bool) -> bool {
    match mode {
        Mode::Write => bits & (WRITER | READER_MASK) == 0,
        Mode::Read => {
            bits & WRITER == 0
                && bits & READER_MASK != READER_MASK
                && (waited || bits & QUEUED_MASK == 0)
        }
    }
}

/// Un escritor en la fila. Se retira al entrar, al fallar o al cancelarse.
pub(crate) struct Queued<'a>(Option<&'a LockWord>);

impl Drop for Queued<'_> {
    fn drop(&mut self) {
        let Some(word) = self.0 else { return };
        let old = word.0.fetch_sub(QUEUED_ONE, Relaxed);
        // Si se va el último sin haber entrado, nadie más despertaría a los
        // lectores que le cedieron el turno.
        if old & QUEUED_MASK == QUEUED_ONE && old & PARKED != 0 && old & WRITER == 0 {
            lock::wake_available(word);
        }
    }
}

impl LockWord {
    /// Si la cuenta está llena no se apunta: solo pierde la preferencia.
    pub(crate) fn queue(&self, mode: Mode) -> Queued<'_> {
        let mut bits = self.0.load(Relaxed);
        while mode == Mode::Write && bits & QUEUED_MASK != QUEUED_MASK {
            match self
                .0
                .compare_exchange_weak(bits, bits + QUEUED_ONE, Relaxed, Relaxed)
            {
                Ok(_) => return Queued(Some(self)),
                Err(next) => bits = next,
            }
        }
        Queued(None)
    }

    pub(crate) fn try_acquire(&self, mode: Mode, waited: bool) -> bool {
        let add = match mode {
            Mode::Write => WRITER,
            Mode::Read => READER_ONE,
        };
        let mut bits = self.0.load(Relaxed);
        while available(bits, mode, waited) {
            match self
                .0
                .compare_exchange_weak(bits, bits + add, Acquire, Relaxed)
            {
                Ok(_) => return true,
                Err(next) => bits = next,
            }
        }
        false
    }

    // wait vuelve a llamar después de registrarse. Si ya soltaron vemos la
    // palabra libre, y si sueltan después verán PARKED. Una cancelación puede
    // dejar el bit puesto hasta la próxima suelta, pero no una espera viva.
    pub(crate) fn busy(&self, mode: Mode, waited: bool) -> bool {
        !available(self.0.fetch_or(PARKED, Relaxed), mode, waited)
    }

    pub(crate) fn poisoned(&self) -> bool {
        self.0.load(Acquire) & POISONED != 0
    }

    pub(crate) fn poison(&self) {
        self.0.fetch_or(POISONED, Release);
    }

    pub(crate) fn clear_poison(&self) {
        self.0.fetch_and(!POISONED, Release);
    }

    pub(crate) fn version(&self) -> u64 {
        self.0.load(Acquire) / VERSION_ONE
    }

    // Después del registro: una escritura anterior ya dejó su versión y
    // una posterior encontrará WATCHED, incluso si antes sale un lector.
    pub(crate) fn watch(&self) -> u64 {
        self.0.fetch_or(WATCHED, Acquire) / VERSION_ONE
    }

    // Solo el dueño exclusivo puede descartar una escritura. Con WRITER
    // no hay lectores, así que su contador está libre hasta la suelta.
    pub(crate) fn discard_write(&self) {
        self.0.fetch_or(READER_ONE, Relaxed);
    }

    pub(crate) fn release(&self, mode: Mode) {
        // Despertar al último lector o al salir del límite del contador.
        let notify = |bits: u64| {
            mode == Mode::Write || matches!(bits & READER_MASK, READER_ONE | READER_MASK)
        };
        let mut old = self.0.load(Relaxed);
        loop {
            let next = match mode {
                Mode::Write if old & READER_ONE != 0 => old & !(WRITER | READER_ONE),
                Mode::Write => (old & !(WRITER | WATCHED)).wrapping_add(VERSION_ONE),
                Mode::Read => old - READER_ONE,
            };
            let next = if notify(old) { next & !PARKED } else { next };
            match self.0.compare_exchange_weak(old, next, Release, Relaxed) {
                Ok(_) => break,
                Err(current) => old = current,
            }
        }
        if mode == Mode::Write && old & READER_ONE == 0 && old & WATCHED != 0 {
            lock::wake_all(self);
        } else if notify(old) && old & PARKED != 0 {
            // Una misma cola reúne lectores y escritores. Un aviso individual
            // podría elegir al escritor cuando solo cabe otro lector.
            lock::wake_available(self);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wait;
    use std::future::Future;
    use std::task::{Context, Waker};

    #[test]
    fn limites_de_lectores_y_version_no_invaden_otros_bits() {
        const MARK: u64 = 2;
        let word = LockWord(AtomicU64::new(READER_MASK | MARK));
        assert!(!word.try_acquire(Mode::Read, false));
        assert!(!word.try_acquire(Mode::Write, false));
        assert!(word.busy(Mode::Read, false));
        word.release(Mode::Read);
        assert!(word.try_acquire(Mode::Read, false));
        assert_eq!(word.0.load(Relaxed), READER_MASK | MARK);

        word.0.store((u32::MAX as u64) << 32 | MARK, Relaxed);
        assert!(word.try_acquire(Mode::Write, false));
        word.release(Mode::Write);
        assert_eq!(word.0.load(Relaxed), MARK);
    }

    // h24: la única suelta cae justo antes del registro o entre la segunda
    // comprobación y el primer poll de la señal. No habrá otro aviso.
    #[test]
    fn suelta_antes_de_registrarse_o_antes_de_dormir() {
        let word = LockWord::default();
        let mut cx = Context::from_waker(Waker::noop());
        for mode in [Mode::Read, Mode::Write] {
            for pause_at in [1, 2] {
                assert!(word.try_acquire(Mode::Write, false));
                let mut checks = 0;
                let mut wait = std::pin::pin!(wait::while_eq_async(&word, || {
                    let busy = word.busy(mode, false);
                    checks += 1;
                    if checks == pause_at {
                        assert!(busy);
                        assert_eq!(lock::waiting(&word), pause_at - 1);
                        word.release(Mode::Write);
                    }
                    busy
                }));
                assert!(wait.as_mut().poll(&mut cx).is_ready());
                assert_eq!(lock::waiting(&word), 0);
                assert!(word.try_acquire(mode, false));
                word.release(mode);
            }
        }
    }
}
