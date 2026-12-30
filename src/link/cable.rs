//! One local cable. Both CPUs and both serial interrupts run in vibe-emu-core.
use super::Console;
use crate::{
    Emulator,
    emulator::{FRAME, idle},
    messages::TextBox,
};
use anyhow::{Context, Result, bail, ensure};
use std::fmt::Write;
use std::sync::{
    Arc,
    atomic::{AtomicU16, Ordering::Relaxed},
};
use vibe_emu_core::gameboy::{Breakpoint, RunStop};
use vibe_emu_core::serial::LinkPort;

/// One completed transfer. An open line supplies 0xff to the clock source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkByte {
    /// The byte from the console with the internal clock.
    pub player: u8,
    /// The byte from the console with the external clock, if it was ready.
    pub opponent: Option<u8>,
}

// The host runs both consoles on one thread. Each endpoint needs a copy
// of its input slot. All 256 byte values, including 0xfe and 0xff, are data.
const EMPTY: u16 = 256;

#[derive(Clone)]
struct Input(Arc<AtomicU16>);

impl Input {
    fn new(emu: &mut Emulator) -> Self {
        let input = Self(Arc::new(AtomicU16::new(EMPTY)));
        emu.gb.replace_link(Box::new(input.clone()));
        input
    }

    fn send(&self, value: u8) {
        self.0.store(u16::from(value), Relaxed);
    }
}

impl LinkPort for Input {
    fn requires_instruction_polling(&self) -> bool {
        false
    }

    fn save_state_stub(&self) -> Option<bool> {
        // A diagnostic copy must never send data to the live partner.
        Some(false)
    }

    fn transfer(&mut self, _: u8) -> u8 {
        self.try_transfer(0).unwrap_or(0xff)
    }

    fn try_transfer(&mut self, _: u8) -> Option<u8> {
        u8::try_from(self.0.swap(EMPTY, Relaxed)).ok()
    }
}

pub(super) struct Cable {
    clock: Input,
    peer: Input,
    pending: Option<LinkByte>,
    pub bytes: Vec<LinkByte>,
}

impl Cable {
    pub fn connect(clock: &mut Emulator, peer: &mut Emulator) -> Self {
        Self {
            clock: Input::new(clock),
            peer: Input::new(peer),
            pending: None,
            bytes: Vec::new(),
        }
    }

    pub fn idle(&self) -> bool {
        self.pending.is_none()
    }

    // The core yields on each instruction of an active transfer. Latch
    // both bytes at the start. Complete the external byte when the internal
    // clock has shifted all eight bits. The game handles both interrupts.
    pub fn poll(&mut self, clock: &Emulator, peer: &mut Emulator) -> Result<()> {
        let serial = clock.gb.inspect().serial();
        if serial.active && self.pending.is_none() {
            ensure!(
                serial.external_byte.is_none(),
                "both consoles use an external clock"
            );
            let byte = LinkByte {
                player: serial.data,
                opponent: peer.gb.pending_external_byte(),
            };
            self.clock.send(byte.opponent.unwrap_or(0xff));
            self.pending = Some(byte);
        } else if !serial.active
            && let Some(byte) = self.pending.take()
        {
            if let Some(reply) = byte.opponent {
                ensure!(
                    peer.gb.pending_external_byte() == Some(reply),
                    "peer changed a byte during transfer"
                );
                self.peer.send(byte.player);
                peer.gb.clock_link(8);
                ensure!(
                    peer.gb.pending_external_byte().is_none(),
                    "external transfer did not finish"
                );
            }
            self.bytes.push(byte);
        }
        Ok(())
    }
}

