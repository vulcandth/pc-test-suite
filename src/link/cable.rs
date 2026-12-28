//! One local cable. Both CPUs and both serial interrupts run in vibe-emu-core.
use crate::Emulator;
use anyhow::{Result, ensure};
use std::sync::{
    Arc,
    atomic::{AtomicU16, Ordering::Relaxed},
};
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
