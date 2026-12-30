//! Read the final text from the speech box. The game expands the names and the numbers.
use crate::{Emulator, artifacts::Trace};
use anyhow::{Context, Result};
use std::fmt::Write;
use vibe_emu_core::gameboy::{Breakpoint, FrameSource};

/// The messages from the start, one turn, or the end of a battle.
/// A space separates the lines of each message. The text retains the case and punctuation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Messages(Vec<String>);

impl Messages {
    /// Get each complete message in display order. This list can contain duplicates.
    pub fn as_slice(&self) -> &[String] {
        &self.0
    }

    /// Check for a complete message.
    pub fn has(&self, text: &str) -> bool {
        self.0.iter().any(|message| message == text)
    }

    /// Check for text within one message.
    pub fn contains(&self, text: &str) -> bool {
        self.0.iter().any(|message| message.contains(text))
    }

    /// Check for a complete message. If the check fails, show all messages.
    #[track_caller]
    pub fn assert_has(&self, text: &str) {
        assert!(self.has(text), "missing message {text:?} in {:#?}", self.0);
    }

    /// Check for part of a message.
    #[track_caller]
    pub fn assert_contains(&self, text: &str) {
        assert!(
            self.contains(text),
            "missing text {text:?} in {:#?}",
            self.0
        );
    }

    /// Make sure that no message contains this text.
    #[track_caller]
    pub fn assert_absent(&self, text: &str) {
        assert!(
            !self.contains(text),
            "unexpected text {text:?} in {:#?}",
            self.0
        );
    }

    /// Check the order of text in separate messages. Other messages can occur between them.
    #[track_caller]
    pub fn assert_order(&self, expected: &[&str]) {
        let mut messages = self.0.iter();
        for &part in expected {
            assert!(
                messages.any(|message| message.contains(part)),
                "expected {expected:?} in order, missing {part:?} in {:#?}",
                self.0
            );
        }
    }

    pub(crate) fn record(&mut self, text: String) {
        self.0.push(text);
    }
}

// These are font tiles in wTilemap. The original text can contain other control codes.
pub(crate) fn decode(line: &[u8]) -> String {
    let mut text = String::new();
    for &tile in line {
        let glyph = match tile {
            0x70 => "—",
            0x7f => " ",
            0x80..=0x99 => {
                text.push(char::from(b'A' + (tile - 0x80)));
                continue;
            }
            0x9a..=0x9f => ["(", ")", ".", ",", "?", "!"][usize::from(tile - 0x9a)],
            0xa0..=0xb9 => {
                text.push(char::from(b'a' + (tile - 0xa0)));
                continue;
            }
            0xba..=0xbf => ["“", "”", "-", ":", "♂", "♀"][usize::from(tile - 0xba)],
            0xc0..=0xc7 => {
                ["'", "'d", "'l", "'m", "'r", "'s", "'t", "'v"][usize::from(tile - 0xc0)]
            }
            0xc8..=0xcf => ["é", "É", "á", "H", "í", "ó", "¿", "¡"][usize::from(tile - 0xc8)],
            0xd0..=0xd7 => ["PO", "Ké", "PK", "MN", "ID", "№", "Lv", "P"][usize::from(tile - 0xd0)],
            0xd8..=0xdf => ["&", "♪", "♥", "×", "/", "%", "+", "♯"][usize::from(tile - 0xd8)],
            0xe0..=0xe9 => {
                text.push(char::from(b'0' + (tile - 0xe0)));
                continue;
            }
            0xea..=0xf5 => ["¥", "…", "★", "▼", "▲", "◀", "▶", "▷", "↑", "↓", "′", "″"]
                [usize::from(tile - 0xea)],
            _ => {
                // Make an unknown tile visible in the test output.
                let _ = write!(text, "<{tile:02X}>");
                continue;
            }
        };
        text.push_str(glyph);
    }
    text.trim().to_owned()
}

#[derive(Default)]
struct Page {
    lines: Vec<String>,
    scrolled: bool,
}

impl Page {
    fn read(&mut self, map: &[u8; 360]) {
        // The speech box has two lines of 18 tiles at (1, 14) and (1, 16).
        if !self.scrolled {
            self.lines.push(decode(&map[281..299]));
        }
        // ContText moves the previous lower line to the upper line.
        self.lines.push(decode(&map[321..339]));
    }

    fn flush(&mut self, emu: &Emulator, trace: &mut Trace) {
        let lines = std::mem::take(&mut self.lines);
        let text = lines
            .into_iter()
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        self.scrolled = false;
        if !text.is_empty() {
            let frame = emu.gb.frame(FrameSource::Lcd).number();
            trace.message(frame, text);
        }
    }
}

// The game can scroll a page or start a paragraph before the routine returns.
// A link battle must let the other console run between these points.
pub(crate) struct TextBox {
    points: [Breakpoint; 4],
    return_sp: u16,
    initial: [u8; 360],
    first: bool,
    page: Page,
}

impl TextBox {
    pub(crate) fn begin(emu: &Emulator) -> Result<Self> {
        Ok(Self {
            points: [
                emu.caller()?,
                emu.breakpoint("ContText")?,
                emu.breakpoint("Paragraph")?,
                emu.breakpoint("Crash")?,
            ],
            return_sp: emu.gb.inspect().cpu().sp.wrapping_add(2),
            initial: emu.read("wTilemap")?,
            first: true,
            page: Page::default(),
        })
    }

