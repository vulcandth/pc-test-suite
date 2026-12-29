//! This module reads the game file and the RGBDS symbol file.
use anyhow::{Context, Result, bail, ensure};
use std::{
    collections::HashMap,
    env, fs,
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
};
use vibe_emu_core::{
    debug::Region,
    gameboy::{BankMatch, Breakpoint},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Symbol {
    pub bank: u16,
    pub address: u16,
}

impl Symbol {
    pub fn breakpoint(self) -> Result<Breakpoint> {
        ensure!(
            matches!(
                (self.bank, self.address),
                (0, 0..=0x3fff) | (1.., 0x4000..=0x7fff)
            ),
            "invalid ROM symbol {self:?}"
        );
        Ok(Breakpoint {
            address: self.address,
            bank: BankMatch::Rom(self.bank),
        })
    }

    pub(crate) fn ram(self) -> Result<(Region, usize)> {
        let offset = usize::from(self.address & 0x0fff);
        match (self.bank, self.address) {
            (0..=255, 0xa000..=0xbfff) => Ok((
                Region::CartridgeRam(self.bank as u8),
                usize::from(self.address - 0xa000),
            )),
            (0, 0xc000..=0xcfff) => Ok((Region::WorkRam(0), offset)),
            (1..=7, 0xd000..=0xdfff) => Ok((Region::WorkRam(self.bank as u8), offset)),
            (0, 0xff80..=0xfffe) => Ok((Region::HighRam, usize::from(self.address - 0xff80))),
            _ => bail!("expected SRAM, WRAM or HRAM, got {self:?}"),
        }
    }
}

fn parse_symbols(input: &str) -> Result<HashMap<String, Symbol>> {
    let mut symbols = HashMap::new();
    for (i, raw) in input.lines().enumerate() {
        let line = raw.split(';').next().unwrap().trim();
        if line.is_empty() {
            continue;
        }
        let mut words = line.split_whitespace();
        let invalid = || format!("invalid .sym line {}: {line}", i + 1);
        let value = words.next().unwrap();
        let name = words.next().with_context(invalid)?;
        let Some((b, a)) = value.split_once(':') else {
            // An exported constant has a value and a name. It has no memory address.
            u32::from_str_radix(value, 16).with_context(invalid)?;
            continue;
        };
        let symbol = Symbol {
            bank: u16::from_str_radix(b, 16).with_context(invalid)?,
            address: u16::from_str_radix(a, 16).with_context(invalid)?,
        };
        if let Some(prev) = symbols.insert(name.to_string(), symbol) {
            ensure!(
                prev == symbol,
                "conflicting symbol {name} on line {}",
                i + 1
            );
        }
    }
    ensure!(!symbols.is_empty(), "empty RGBDS symbol table");
    Ok(symbols)
}

/// Each emulator reads the same game data. The test software does not open a save file.
pub struct Rom {
    pub(crate) bytes: Vec<u8>,
    symbols: HashMap<String, Symbol>,
    pub path: PathBuf,
}

impl Rom {
    pub fn open(path: impl AsRef<Path>, sym: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let bytes = fs::read(&path).with_context(|| {
            format!(
                "cannot read {}. Build Polished Crystal first or set PC_ROM to a local .gbc file",
                path.display()
            )
        })?;
        ensure!(
            bytes.get(0x134..0x13e) == Some(b"PKPCRYSTAL"),
            "expected a Polished Crystal ROM (PKPCRYSTAL)"
        );
        let sym = sym.as_ref();
        let contents = fs::read_to_string(sym).with_context(|| {
            format!(
                "cannot read {}. Set PC_SYM to the .sym from the same RGBDS build",
                sym.display()
            )
        })?;
        let symbols =
            parse_symbols(&contents).with_context(|| format!("parsing {}", sym.display()))?;
        let rom = Self {
            bytes,
            symbols,
            path,
        };
        rom.validate().with_context(|| {
            format!(
                "incompatible ROM/symbols ({} and {}). Rebuild both together",
                rom.path.display(),
                sym.display()
            )
        })?;
        Ok(rom)
    }

    /// The test process reads `PC_ROM` and `PC_SYM` once.
    pub fn configured() -> Result<Arc<Self>> {
        static INPUT: OnceLock<Result<Arc<Rom>, String>> = OnceLock::new();
        INPUT
            .get_or_init(|| {
                let rom = env::var_os("PC_ROM").map(PathBuf::from).unwrap_or_else(|| {
                    Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join(".local/polishedcrystal/polishedcrystal-3.3.0.gbc")
                });
                let sym = env::var_os("PC_SYM")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| rom.with_extension("sym"));
                Self::open(rom, sym)
                    .map(Arc::new)
                    .map_err(|e| format!("{e:#}"))
            })
            .clone()
            .map_err(anyhow::Error::msg)
    }

    pub fn symbol(&self, name: &str) -> Result<Symbol> {
        self.symbols
            .get(name)
            .copied()
            .with_context(|| format!("missing symbol '{name}' in RGBDS .sym"))
    }

    pub fn data(&self, name: &str, len: usize) -> Result<&[u8]> {
        let symbol = self.symbol(name)?;
        symbol.breakpoint()?;
        let off = usize::from(symbol.address & 0x3fff);
        ensure!(len <= 0x4000 - off, "{name} crosses a ROM bank");
        let start = usize::from(symbol.bank) * 0x4000 + off;
        self.bytes
            .get(start..start + len)
            .with_context(|| format!("{name} outside ROM"))
    }

    fn validate(&self) -> Result<()> {
        // Check the code and data at known symbols. The address of a symbol can change.
        let [lo, hi] = self.symbol("wTotalBattleTurns")?.address.to_le_bytes();
        ensure!(
            self.data("BattleTurn", 4)? == [0x21, lo, hi, 0x34],
            "unexpected BattleTurn prologue"
        );
        ensure!(
            self.data("DoNothing", 1)? == [0xc9],
            "expected RET at DoNothing"
        );
        let moves = self.data("Moves", 255 * 8)?;
        for id in [1usize, 33, 45, 98, 150, 255] {
            ensure!(
                moves[(id - 1) * 8] == id as u8,
                "unexpected move data at ID {id}"
            );
        }
        Ok(())
    }

    pub(crate) fn nearest(&self, bank: u16, pc: u16) -> &str {
        self.symbols
            .iter()
            .filter(|(_, sym)| sym.bank == bank && sym.address <= pc)
            // An address can have several labels, such as BattleTurn and
            // BattleTurn.loop. Use the same label in each failure report.
            .min_by_key(|(name, sym)| (std::cmp::Reverse(sym.address), name.contains('.'), *name))
            .map_or("?", |(name, _)| name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Emulator;

    // These CPU tests use the mapper and debugger without the game files.
    fn probe() -> Result<Emulator> {
        let mut bytes = vec![0; 4 * 0x4000];
        bytes[0x143] = 0x80;
        bytes[0x147] = 0x11; // MBC3
        bytes[0x148] = 1;
        bytes[0x100..0x105].copy_from_slice(&[0x31, 0xff, 0xc0, 0x18, 0xfe]); // SP & idle loop
        bytes[0x150..0x154].copy_from_slice(&[0xea, 0x00, 0x20, 0xc9]); // select bank, return
        bytes[0x4000..0x4003].copy_from_slice(&[0x3e, 1, 0xc9]); // LD A,1 / RET
        bytes[0x8000..0x8003].copy_from_slice(&[0x3e, 2, 0xc9]); // LD A,2 / RET
        bytes[0x8100] = 0xd3; // illegal opcode
        let symbols = parse_symbols(
            "00:0103 Ready\n00:0150 Bankswitch\n00:0160 Crash\n01:4000 One\n02:4000 Two\n02:4100 Fault\n01:d101 A\n02:d101 B",
        )?;
        let mut emu = Emulator::new(Arc::new(Rom {
            bytes,
            symbols,
            path: "probe".into(),
        }))?;
        emu.run_to("Ready", 1)?;
        Ok(emu)
    }

    #[test]
    fn calls_at_the_same_address_follow_the_selected_bank() -> Result<()> {
        let mut emu = probe()?;
        assert_eq!(emu.call("Two")?.a, 2);
        assert_eq!(emu.call("One")?.a, 1);
        Ok(())
    }

    #[test]
    fn physical_wram_writes_do_not_alias_the_visible_bank() -> Result<()> {
        let mut emu = probe()?;
        emu.write("A", &[0x12, 0x34])?;
        emu.write("B", &[0xab, 0xcd])?;
        assert_eq!((emu.word("A")?, emu.word("B")?), (0x1234, 0xabcd));
        Ok(())
    }

    #[test]
    fn idle_loop_has_a_hard_execution_limit() -> Result<()> {
        let mut emu = probe()?;
        let err = emu.run_to("One", 1).unwrap_err();
        assert!(format!("{err:#}").contains("timed out"));
        Ok(())
    }

    #[test]
    fn cpu_fault_is_reported_without_waiting_for_timeout() -> Result<()> {
        let mut emu = probe()?;
        let err = emu.call("Fault").unwrap_err();
        assert!(format!("{err:#}").contains("Fault"));
        Ok(())
    }

    #[test]
    fn local_labels_and_bank_aliases_are_distinct() {
        let map = parse_symbols("; RGBDS\r\n00:1234 Main\n0A:4321 Battle.loop ; note\n0B:4321 B")
            .unwrap();
        assert_ne!(
            map["Battle.loop"].breakpoint().unwrap(),
            map["B"].breakpoint().unwrap()
        );
    }

    #[test]
    fn a_report_prefers_a_global_label_at_the_nearest_address() -> Result<()> {
        let rom = Rom {
            bytes: Vec::new(),
            symbols: parse_symbols(
                "0f:4109 BattleTurn.loop\n0f:4109 StartTurn\n0f:4109 BattleTurn\n0f:4110 BattleTurn.next\n10:410a Other",
            )?,
            path: "probe".into(),
        };
        assert_eq!(rom.nearest(0x0f, 0x410a), "BattleTurn");
        assert_eq!(rom.nearest(0x0f, 0x4111), "BattleTurn.next");
        assert_eq!(rom.nearest(0x0f, 0x4108), "?");
        Ok(())
    }

    #[test]
    fn exported_constants_are_not_memory_addresses() {
        let map =
            parse_symbols("00:1111 Move\n00 SCENE_AZALEATOWN_NOOP\nffffffff Negative").unwrap();
        assert_eq!(map.len(), 1);
        assert_eq!(map["Move"].address, 0x1111);
        assert!(parse_symbols("00:1111 Move\ngarbage Name").is_err());
    }

    #[test]
    fn conflicting_symbols_fail_loudly() {
        assert!(parse_symbols("00:1111 Move\n00:2222 Move").is_err());
    }

    #[test]
    fn addresses_physical_wram_banks() {
        let map = parse_symbols("06:d321 wBuffer").unwrap();
        assert_eq!(map["wBuffer"].ram().unwrap(), (Region::WorkRam(6), 0x321));
    }

    #[test]
    fn both_halves_of_cartridge_ram_have_distinct_offsets() {
        let map = parse_symbols("02:a123 sFirst\n02:b123 sLast").unwrap();
        assert_eq!(
            map["sFirst"].ram().unwrap(),
            (Region::CartridgeRam(2), 0x123)
        );
        assert_eq!(
            map["sLast"].ram().unwrap(),
            (Region::CartridgeRam(2), 0x1123)
        );
    }

    #[test]
    fn refuses_rom_addresses_as_writable_memory() {
        assert!(
            Symbol {
                bank: 1,
                address: 0x4000
            }
            .ram()
            .is_err()
        );
    }
}
