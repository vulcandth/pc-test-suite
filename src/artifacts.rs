//! Best-effort diagnostics. Never panic a second time while unwinding a test.
use crate::{Emulator, emulator::Lcd};
use anyhow::Result;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

fn safe_name(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .take(96)
        .collect()
}

pub(crate) struct Trace {
    pub log: String,
    // Retain only the most recent turn. Successful tests never encode PNGs.
    frames: Vec<(&'static str, Lcd)>,
}

impl Trace {
    pub fn new(log: String) -> Self {
        Self {
            log,
            frames: Vec::new(),
        }
    }

    pub fn start_turn(&mut self, emu: &Emulator) {
        self.frames.clear();
        self.checkpoint(emu, "before.png");
    }

    pub fn checkpoint(&mut self, emu: &Emulator, file: &'static str) {
        self.frames.push((file, emu.lcd()));
    }
}

pub(crate) fn capture(emu: &Emulator, root: &Path, trace: &Trace, reason: &str) -> String {
    match save(emu, root, trace, reason) {
        Ok(dir) => format!("battle screenshots and trace saved to {}", dir.display()),
        Err(err) => format!(
            "could not save battle diagnostics in {}: {err:#}",
            root.display()
        ),
    }
}

fn save(emu: &Emulator, root: &Path, trace: &Trace, reason: &str) -> Result<PathBuf> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let test = std::thread::current();
    let name = test.name().unwrap_or("battle");
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = root.join(format!("{}-{}-{id}", safe_name(name), std::process::id()));
    fs::create_dir_all(&dir)?;
    emu.screenshot(dir.join("failure.png"))?;
    let log = &trace.log;
    let cpu = emu.gb.inspect().cpu();
    fs::write(
        dir.join("trace.txt"),
        format!(
            "Test: {name}\nROM: {}\n{log}\nFailure: {reason}\nStopped: {}\n{cpu:?}\n",
            emu.rom.path.display(),
            emu.location()
        ),
    )?;
    for (file, frame) in &trace.frames {
        frame.save(dir.join(file))?;
    }
    Ok(dir)
}

#[test]
fn test_names_cannot_escape_the_artifact_directory() {
    assert_eq!(safe_name("../a::b\\c"), "___a__b_c");
}
