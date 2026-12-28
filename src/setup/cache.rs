//! Keep recent battle openings in this process. Every caller has a separate emulator.
use super::{Settings, initialize};
use crate::{Emulator, artifacts::Trace};
use anyhow::{Context, Result};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::UNIX_EPOCH,
};

// Each entry has a machine state and at most ten LCD images from setup.
const LIMIT: usize = 32;
static RECENT: Mutex<VecDeque<Arc<Opening>>> = Mutex::new(VecDeque::new());

struct Opening {
    settings: Settings,
    saved: Mutex<Option<Arc<Snapshot>>>,
}

struct Snapshot {
    bytes: Vec<u8>,
    trace: Trace,
}

fn find(settings: Settings) -> Arc<Opening> {
    let mut recent = RECENT.lock().unwrap_or_else(|e| e.into_inner());
    let entry = if let Some(index) = recent.iter().position(|o| o.settings == settings) {
        recent.remove(index).unwrap()
    } else {
        if recent.len() == LIMIT {
            recent.pop_back();
        }
        Arc::new(Opening {
            settings,
            saved: Mutex::new(None),
        })
    };
    recent.push_front(entry.clone());
    entry
}

// Rom::configured uses one immutable ROM and symbol table for this process.
// Bypass the cache for a custom ROM, even if its path matches the default path.
pub(crate) fn start(
    emu: &mut Emulator,
    settings: Settings,
    trace: &mut Trace,
    configured_rom: bool,
) -> Result<()> {
    if !configured_rom || std::env::var_os("PC_OPENING_CACHE").is_some_and(|s| s == "0") {
        return initialize(emu, &settings, trace);
    }
    let entry = find(settings);
    // Only callers with the same opening wait for the initial run.
    let mut slot = entry.saved.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(saved) = slot.clone() {
        drop(slot);
        emu.gb
            .load_state(&saved.bytes)
            .context("restoring a battle opening")?;
        trace.clone_from(&saved.trace);
    } else {
        initialize(emu, &entry.settings, trace)?;
        *slot = Some(Arc::new(Snapshot {
            bytes: emu
                .gb
                .save_state_at(UNIX_EPOCH)
                .context("saving a battle opening")?,
            trace: trace.clone(),
        }));
    }
    Ok(())
}
