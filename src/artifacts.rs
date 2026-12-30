//! Save the failure data. Do not cause a second panic.
use crate::{Emulator, Item, Messages, Side, emulator::Lcd};
use anyhow::Result;
use std::{
    collections::VecDeque,
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use vibe_emu_core::gameboy::FrameSource;

// Keep the test runner's output. A thread with several live battles can save each one.
#[cfg(feature = "rom")]
mod assertion {
    use std::{cell::RefCell, panic, sync::Once};

    thread_local! {
        static REPORT: RefCell<Option<String>> = const { RefCell::new(None) };
    }

    pub(super) fn listen() {
        static REGISTER: Once = Once::new();
        if std::thread::panicking() {
            return;
        }
        REGISTER.call_once(|| {
            let previous = panic::take_hook();
            panic::set_hook(Box::new(move |info| {
                let _ = REPORT.try_with(|cell| {
                    if let Ok(mut slot) = cell.try_borrow_mut()
                        && slot.is_some()
                    {
                        *slot = Some(info.to_string());
                    }
                });
                previous(info);
            }));
        });
        REPORT.with(|cell| *cell.borrow_mut() = Some(String::new()));
    }

    pub(super) fn message() -> Option<String> {
        REPORT
            .try_with(|cell| cell.try_borrow().ok()?.clone())
            .ok()
            .flatten()
            .filter(|s| !s.is_empty())
    }
}

pub(crate) fn panic_reason() -> String {
    #[cfg(feature = "rom")]
    if let Some(message) = assertion::message() {
        return message;
    }
    "test panicked (see test output)".to_string()
}

const HISTORY: usize = 10;
const LCD_WIDTH: usize = 160;
const TEXT_ROWS: std::ops::Range<usize> = 106 * LCD_WIDTH..136 * LCD_WIDTH;

// Ignore the border of the text box. A blank box is not a message.
fn contains_text(pixels: &[u32]) -> bool {
    pixels[TEXT_ROWS]
        .as_chunks::<LCD_WIDTH>()
        .0
        .iter()
        .any(|row| {
            let inner = &row[8..LCD_WIDTH - 8];
            inner.iter().any(|&pixel| pixel != inner[0])
        })
}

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

type Snapshot = (&'static str, Option<usize>, Lcd);

#[derive(Clone)]
pub(crate) struct Trace {
    pub log: String,
    // The test software makes PNG files only after a failure.
    frames: Vec<Snapshot>,
    screens: VecDeque<Lcd>,
    // An evolution can occur several turns before the assertion.
    evolution_frames: Vec<Snapshot>,
    pub messages: Messages,
    pub rewards: Vec<crate::RewardCheck>,
    pub transcript: String,
}

impl Trace {
    pub fn new(log: String) -> Self {
        #[cfg(feature = "rom")]
        assertion::listen();
        Self {
            log,
            frames: Vec::new(),
            screens: VecDeque::new(),
            evolution_frames: Vec::new(),
            messages: Messages::default(),
            rewards: Vec::new(),
            transcript: String::from("Start\n"),
        }
    }

    pub fn message(&mut self, frame: u64, text: String) {
        self.log
            .push_str(&format!("Message at frame {frame}: {text}\n"));
        self.transcript.push_str(&format!("  [{frame}] {text}\n"));
        self.messages.record(text);
    }

    pub fn start_messages(&mut self, phase: &str) {
        self.messages = Messages::default();
        self.transcript.push_str(&format!("{phase}\n"));
    }

    pub fn start_turn(&mut self, emu: &Emulator, number: u32) {
        self.start_phase(emu, &format!("Turn {number}"));
    }

    pub fn start_phase(&mut self, emu: &Emulator, title: &str) {
        self.start_messages(title);
        self.frames.clear();
        self.screens.clear();
        self.checkpoint(emu, "before.png");
    }

    pub fn checkpoint(&mut self, emu: &Emulator, file: &'static str) {
        self.frames.push((file, None, emu.lcd()));
    }

    // Let the LCD on a copy show the new text. Do not advance the cable clock.
    fn display_frame(&mut self, emu: &Emulator, file: &'static str) -> Lcd {
        emu.settled_lcd().unwrap_or_else(|e| {
            self.log
                .push_str(&format!("Display copy for {file} failed: {e:#}\n"));
            emu.lcd()
        })
    }

    pub fn display_checkpoint(&mut self, emu: &Emulator, file: &'static str) {
        let frame = self.display_frame(emu, file);
        self.frames.push((file, None, frame));
    }

    pub fn evolution_cancelled(&mut self, emu: &Emulator) {
        let file = "evolution-cancelled.png";
        let frame = self.display_frame(emu, file);
        self.evolution_frames.push((file, None, frame));
    }

    // Recovery can occur on a later strike. Keep the number of that strike.
    pub fn recovery(&mut self, emu: &Emulator, hit: usize) {
        self.frames
            .push(("before-recovery.png", Some(hit), emu.lcd()));
    }

    // The CPU can reach the next routine before the LCD displays the text.
    // Inspect only complete frames. Keep the latest image for each message.
    pub fn displayed(&mut self, emu: &Emulator) {
        let frame = emu.gb.frame(FrameSource::Lcd);
        let Some(pixels) = frame.contiguous_pixels() else {
            return;
        };
        if frame.dimensions() != (LCD_WIDTH, 144) {
            return;
        }
        if let Some(last) = self.screens.back_mut()
            && last.pixels[TEXT_ROWS] == pixels[TEXT_ROWS]
        {
            // Give HP bars and other display changes time to reach the LCD.
            if frame.number() >= last.number + 3 && pixels != last.pixels {
                frame.copy_to(&mut last.pixels);
                last.number = frame.number();
            }
            return;
        }
        if !contains_text(pixels) {
            return;
        }
        if self.screens.len() == HISTORY {
            self.screens.pop_front();
        }
        self.screens.push_back(emu.lcd());
    }

    pub fn evolution_step(&mut self, emu: &Emulator, file: &'static str) {
        self.evolution_frames.push((file, None, emu.lcd()));
    }

    pub fn evolution_message(&mut self, file: &'static str) {
        // The game clears the display before it updates the species name.
        if let Some(frame) = self.screens.back() {
            self.evolution_frames.push((file, None, frame.clone()));
        }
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

fn directory(root: &Path, name: &str) -> Result<PathBuf> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    fs::create_dir_all(root)?;
    loop {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = root.join(format!("{}-{}-{id}", safe_name(name), std::process::id()));
        match fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err.into()),
        }
    }
}

// The battle display usually does not show the item. Read all three records.
fn items(emu: &Emulator) -> Result<String> {
    fn name(id: u8) -> String {
        Item::from_id(id).map_or_else(|| format!("0x{id:02X}"), |item| format!("{item:?}"))
    }
    let slot = Side::Player.slot(emu)?;
    let active = name(emu.byte("wBattleMonItem")?);
    let mut log = format!("Active player slot {slot}: {active}\n");
    let backup = emu.read::<6>("wPartyBackupItems")?;
    let count = usize::from(emu.byte("wPartyCount")?);
    for (index, &saved) in backup.iter().take(count).enumerate() {
        let n = index + 1;
        let held = name(emu.byte(&format!("wPartyMon{n}Item"))?);
        log.push_str(&format!(
            "Player slot {n}: party {held}, backup {}\n",
            name(saved)
        ));
    }
    Ok(log)
}

fn summary(name: &str, trace: &Trace, reason: &str, location: &str) -> String {
    let mut lines: Vec<_> = trace.transcript.lines().rev().take(12).collect();
    lines.reverse();
    let action = trace
        .log
        .lines()
        .rfind(|line| line.starts_with("Turn ") || line.starts_with("Trade #"))
        .unwrap_or("Battle setup");
    // The complete list of queued choices stays in trace.txt.
    let action = action.split(" Choices {").next().unwrap_or(action);
    let mut events: Vec<_> = trace
        .log
        .lines()
        .rev()
        .take_while(|line| !line.starts_with("Turn ") && !line.starts_with("Trade #"))
        .filter(|line| {
            [
                "Priority:",
                "Link action:",
                "Trade offer:",
                "Trade signal:",
                "Trade summary:",
                "Trade result:",
                "Cable Club:",
                "Evolution:",
                "Link score:",
                "Link record:",
                "Link random:",
                "Link replacement:",
                "Speed tie:",
                "Accuracy:",
                "Optional values:",
                "Optional roll:",
                "Optional range:",
                "Hit ",
                "Recovery on hit ",
                "Escape attempt ",
                "Reward:",
                "Pickup:",
                "Critical capture:",
                "Shake ",
                "Use next member:",
            ]
            .iter()
            .any(|prefix| line.starts_with(prefix))
        })
        .collect();
    events.reverse();
    let mut recent = events.join("\n");
    if !recent.is_empty() {
        recent.push('\n');
    }
    let seed = trace
        .log
        .lines()
        .find(|line| line.starts_with("Seed:"))
        .unwrap_or("");
    format!(
        "Test: {name}\n{seed}\n{action}\n{recent}Stopped: {location}\n\n{reason}\n\nRecent messages\n{}\n",
        lines.join("\n")
    )
}

fn save(emu: &Emulator, root: &Path, trace: &Trace, reason: &str) -> Result<PathBuf> {
    let test = std::thread::current();
    let name = test.name().unwrap_or("battle");
    let dir = directory(root, name)?;
    fs::write(
        dir.join("failure.txt"),
        summary(name, trace, reason, &emu.location()),
    )?;
    fs::write(dir.join("messages.txt"), &trace.transcript)?;
    let failure = emu.lcd();
    let cpu = emu.gb.inspect().cpu();
    let mut log = format!(
        "Test: {name}\nROM: {}\n{}\nFailure: {reason}\nStopped: {}\n{cpu:?}\n",
        emu.rom.path.display(),
        trace.log,
        emu.location()
    );
    if let Ok(held) = items(emu) {
        log.push_str(&held);
    }
    log.push_str(&format!("Failure LCD frame: {}\n", failure.number));
    // Keep the original trace if the image encoder or a later file operation fails.
    fs::write(dir.join("trace.txt"), &log)?;
    failure.save(dir.join("failure.png"))?;
    let mut copies = std::collections::HashMap::new();
    for &(name, hit, ref frame) in trace.frames.iter().chain(&trace.evolution_frames) {
        let count = hit.unwrap_or_else(|| {
            let count = copies.entry(name).or_insert(0);
            *count += 1;
            *count
        });
        let file = if count == 1 {
            name.to_string()
        } else {
            format!("{}-{count:02}.png", name.trim_end_matches(".png"))
        };
        frame.save(dir.join(&file))?;
        log.push_str(&format!("Frame {}: {file}\n", frame.number));
    }
    for (index, frame) in trace.screens.iter().enumerate() {
        let file = format!("message-{:02}.png", index + 1);
        frame.save(dir.join(&file))?;
        log.push_str(&format!("Frame {}: {file}\n", frame.number));
    }
    match emu.settled_lcd() {
        Ok(frame) => {
            frame.save(dir.join("settled.png"))?;
            log.push_str(&format!(
                "Display copy at frame {}: settled.png\n",
                frame.number
            ));
        }
        Err(err) => log.push_str(&format!("No delayed image: {err:#}\n")),
    }
    fs::write(dir.join("trace.txt"), log)?;
    Ok(dir)
}

#[test]
fn short_report_keeps_the_last_twelve_lines_in_order() {
    let mut trace = Trace::new("Seed: 7\nTurn 1: Tackle\nTurn 2: Growl\n".to_string());
    for i in 1..=16 {
        trace.message(i, format!("Message {i}"));
    }
    let text = summary("probe", &trace, "bad result", "BattleTurn");
    assert!(!text.contains("Message 4\n"));
    assert!(text.contains("Message 5\n"));
    assert!(text.ends_with("Message 16\n"));
    assert!(!text.contains("Turn 1: Tackle"));
    assert!(text.contains("Turn 2: Growl"));
    assert!(trace.transcript.contains("Message 4\n"));
}

#[test]
fn a_text_box_border_does_not_count_as_a_message() {
    let mut pixels = vec![0; LCD_WIDTH * 144];
    pixels[112 * LCD_WIDTH + 1] = 1;
    assert!(!contains_text(&pixels));
    pixels[112 * LCD_WIDTH + 9] = 1;
    assert!(contains_text(&pixels));
}

#[test]
fn test_names_cannot_escape_the_artifact_directory() {
    assert_eq!(safe_name("../a::b\\c"), "___a__b_c");
}
