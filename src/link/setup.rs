//! Prepare two cartridges and keep separate openings for each link room.
use super::{
    Console, LinkBattle, LinkByte, LinkRandom, LinkRoom,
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
pub(super) struct Settings<R> {
    pub teams: [Team; 2],
    ids: [u16; 2],
    seed: u32,
    pub room: R,
    pub frames: u32,
}

pub(super) struct Saved {
    consoles: [Snapshot; 2],
    bytes: Vec<LinkByte>,
}

pub(super) struct Connected {
    pub consoles: [Console; 2],
    pub bytes: Vec<LinkByte>,
    pub frames: u32,
    pub root: PathBuf,
}

pub(super) type Cache<R> = Openings<Settings<R>, Saved, 8>;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Colosseum {
    random: Option<[u8; 10]>,
}

pub type LinkBattleBuilder = LinkBuilder<Colosseum>;

/// Set both teams before the game transfers the party records.
#[derive(Clone)]
#[must_use]
pub struct LinkBuilder<R> {
    settings: Settings<R>,
    root: PathBuf,
    roms: Option<[Arc<Rom>; 2]>,
}

impl<R> LinkBuilder<R> {
    pub(super) fn for_room(teams: [Team; 2], room: R, frames: u32) -> Self {
        Self {
            settings: Settings {
                teams,
                ids: [0x1234, 0x5678],
                seed: 0x5043_5453,
                room,
                frames,
            },
            root: env::var_os("PC_ARTIFACTS")
                .map_or_else(|| PathBuf::from("artifacts"), PathBuf::from),
            roms: None,
        }
    }

    /// Set the source seed. The other console starts with a different seed.
    pub fn seed(mut self, seed: u32) -> Self {
        self.settings.seed = seed;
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
        self.roms = Some([rom.clone(), rom]);
        self
    }

    /// Use separate game builds. Check their compatibility with CableClub first.
    pub fn roms(mut self, player: Arc<Rom>, opponent: Arc<Rom>) -> Self {
        self.roms = Some([player, opponent]);
        self
    }

    pub(super) fn connect(
        self,
        room: LinkRoom,
        recent: &Cache<R>,
        open: impl FnOnce(&mut [Console; 2], &Settings<R>, &mut Vec<LinkByte>) -> Result<()>,
    ) -> Result<Connected>
    where
        R: Eq + std::fmt::Debug,
    {
        let settings = self.settings;
        for (side, team) in [Side::Player, Side::Opponent]
            .into_iter()
            .zip(&settings.teams)
        {
            match room {
                LinkRoom::Colosseum => team.validate(Rules::default().effort),
                LinkRoom::TradeCenter => team.validate_trade(),
            }
            .with_context(|| format!("invalid {side:?} team"))?;
        }
        let use_cache = self.roms.is_none() && cache::enabled();
        let roms = match self.roms {
            Some(data) => data,
            None => [Rom::configured()?, Rom::configured()?],
        };
        let console = |side: Side| -> Result<Console> {
            let index = side as usize;
            Ok(Console {
                emu: Emulator::new(roms[index].clone())?,
                trace: Trace::new(format!(
                    "Seed: {:#010x}\nLink console: {side:?}\nTrainer IDs: {:04x?}\nLocal team: {:?}\nRemote team: {:?}\nRoom: {:?}\n",
                    settings.seed,
                    settings.ids,
                    settings.teams[index],
                    settings.teams[1 - index],
                    settings.room
                )),
            })
        };
        let mut consoles = [console(Side::Player)?, console(Side::Opponent)?];
        let mut bytes = Vec::new();
        let frames = settings.frames;
        let started = (|| -> Result<()> {
            let start =
                |units: &mut [Console; 2], settings: &Settings<R>, bytes: &mut Vec<LinkByte>| {
                    for (i, unit) in units.iter_mut().enumerate() {
                        prepare(&mut unit.emu, settings, i, room)?;
                    }
                    open(units, settings, bytes)?;
                    ensure!(!bytes.is_empty(), "no data on the link cable");
                    Ok(())
                };
            if !use_cache {
                start(&mut consoles, &settings, &mut bytes)?;
            } else if let Some(saved) = recent.restore_or_start(settings, |key| {
                start(&mut consoles, key, &mut bytes)?;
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
            Ok(())
        })();
        started.map_err(|error| {
            let note = super::capture(&consoles, &self.root, &format!("{error:#}"));
            error.context(note)
        })?;
        Ok(Connected {
            consoles,
            bytes,
            frames,
            root: self.root,
        })
    }
}

impl LinkBattleBuilder {
    pub(super) fn new(teams: [Team; 2]) -> Self {
        Self::for_room(teams, Colosseum::default(), 1800)
    }

    /// Supply the ten bytes to the clock source before transmission.
    /// The game reserves 0xfd, 0xfe and 0xff for the link protocol.
    pub fn random(mut self, values: [u8; 10]) -> Self {
        self.settings.room.random = Some(values);
        self
    }

    /// Transfer the teams and wait for both games to start turn one.
    pub fn start(self) -> Result<LinkBattle> {
        if let Some(random) = self.settings.room.random {
            ensure!(
                random.iter().all(|&v| v < 0xfd),
                "link random bytes must be in 0..=252"
            );
        }
        static RECENT: Cache<Colosseum> = Openings::new();
        let Connected {
            mut consoles,
            bytes,
            frames,
            root,
        } = self.connect(LinkRoom::Colosseum, &RECENT, open)?;
        let state = |c: &Console| State::read(&c.emu, Outcome::InProgress);
        let states = (|| Ok([state(&consoles[0])?, state(&consoles[1])?]))().map_err(
            |error: anyhow::Error| {
                let note = super::capture(&consoles, &root, &format!("{error:#}"));
                error.context(note)
            },
        )?;
        for (c, s) in consoles.iter_mut().zip(&states) {
            c.trace.log.push_str(&format!("Start: {s:?}\n"));
        }
        Ok(LinkBattle {
            consoles,
            states,
            opening: bytes,
            root,
            frames,
            number: 0,
            failed: false,
            finished: false,
            replacements: Default::default(),
        })
    }
}

fn open(
    units: &mut [Console; 2],
    settings: &Settings<Colosseum>,
    bytes: &mut Vec<LinkByte>,
) -> Result<()> {
    runner::run(
        units,
        [Plan::Open(settings.room.random), Plan::Open(None)],
        settings.frames,
        bytes,
    )?;
    for console in units {
        let random = LinkRandom::read(&console.emu)?;
        console
            .trace
            .log
            .push_str(&format!("Opening random sequence: {random:?}\n"));
    }
    Ok(())
}

fn prepare<R>(
    emu: &mut Emulator,
    settings: &Settings<R>,
    index: usize,
    room: LinkRoom,
) -> Result<()> {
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
    if room == LinkRoom::TradeCenter {
        ensure!(
            !super::club::has_mail(emu)?,
            "the Trade Center does not accept a party with Mail"
        );
    }
    // Each console has a new memory-only cartridge. The cable room calls
    // LoadPokemonData after the result screen to restore this party.
    emu.call("EraseLinkBattleStats")?;
    emu.call("SavePokemonData")?;
    // The record screen shows zero for every field until the first save.
    emu.set("wSavedAtLeastOnce", 1)?;

    // ReturnToMapFromSubmenu needs the map and tileset after the exchange.
    let location = match room {
        LinkRoom::Colosseum => map::COLOSSEUM,
        LinkRoom::TradeCenter => map::TRADE_CENTER,
    };
    emu.write("wMapGroup", &location.id().to_be_bytes())?;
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
    emu.set("wLinkMode", room as u8)?;
    serial(emu, clock)?;
    emu.begin(match room {
        LinkRoom::TradeCenter => "LinkCommunications",
        LinkRoom::Colosseum => "Gen2ToGen2LinkComms",
    })
}

pub(super) fn serial(emu: &mut Emulator, clock: bool) -> Result<()> {
    // The clock roles and control values come from constants/serial_constants.asm.
    emu.set("hSerialConnectionStatus", if clock { 2 } else { 1 })?;
    emu.set("hSerialReceive", 0xfe)?;
    emu.set("hSerialSend", 0xfe)?;
    emu.write("wLinkByteTimeout", &[0, 80])?;
    let mut hardware = emu.gb.edit();
    hardware.write(0xffff, 9)?; // Enable VBlank and serial interrupts.
    hardware.write(0xff0f, 0)?;
    hardware.write(0xff01, 0xfe)?;
    hardware.write(0xff02, if clock { 1 } else { 0x80 })?;
    Ok(())
}
