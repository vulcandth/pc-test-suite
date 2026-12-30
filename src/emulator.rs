//! The emulator can stop at a breakpoint, read memory, and call a game routine.
use crate::Rom;
use anyhow::{Context, Result, bail, ensure};
use std::{fs::File, io::BufWriter, path::Path, sync::Arc};
use vibe_emu_core::{
    Cartridge, GameBoy, Model,
    debug::{CpuSnapshot, Register},
    gameboy::{BankMatch, Breakpoint, FrameSource, RunStop},
};

pub(crate) mod idle;

pub(crate) const FRAME: u64 = 70_224;
// Stop before the CPU executes an instruction at the return address.
pub(crate) const RETURN: Breakpoint = Breakpoint {
    address: 0xfffe,
    bank: BankMatch::Any,
};

pub struct Emulator {
    pub rom: Arc<Rom>,
    pub gb: GameBoy,
}

impl Emulator {
    pub fn new(rom: Arc<Rom>) -> Result<Self> {
        let cart = Cartridge::try_from_bytes(rom.bytes.clone())?;
        let gb = GameBoy::with_cartridge(Model::Cgb(Default::default()), cart, None)?;
        Ok(Self { rom, gb })
    }

    pub fn read<const N: usize>(&self, name: &str) -> Result<[u8; N]> {
        let (region, start) = self.rom.symbol(name)?.ram()?;
        self.gb
            .inspect()
            .region(region)
            .and_then(|mem| mem.get(start..start + N))
            .and_then(|s| s.try_into().ok())
            .with_context(|| format!("reading {N} bytes from {name}"))
    }

    pub fn byte(&self, name: &str) -> Result<u8> {
        Ok(self.read::<1>(name)?[0])
    }

    /// Read a two-byte value. The game puts the high byte first.
    pub fn word(&self, name: &str) -> Result<u16> {
        Ok(u16::from_be_bytes(self.read(name)?))
    }

    pub fn write(&mut self, name: &str, bytes: &[u8]) -> Result<()> {
        let (region, start) = self.rom.symbol(name)?.ram()?;
        self.gb
            .edit()
            .write_region(region, start, bytes)
            .with_context(|| format!("writing {name}"))
    }

    pub fn set(&mut self, name: &str, value: u8) -> Result<()> {
        self.write(name, &[value])
    }

    pub fn location(&self) -> String {
        let cpu = self.gb.inspect().cpu();
        let bank = match self.gb.inspect().rom_mapping(cpu.pc) {
            Some(BankMatch::Rom(n)) => n,
            _ => return format!("PC={:04x} SP={:04x}", cpu.pc, cpu.sp),
        };
        format!(
            "{bank:02x}:{:04x} near {} (SP={:04x}, dots={})",
            cpu.pc,
            self.rom.nearest(bank, cpu.pc),
            cpu.sp,
            cpu.dots
        )
    }

    pub(crate) fn breakpoint(&self, label: &str) -> Result<Breakpoint> {
        self.rom.symbol(label)?.breakpoint()
    }

    /// Get the return address for a routine in the current ROM bank.
    pub(crate) fn caller(&self) -> Result<Breakpoint> {
        let mut bytes = [0; 2];
        self.gb
            .inspect()
            .read(self.gb.inspect().cpu().sp, &mut bytes);
        let address = u16::from_le_bytes(bytes);
        let bank = self
            .gb
            .inspect()
            .rom_mapping(address)
            .context("invalid return address")?;
        Ok(Breakpoint { address, bank })
    }

    /// Check the return address against a range of instructions in one ROM bank.
    pub(crate) fn caller_in(&self, first: &str, end: &str) -> Result<Option<Breakpoint>> {
        let caller = self.caller()?;
        let first = self.breakpoint(first)?;
        let end = self.breakpoint(end)?;
        ensure!(
            first.bank == end.bank && first.address < end.address,
            "invalid caller range"
        );
        Ok(
            (caller.bank == first.bank && (first.address..end.address).contains(&caller.address))
                .then_some(caller),
        )
    }

