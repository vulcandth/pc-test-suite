//! Start at the Colosseum data exchange. The game transfers both teams and the shared random sequence.
use super::{
    Console, LinkBattle, LinkByte, LinkRandom,
    runner::{self, Plan},
};
use crate::{
    BattleStyle, Emulator, Outcome, Rom, Side, State, Team, TimeOfDay,
    artifacts::Trace,
    map,
    rules::Rules,
    setup::{
        self,
        cache::{self, Openings, Snapshot},
    },
};
use anyhow::{Context, Result, ensure};
use std::{env, path::PathBuf, sync::Arc};

#[derive(Clone, PartialEq, Eq)]
struct Settings {
    teams: [Team; 2],
    ids: [u16; 2],
    seed: u32,
    random: Option<[u8; 10]>,
    frames: u32,
}

struct Saved {
    consoles: [Snapshot; 2],
    bytes: Vec<LinkByte>,
}

static RECENT: Openings<Settings, Saved, 8> = Openings::new();

/// Set both teams before the game transfers the party records.
#[derive(Clone)]
#[must_use]
pub struct LinkBattleBuilder {
    settings: Settings,
    root: PathBuf,
    rom: Option<Arc<Rom>>,
}

impl LinkBattleBuilder {
    pub(super) fn new(teams: [Team; 2]) -> Self {
        Self {
            settings: Settings {
                teams,
                ids: [0x1234, 0x5678],
                seed: 0x5043_5453,
                random: None,
                frames: 1800,
            },
            root: env::var_os("PC_ARTIFACTS")
                .map_or_else(|| PathBuf::from("artifacts"), PathBuf::from),
            rom: None,
        }
    }

    /// Set the source seed. The other console starts with a different seed.
    pub fn seed(mut self, seed: u32) -> Self {
        self.settings.seed = seed;
        self
    }

    /// Supply the ten bytes to the clock source before transmission.
    /// The game reserves 0xfd, 0xfe and 0xff for the link protocol.
    pub fn random(mut self, values: [u8; 10]) -> Self {
        self.settings.random = Some(values);
        self
    }

    /// Set the trainer IDs in player and opponent order.
    pub fn trainer_ids(mut self, player: u16, opponent: u16) -> Self {
        self.settings.ids = [player, opponent];
        self
    }

    /// Limit each phase to this many display frames on each console.
    pub fn frame_budget(mut self, frames: u32) -> Self {
        self.settings.frames = frames;
        self
    }

    /// Save reports from both consoles in this directory.
    pub fn artifacts(mut self, path: impl Into<PathBuf>) -> Self {
        self.root = path.into();
        self
    }

    /// Use the same game build on both consoles. Custom builds bypass the cache.
    pub fn rom(mut self, rom: Arc<Rom>) -> Self {
        self.rom = Some(rom);
        self
    }

    /// Transfer the teams and wait for both games to start turn one.
    pub fn start(self) -> Result<LinkBattle> {
        let settings = self.settings;
        for (side, team) in [Side::Player, Side::Opponent]
            .into_iter()
            .zip(&settings.teams)
        {
            team.validate(Rules::default().effort)
                .with_context(|| format!("invalid {side:?} team"))?;
        }
        if let Some(random) = settings.random {
            ensure!(
                random.iter().all(|&v| v < 0xfd),
                "link random bytes must be in 0..=252"
            );
        }
        let use_cache = self.rom.is_none() && cache::enabled();
        let rom = match self.rom {
            Some(data) => data,
            None => Rom::configured()?,
        };
        let console = |side: Side| -> Result<Console> {
            let index = side as usize;
            Ok(Console {
                emu: Emulator::new(rom.clone())?,
                trace: Trace::new(format!(
                    "Seed: {:#010x}\nLink console: {side:?}\nTrainer IDs: {:04x?}\nLocal team: {:?}\nRemote team: {:?}\nSource sequence: {:?}\n",
                    settings.seed,
                    settings.ids,
                    settings.teams[index],
                    settings.teams[1 - index],
                    settings.random
                )),
            })
        };
        let mut consoles = [console(Side::Player)?, console(Side::Opponent)?];
        let mut bytes = Vec::new();
        let frames = settings.frames;
        let started = (|| -> Result<[State; 2]> {
            if !use_cache {
                open(&mut consoles, &settings, &mut bytes)?;
            } else if let Some(saved) = RECENT.restore_or_start(settings, |key| {
                open(&mut consoles, key, &mut bytes)?;
                let save = |unit: &Console| Snapshot::save(&unit.emu, &unit.trace);
                Ok(Saved {
                    consoles: [save(&consoles[0])?, save(&consoles[1])?],
                    bytes: bytes.clone(),
                })
            })? {
                for (unit, snapshot) in consoles.iter_mut().zip(&saved.consoles) {
                    snapshot.restore(&mut unit.emu, &mut unit.trace)?;
                }
                bytes.clone_from(&saved.bytes);
            }
            let state = |c: &Console| State::read(&c.emu, Outcome::InProgress);
            Ok([state(&consoles[0])?, state(&consoles[1])?])
        })();
        let states = started.map_err(|error| {
            let note = super::capture(&consoles, &self.root, &format!("{error:#}"));
            error.context(note)
        })?;
        for (c, s) in consoles.iter_mut().zip(&states) {
            c.trace.log.push_str(&format!("Start: {s:?}\n"));
        }
        Ok(LinkBattle {
            consoles,
            states,
            opening: bytes,
            root: self.root,
            frames,
            number: 0,
            failed: false,
            finished: false,
            replacements: Default::default(),
        })
    }
}