    pub(crate) fn points(&self) -> &[Breakpoint] {
        &self.points
    }

    // A nested call can use the same return address. Check the stack as well.
    pub(crate) fn update(
        &mut self,
        emu: &Emulator,
        hit: Breakpoint,
        trace: &mut Trace,
    ) -> Result<bool> {
        let [done, more, paragraph, crash] = self.points;
        if hit == crash {
            anyhow::bail!(
                "game crash in text routine, code {}",
                emu.gb.inspect().cpu().a
            );
        }
        if hit == done && emu.gb.inspect().cpu().sp != self.return_sp {
            return Ok(false);
        }
        let map = emu.read::<360>("wTilemap")?;
        let old_page = self.first && hit == paragraph && self.initial[281..339] == map[281..339];
        self.first = false;
        if !old_page {
            self.page.read(&map);
        }
        if hit == more {
            self.page.scrolled = true;
        } else {
            self.page.flush(emu, trace);
        }
        Ok(hit == done)
    }
}

fn print(emu: &mut Emulator, deadline: u64, trace: &mut Trace) -> Result<()> {
    let mut text = TextBox::begin(emu)?;
    loop {
        let hit = emu.until_with_frames(text.points(), deadline, |emu| trace.displayed(emu))?;
        if text.update(emu, hit, trace)? {
            return Ok(());
        }
        emu.gb.step();
    }
}

pub(crate) fn ability(emu: &Emulator, trace: &mut Trace) -> Result<()> {
    // During a change of ability, the game first erases the old name.
    // VWF_INVERT identifies the pass that draws the new text.
    if emu.byte("wAbilityFlags")? & 2 == 0 {
        return Ok(());
    }
    let label = |bytes: &[u8]| {
        let end = bytes.iter().position(|&c| c == 0x53).unwrap_or(bytes.len());
        decode(&bytes[..end])
    };
    let owner = label(&emu.read::<12>("wAbilityPkmn")?);
    let name = label(&emu.read::<20>("wAbilityName")?);
    let frame = emu.gb.frame(FrameSource::Lcd).number();
    trace.message(frame, format!("{owner} {name}"));
    Ok(())
}

/// Select a row after the game draws the menu and its cursor.
/// The first row is 1.
pub(crate) fn select_row(
    emu: &mut Emulator,
    row: u8,
    deadline: u64,
    trace: &mut Trace,
    image: &'static str,
) -> Result<()> {
    let crash = emu.breakpoint("Crash")?;
    let menu = emu.breakpoint("DoMenuJoypadLoop")?;
    let input = emu.breakpoint("Do2DMenuRTCJoypad")?;
    anyhow::ensure!(
        until(emu, &[menu, crash], deadline, trace)? == menu,
        "game crash before the menu"
    );
    let done = emu.caller()?;
    emu.set("wMenuCursorY", row)?;
    anyhow::ensure!(
        until(emu, &[input, crash], deadline, trace)? == input,
        "game crash before the menu input"
    );
    trace.checkpoint(emu, image);
    // The menu reads the A button from hJoyPressed after the input routine returns carry.
    emu.set("hJoyPressed", 1)?;
    emu.set("hJoyLast", 1)?;
    emu.ret(1, 0x10)?;
    anyhow::ensure!(
        until(emu, &[done, crash], deadline, trace)? == done,
        "game crash after the menu input"
    );
    emu.set("hJoyPressed", 0)?;
    emu.set("hJoyLast", 0)
}

pub(crate) fn until(
    emu: &mut Emulator,
    points: &[Breakpoint],
    deadline: u64,
    trace: &mut Trace,
) -> Result<Breakpoint> {
    let start = emu.breakpoint("PrintTextboxText")?;
    let banner = emu.breakpoint("_AbilityVWF")?;
    let mut watched = points.to_vec();
    watched.extend([start, banner]);
    loop {
        let hit = emu.until_with_frames(&watched, deadline, |emu| trace.displayed(emu))?;
        if hit == banner {
            ability(emu, trace)?;
            emu.gb.step();
        } else if hit == start {
            print(emu, deadline, trace).context("reading the speech box")?;
        } else {
            return Ok(hit);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_tiles_include_contractions_and_digits() {
        assert_eq!(
            decode(&[0x7f, 0x88, 0xb3, 0xc5, 0x7f, 0xe4, 0xe2, 0x9f, 0x7f]),
            "It's 42!"
        );
    }

    #[test]
    fn names_keep_the_gender_and_accent() {
        assert_eq!(decode(&[0x8f, 0xae, 0xaa, 0xc8, 0xbf]), "Poké♀");
    }

    #[test]
    fn unknown_tiles_stay_visible() {
        assert_eq!(decode(&[0x02]), "<02>");
    }

    #[test]
    fn partial_matches_do_not_cross_messages() {
        let messages = Messages(vec!["First".into(), "Second".into()]);
        messages.assert_absent("First Second");
    }

    #[test]
    #[should_panic(expected = "missing message")]
    fn an_exact_match_rejects_partial_text() {
        Messages(vec!["Onix used Tackle!".into()]).assert_has("Tackle!");
    }

    #[test]
    #[should_panic(expected = "in order")]
    fn one_message_cannot_match_two_steps() {
        Messages(vec!["Onix used Tackle!".into()]).assert_order(&["Onix", "Tackle"]);
    }
}