    pub(crate) fn until(&mut self, points: &[Breakpoint], deadline: u64) -> Result<Breakpoint> {
        self.until_with_frames(points, deadline, |_| {})
    }

    pub(crate) fn until_with_frames(
        &mut self,
        points: &[Breakpoint],
        deadline: u64,
        mut completed: impl FnMut(&mut Self),
    ) -> Result<Breakpoint> {
        let halt = idle::breakpoint(self, points);
        let mut watched = Vec::new();
        let points = if let Some(wait) = halt {
            watched.reserve(points.len() + 1);
            watched.extend_from_slice(points);
            watched.push(wait);
            &watched
        } else {
            points
        };
        loop {
            let left = deadline.saturating_sub(self.gb.elapsed_dots());
            ensure!(left > 0, "emulation timed out at {}", self.location());
            let result = self.gb.run_until(left, points);
            match result.stop {
                RunStop::Breakpoint(hit) if Some(hit) == halt => {
                    let step = self.gb.step();
                    ensure!(step.hit.is_none(), "watchpoint on HALT: {:?}", step.hit);
                    if step.frames != 0 {
                        completed(self);
                    }
                    idle::wait(self, deadline)?;
                }
                RunStop::Breakpoint(hit) => return Ok(hit),
                RunStop::Frame if result.dots > 0 => completed(self),
                RunStop::Budget | RunStop::Serial if result.dots > 0 => {}
                stop => bail!("emulator stopped ({stop:?}) at {}", self.location()),
            }
        }
    }

    /// Stop before the instruction at the breakpoint. The frame limit prevents an indefinite wait.
    pub fn run_to(&mut self, name: &str, frame_budget: u32) -> Result<()> {
        self.run_to_with_frames(name, frame_budget, |_| {})
    }

    /// Stop at a symbol. Use the callback to check each LCD frame or set the next input.
    pub fn run_to_with_frames(
        &mut self,
        name: &str,
        frame_budget: u32,
        completed: impl FnMut(&mut Self),
    ) -> Result<()> {
        let target = self.breakpoint(name)?;
        let crash = self.breakpoint("Crash")?;
        let deadline = self.gb.elapsed_dots() + FRAME * u64::from(frame_budget);
        let hit = self
            .until_with_frames(&[target, crash], deadline, completed)
            .with_context(|| format!("waiting for {name}"))?;
        ensure!(
            hit == target,
            "game crash (code {}) waiting for {name}",
            self.gb.inspect().cpu().a
        );
        Ok(())
    }

    pub(crate) fn register(&mut self, reg: Register, value: u16) {
        self.gb.edit().set_register(reg, value);
    }

    pub(crate) fn jump(&mut self, label: &str) -> Result<()> {
        let target = self.breakpoint(label)?;
        ensure!(
            self.gb.inspect().rom_mapping(target.address) == Some(target.bank),
            "cannot jump to {label} in an unmapped bank"
        );
        self.register(Register::PC, target.address);
        Ok(())
    }

    pub(crate) fn ret(&mut self, a: u8, f: u8) -> Result<()> {
        self.register(Register::AF, u16::from_be_bytes([a, f]));
        self.jump("DoNothing") // the game's single RET instruction
    }

    /// The `Bankswitch` routine updates the bank register and its copy in high RAM.
    /// This routine changes the accumulator.
    pub(crate) fn begin(&mut self, label: &str) -> Result<()> {
        let target = self.rom.symbol(label)?;
        target.breakpoint()?;
        let sp = self.gb.inspect().cpu().sp;
        ensure!(
            (0xc004..=0xd000).contains(&sp),
            "invalid call stack {sp:04x}"
        );
        self.gb.edit().write_u16(sp - 2, RETURN.address)?;
        if self.gb.inspect().rom_mapping(target.address) == Some(BankMatch::Rom(target.bank)) {
            self.register(Register::SP, sp - 2);
            self.register(Register::PC, target.address);
        } else {
            ensure!(target.bank <= 0x7f, "invalid MBC3 ROM bank");
            self.gb.edit().write_u16(sp - 4, target.address)?;
            self.register(Register::SP, sp - 4);
            self.register(Register::AF, target.bank << 8);
            self.jump("Bankswitch")?;
        }
        Ok(())
    }

