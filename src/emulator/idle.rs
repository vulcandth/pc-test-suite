//! Run the core in batches only while the CPU waits for a display interrupt.
use super::Emulator;
use anyhow::{Result, ensure};
use vibe_emu_core::gameboy::{Breakpoint, RunStop};

const HALT: u8 = 0x76;
const IE: u16 = 0xffff;
const IF: u16 = 0xff0f;
const LCDC: u16 = 0xff40;
const LY: u16 = 0xff44;
const LINE_DOTS: u64 = 456;

pub(crate) fn enabled() -> bool {
    std::env::var_os("PC_BATCH_HALT").is_none_or(|v| v != "0")
}

pub(super) fn breakpoint(emu: &Emulator, points: &[Breakpoint]) -> Option<Breakpoint> {
    if points.is_empty() || !enabled() {
        return None;
    }
    let halt = emu.breakpoint("DelayFrameHalt").ok()?;
    // The caller can request a stop at the HALT instruction itself.
    if points.iter().any(|p| p.address == halt.address)
        || emu.rom.data("DelayFrameHalt", 1).ok()? != [HALT]
    {
        return None;
    }
    Some(halt)
}

fn idle_dots(line: u8) -> u64 {
    // LY gives no position within the current line. Leave line 143 to the
    // normal loop. LY can already read 144 before the frame is ready.
    let lines = match line {
        0..=141 => 142 - line,
        145..=153 => 142,
        _ => 0,
    };
    u64::from(lines) * LINE_DOTS
}

pub(crate) fn wait(emu: &mut Emulator, deadline: u64) -> Result<()> {
    let view = emu.gb.inspect();
    let before = view.cpu();
    let enabled = view.peek(IE) & 0x1f;
    // The game can enable VBlank and the serial port. An inactive port
    // cannot raise an interrupt while the CPU is halted.
    if !before.halted
        || !matches!(enabled, 1 | 9)
        || view.peek(IF) & enabled != 0
        || view.serial().active
        || view.peek(LCDC) & 0x80 == 0
    {
        return Ok(());
    }
    let remaining = deadline.saturating_sub(emu.gb.elapsed_dots());
    let dots = idle_dots(view.peek(LY)).min(remaining);
    if dots > 0 {
        let result = emu.gb.run_for_dots(dots);
        let after = emu.gb.inspect().cpu();
        ensure!(
            matches!(result.stop, RunStop::Budget | RunStop::Serial)
                && after.halted
                && after.pc == before.pc,
            "unexpected end of HALT at {} ({:?})",
            emu.location(),
            result.stop
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_visible_line_runs_with_breakpoints() {
        assert_eq!(idle_dots(141), LINE_DOTS);
        assert_eq!(idle_dots(142), 0);
        assert_eq!(idle_dots(143), 0);
    }

    #[test]
    fn a_wait_in_vblank_allows_for_the_early_reset_of_ly() {
        assert_eq!(idle_dots(144), 0);
        assert_eq!(idle_dots(145), idle_dots(0));
        assert_eq!(idle_dots(153), idle_dots(0));
        assert_eq!(idle_dots(154), 0);
    }
}
