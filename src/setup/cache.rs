//! Each cache entry contains the state at the first turn. Each test has its own emulator.
use super::{Settings, initialize};
use crate::{Emulator, artifacts::Trace};
use anyhow::{Context, Result};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::UNIX_EPOCH,
};

static RECENT: Openings<Settings, Snapshot, 32> = Openings::new();

struct Entry<K, T> {
    settings: K,
    saved: Mutex<Option<Arc<T>>>,
}

pub(crate) struct Openings<K, T, const LIMIT: usize> {
    recent: Mutex<VecDeque<Arc<Entry<K, T>>>>,
}

impl<K: Eq, T, const LIMIT: usize> Openings<K, T, LIMIT> {
    pub(crate) const fn new() -> Self {
        Self {
            recent: Mutex::new(VecDeque::new()),
        }
    }

    fn find(&self, settings: K) -> Arc<Entry<K, T>> {
        let mut recent = self.recent.lock().unwrap_or_else(|e| e.into_inner());
        let entry = if let Some(index) = recent.iter().position(|o| o.settings == settings) {
            recent.remove(index).unwrap()
        } else {
            if recent.len() == LIMIT {
                recent.pop_back();
            }
            Arc::new(Entry {
                settings,
                saved: Mutex::new(None),
            })
        };
        recent.push_front(entry.clone());
        entry
    }

    // Return a snapshot for a repeat visit. On the first visit the caller
    // already has the new state. Only identical openings wait for each other.
    pub(crate) fn restore_or_start(
        &self,
        settings: K,
        start: impl FnOnce(&K) -> Result<T>,
    ) -> Result<Option<Arc<T>>> {
        let entry = self.find(settings);
        let mut slot = entry.saved.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(saved) = slot.clone() {
            return Ok(Some(saved));
        }
        *slot = Some(Arc::new(start(&entry.settings)?));
        Ok(None)
    }
}

pub(crate) struct Snapshot {
    bytes: Vec<u8>,
    trace: Trace,
}

impl Snapshot {
    pub(crate) fn save(emu: &Emulator, trace: &Trace) -> Result<Self> {
        Ok(Self {
            bytes: emu
                .gb
                .save_state_at(UNIX_EPOCH)
                .context("saving a battle opening")?,
            trace: trace.clone(),
        })
    }

    pub(crate) fn restore(&self, emu: &mut Emulator, trace: &mut Trace) -> Result<()> {
        emu.gb
            .load_state(&self.bytes)
            .context("restoring a battle opening")?;
        trace.clone_from(&self.trace);
        Ok(())
    }
}

pub(crate) fn enabled() -> bool {
    std::env::var_os("PC_OPENING_CACHE").is_none_or(|s| s != "0")
}

// Rom::configured uses one immutable ROM and symbol table for this process.
// Bypass the cache for a custom ROM, even if its path matches the default path.
pub(crate) fn start(
    emu: &mut Emulator,
    settings: Settings,
    trace: &mut Trace,
    configured_rom: bool,
) -> Result<()> {
    if !configured_rom || !enabled() {
        return initialize(emu, &settings, trace);
    }
    if let Some(saved) = RECENT.restore_or_start(settings, |settings| {
        initialize(emu, settings, trace)?;
        Snapshot::save(emu, trace)
    })? {
        saved.restore(emu, trace)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_setup_can_run_again() -> Result<()> {
        let cache = Openings::<u8, u8, 2>::new();
        assert!(
            cache
                .restore_or_start(1, |_| anyhow::bail!("setup"))
                .is_err()
        );
        assert!(cache.restore_or_start(1, |_| Ok(10))?.is_none());
        assert_eq!(*cache.restore_or_start(1, |_| unreachable!())?.unwrap(), 10);
        Ok(())
    }

    #[test]
    fn only_the_least_recent_opening_expires() -> Result<()> {
        let cache = Openings::<u8, u8, 2>::new();
        for key in [1, 2] {
            assert!(cache.restore_or_start(key, |&k| Ok(k))?.is_none());
        }
        assert!(cache.restore_or_start(1, |_| unreachable!())?.is_some());
        assert!(cache.restore_or_start(3, |_| Ok(3))?.is_none());
        assert!(cache.restore_or_start(1, |_| unreachable!())?.is_some());
        assert!(cache.restore_or_start(2, |_| Ok(2))?.is_none());
        Ok(())
    }
}
