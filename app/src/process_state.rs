//! The language and the row height of the interface belong to the whole process, which all the
//! tests share: one that changes them holds the process alone, one that draws a window only
//! asks that they stay.

use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

static PROCESS: RwLock<()> = RwLock::new(());

#[expect(
    dead_code,
    reason = "each guard is held for the lock it keeps, until it is dropped"
)]
pub enum Process {
    Shared(RwLockReadGuard<'static, ()>),
    Alone(RwLockWriteGuard<'static, ()>),
}

impl Process {
    pub fn shared() -> Process {
        Process::Shared(PROCESS.read().unwrap_or_else(PoisonError::into_inner))
    }

    pub fn alone() -> Process {
        Process::Alone(PROCESS.write().unwrap_or_else(PoisonError::into_inner))
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        if matches!(self, Process::Alone(_)) {
            let _ = focus_i18n::set_language("en");
            focus_kit::size::set_compact(false);
        }
    }
}