    /// Call a ROM routine after stack initialization.
    /// The CPU keeps the register values and bank that the routine sets.
    /// A bank change uses register A.
    pub fn call(&mut self, label: &str) -> Result<CpuSnapshot> {
        let sp = self.gb.inspect().cpu().sp;
        self.begin(label)?;
        let crash = self.breakpoint("Crash")?;
        let hit = self
            .until(&[RETURN, crash], self.gb.elapsed_dots() + 120 * FRAME)
            .with_context(|| format!("calling {label}"))?;
        let cpu = self.gb.inspect().cpu();
        ensure!(hit == RETURN, "game crash (code {}) in {label}", cpu.a);
        ensure!(sp == cpu.sp, "unbalanced stack in {label}");
        Ok(cpu)
    }

    /// Save the last display image as a PNG file at its original size.
    pub fn screenshot(&self, path: impl AsRef<Path>) -> Result<()> {
        self.lcd().save(path)
    }

    /// Make a temporary copy of the emulator for an independent check.
    /// The original battle keeps its clock, registers, and random values.
    pub fn fork(&self) -> Result<Self> {
        let bytes = self.gb.save_state_at(std::time::UNIX_EPOCH)?;
        Ok(Self {
            rom: self.rom.clone(),
            gb: *self.gb.prepare_state(&bytes)?,
        })
    }

    /// Save the display after the game completes the pending transfers.
    /// A copy of the emulator does this operation.
    pub fn settled_screenshot(&self, path: impl AsRef<Path>) -> Result<()> {
        self.settled_lcd()?.save(path)
    }

    pub(crate) fn settled_lcd(&self) -> Result<Lcd> {
        let mut copy = self.fork()?;
        if copy.gb.inspect().cpu().pc == copy.rom.symbol("Crash")?.address {
            // A crash can invalidate the stack. Let the game reset it and draw the error screen.
            let ready = copy.breakpoint("BSOD.infinite_loop")?;
            let deadline = copy.gb.elapsed_dots() + 180 * FRAME;
            copy.until(&[ready], deadline)?;
            for _ in 0..4 {
                copy.gb.step();
                copy.until(&[ready], deadline)?;
            }
        } else {
            copy.register(Register::BC, 4);
            copy.call("DelayFrames")?;
        }
        let lcd = copy.lcd();
        ensure!(
            lcd.number > self.gb.frame(FrameSource::Lcd).number(),
            "no new LCD frame"
        );
        Ok(lcd)
    }

    pub(crate) fn lcd(&self) -> Lcd {
        let frame = self.gb.frame(FrameSource::Lcd);
        let (width, height) = frame.dimensions();
        let mut pixels = Vec::new();
        frame.copy_to(&mut pixels);
        Lcd {
            number: frame.number(),
            width,
            height,
            pixels,
        }
    }
}

#[derive(Clone)]
pub(crate) struct Lcd {
    pub number: u64,
    width: usize,
    height: usize,
    pub pixels: Vec<u32>,
}

impl Lcd {
    pub fn save(&self, path: impl AsRef<Path>) -> Result<()> {
        let mut pixels = Vec::with_capacity(self.pixels.len() * 3);
        for pixel in &self.pixels {
            pixels.extend_from_slice(&pixel.to_be_bytes()[1..]);
        }
        let file = BufWriter::new(File::create(path)?);
        let mut encoder = png::Encoder::new(file, self.width as u32, self.height as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&pixels)?;
        writer.finish()?;
        Ok(())
    }
}