fn open(units: &mut [Console; 2], settings: &Settings, bytes: &mut Vec<LinkByte>) -> Result<()> {
    for (i, unit) in units.iter_mut().enumerate() {
        prepare(&mut unit.emu, settings, i)?;
    }
    runner::run(
        units,
        [Plan::Open(settings.random), Plan::Open(None)],
        settings.frames,
        bytes,
    )?;
    ensure!(!bytes.is_empty(), "no data on the link cable");
    for console in units {
        let random = LinkRandom::read(&console.emu)?;
        console
            .trace
            .log
            .push_str(&format!("Opening random sequence: {random:?}\n"));
    }
    Ok(())
}

fn prepare(emu: &mut Emulator, settings: &Settings, index: usize) -> Result<()> {
    setup::boot(emu, Rules::default(), BattleStyle::Set, TimeOfDay::Morning)?;
    let clock = index == 0;
    emu.write("wPlayerID", &settings.ids[index].to_be_bytes())?;
    // PA and PB. The character 0x53 ends each name.
    emu.write(
        "wPlayerName",
        &[0x8f, if clock { 0x80 } else { 0x81 }, 0x53],
    )?;
    emu.call("ClearBattleRAM")?;
    setup::populate_team(emu, "wParty", &settings.teams[index])?;
    emu.set("wCurPartyMon", 0)?;
    // Each console has a new memory-only cartridge. The cable room calls
    // LoadPokemonData after the result screen to restore this party.
    emu.call("EraseLinkBattleStats")?;
    emu.call("SavePokemonData")?;
    // The record screen shows zero for every field until the first save.
    emu.set("wSavedAtLeastOnce", 1)?;

    // ReturnToMapFromSubmenu needs the map and tileset after the exchange.
    emu.write("wMapGroup", &map::COLOSSEUM.id().to_be_bytes())?;
    let environment = emu.call("GetMapEnvironment")?.a;
    emu.set("wEnvironment", environment)?;
    emu.set("wWarpNumber", 1)?;
    for label in [
        "LoadMapAttributes",
        "LoadMapTileset",
        "GetWarpDestCoords",
        "LoadBlockData",
        "BGMapAnchorTopLeft",
    ] {
        emu.call(label)?;
    }
    setup::advance_text(emu)?;
    let seed = if clock {
        settings.seed
    } else {
        settings.seed ^ 0x5a5a_a5a5
    };
    emu.write("wRNGState", &seed.to_be_bytes())?;
    // Model two players who have already entered the Colosseum.
    // The clock roles and control values come from constants/serial_constants.asm.
    emu.set("wLinkMode", 3)?;
    emu.set("hSerialConnectionStatus", if clock { 2 } else { 1 })?;
    emu.set("hSerialReceive", 0xfe)?;
    emu.set("hSerialSend", 0xfe)?;
    emu.write("wLinkByteTimeout", &[0, 80])?;
    let mut hardware = emu.gb.edit();
    hardware.write(0xffff, 9)?; // Enable VBlank and serial interrupts.
    hardware.write(0xff0f, 0)?;
    hardware.write(0xff01, 0xfe)?;
    hardware.write(0xff02, if clock { 1 } else { 0x80 })?;
    emu.begin("Gen2ToGen2LinkComms")
}