// Yield on frames and serial activity, including while the game prints text.
pub(super) fn next(
    console: &mut Console,
    points: &[Breakpoint],
    text: &mut Option<TextBox>,
    budget: u64,
) -> Result<Option<Breakpoint>> {
    let points = text.as_ref().map_or(points, TextBox::points);
    let Console { emu, trace } = console;
    let result = emu.gb.run_until(budget, points);
    let hit = match result.stop {
        RunStop::Frame => {
            trace.displayed(emu);
            return Ok(None);
        }
        RunStop::Budget | RunStop::Serial if result.dots > 0 => return Ok(None),
        RunStop::Breakpoint(hit) => hit,
        other => bail!("link emulator stopped at {} ({other:?})", emu.location()),
    };
    if let Some(page) = text {
        if page.update(emu, hit, trace)? {
            *text = None;
        } else {
            emu.gb.step();
        }
        return Ok(None);
    }
    Ok(Some(hit))
}

/// Only the game determines when an endpoint reaches its next decision.
pub(super) trait Endpoint {
    fn console(&mut self) -> &mut Console;
    fn elapsed(&self) -> u64;
    fn done(&self) -> bool;
    fn advance(&mut self, budget: u64) -> Result<()>;

    fn run_slice(&mut self, budget: u64, batch: bool) -> Result<()> {
        // The partner must still have a chance to start the next byte.
        // Batch a display wait only within the existing time slice.
        if batch && budget >= 32 {
            let emu = &mut self.console().emu;
            if emu.gb.inspect().cpu().halted {
                let now = emu.gb.elapsed_dots();
                idle::wait(emu, now + budget)?;
                if emu.gb.elapsed_dots() > now {
                    return Ok(());
                }
            }
        }
        self.advance(budget)
    }
}

// Keep both machines on one dot clock. Stop each one at its next decision.
pub(super) fn run<E: Endpoint>(
    mut cable: Cable,
    first: &mut E,
    second: &mut E,
    frames: u32,
    bytes: &mut Vec<LinkByte>,
    phase: &str,
) -> Result<()> {
    let limit = u64::from(frames) * FRAME;
    let batch = idle::enabled();
    let result = (|| -> Result<()> {
        while !first.done() || !second.done() {
            let elapsed = first.elapsed().max(second.elapsed());
            ensure!(
                elapsed < limit,
                "{phase} timed out after {frames} frame{}",
                if frames == 1 { "" } else { "s" }
            );
            // run_until yields while the port is active. After the last bit it
            // can reach the next transfer before the end of a normal slice.
            // Poll after that instruction so the peer gets the completed byte.
            let slice = if cable.idle() { 512 } else { 1 };
            let target = if first.done() {
                second.elapsed() + slice
            } else {
                first
                    .run_slice(slice.min(limit - elapsed), batch)
                    .context("player console")?;
                first.elapsed()
            };
            while !second.done() && second.elapsed() < target.min(limit) {
                second
                    .run_slice(target.min(limit) - second.elapsed(), batch)
                    .context("opponent console")?;
            }
            cable.poll(&first.console().emu, &mut second.console().emu)?;
        }
        ensure!(
            cable.idle(),
            "serial byte still in progress at the end of a link phase"
        );
        Ok(())
    })();
    *bytes = cable.bytes;
    for runner in [&mut *first, &mut *second] {
        let log = &mut runner.console().trace.log;
        writeln!(
            log,
            "Link bytes: {} transfers (player / opponent)",
            bytes.len()
        )?;
        for row in bytes.chunks(16) {
            for byte in row {
                write!(log, " {:02x}/", byte.player)?;
                if let Some(reply) = byte.opponent {
                    write!(log, "{reply:02x}")?;
                } else {
                    log.push_str("--");
                }
            }
            log.push('\n');
        }
    }
    result.with_context(|| {
        format!(
            "{} cable bytes. Player at {}. Opponent at {}",
            bytes.len(),
            first.console().emu.location(),
            second.console().emu.location()
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_byte_is_available_once_including_control_bytes() {
        let mut input = Input(Arc::new(AtomicU16::new(EMPTY)));
        for value in 0..=255 {
            assert_eq!(input.try_transfer(0), None);
            input.send(value);
            assert_eq!(input.try_external_transfer(0), Some(value));
            assert_eq!(input.try_external_transfer(0), None);
        }
    }
}
