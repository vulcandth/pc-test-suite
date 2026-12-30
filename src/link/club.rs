//! Run the Cable Club checks before a link battle or a trade.
use super::{
    Console, LinkByte, LinkRoom, SIDES,
    cable::{self, Cable, Endpoint},
    capture,
};
use crate::{
    BattleStyle, Effort, Emulator, Evolution, Rom, Side, Team, TimeOfDay,
    artifacts::{self, Trace},
    emulator::RETURN,
    rules::Rules,
    setup,
};
use anyhow::{Result, bail, ensure};
use std::{env, fmt::Write, path::PathBuf, sync::Arc};
use vibe_emu_core::gameboy::Breakpoint;

/// One trainer's room and game options. The party is optional for a room check.
#[derive(Debug, Clone)]
#[must_use]
pub struct LinkRequest {
    room: LinkRoom,
    rules: Rules,
    party: Option<Team>,
}

impl From<LinkRoom> for LinkRequest {
    fn from(room: LinkRoom) -> Self {
        Self {
            room,
            rules: Rules::default(),
            party: None,
        }
    }
}

impl LinkRequest {
    pub fn new(room: LinkRoom) -> Self {
        room.into()
    }

    pub fn party(mut self, party: impl Into<Team>) -> Self {
        self.party = Some(party.into());
        self
    }

    pub fn abilities(mut self, enabled: bool) -> Self {
        self.rules.abilities = enabled;
        self
    }

    pub fn natures(mut self, enabled: bool) -> Self {
        self.rules.natures = enabled;
        self
    }

    pub fn perfect_dvs(mut self, enabled: bool) -> Self {
        self.rules.perfect_dvs = enabled;
        self
    }

    pub fn move_split(mut self, enabled: bool) -> Self {
        self.rules.move_split = enabled;
        self
    }

    pub fn effort(mut self, effort: Effort) -> Self {
        self.rules.effort = effort;
        self
    }

    pub fn evolution(mut self, timing: Evolution) -> Self {
        self.rules.evolution = timing;
        self
    }
}

/// The result from the receptionist or the link compatibility routine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkStatus {
    /// The partner could not reach the cable.
    Waiting,
    Mail,
    OldGame,
    Ready,
    WrongGame,
    WrongVersion,
    VersionTooLow,
    PartnerVersionTooLow,
    WrongOptions,
    WrongRoom,
}

impl LinkStatus {
    fn read(emu: &Emulator) -> Result<Self> {
        Ok(match emu.byte("hScriptVar")? {
            0 => Self::OldGame,
            1 => Self::Ready,
            2 => Self::WrongGame,
            3 => Self::WrongVersion,
            4 => Self::VersionTooLow,
            5 => Self::PartnerVersionTooLow,
            6 => Self::WrongOptions,
            7 => Self::WrongRoom,
            other => bail!("unknown Cable Club result {other}"),
        })
    }
}

pub(super) fn has_mail(emu: &mut Emulator) -> Result<bool> {
    emu.call("CheckPartyForMail")?;
    Ok(emu.byte("hScriptVar")? != 0)
}

/// Both games check the room, game ID, protocol and options on the cable.
pub struct CableClub {
    consoles: [Console; 2],
    result: [LinkStatus; 2],
    pub bytes: Vec<LinkByte>,
    root: PathBuf,
}

impl CableClub {
    pub fn check(player: impl Into<LinkRequest>, opponent: impl Into<LinkRequest>) -> Result<Self> {
        let rom = Rom::configured()?;
        Self::with_roms(player, opponent, [rom.clone(), rom])
    }

    /// Supply two builds to check interoperability, for example standard and Faithful.
    pub fn with_roms(
        player: impl Into<LinkRequest>,
        opponent: impl Into<LinkRequest>,
        roms: [Arc<Rom>; 2],
    ) -> Result<Self> {
        let requests = [player.into(), opponent.into()];
        let console = |side: Side| -> Result<Console> {
            let index = side as usize;
            Ok(Console {
                emu: Emulator::new(roms[index].clone())?,
                trace: Trace::new(format!(
                    "Link console: {side:?}\nCable Club: {:?}\n",
                    requests[index]
                )),
            })
        };
        let mut club = Self {
            consoles: [console(Side::Player)?, console(Side::Opponent)?],
            root: env::var_os("PC_ARTIFACTS")
                .map_or_else(|| PathBuf::from("artifacts"), PathBuf::from),
            bytes: Vec::new(),
            result: [LinkStatus::Waiting; 2],
        };
        if let Err(error) = club.connect(requests) {
            let note = capture(&club.consoles, &club.root, &format!("{error:#}"));
            return Err(error.context(note));
        }
        for (c, result) in club.consoles.iter_mut().zip(club.result) {
            writeln!(c.trace.log, "Cable Club: {result:?}")?;
        }
        Ok(club)
    }

    fn connect(&mut self, requests: [LinkRequest; 2]) -> Result<()> {
        for (side, request) in SIDES.into_iter().zip(requests) {
            let i = side as usize;
            let emu = &mut self.consoles[i].emu;
            setup::boot(emu, request.rules, BattleStyle::Set, TimeOfDay::Morning)?;
            if let Some(team) = request.party {
                team.validate_trade()?;
                setup::populate_team(emu, "wParty", &team)?;
                if request.room == LinkRoom::TradeCenter && has_mail(emu)? {
                    self.result[i] = LinkStatus::Mail;
                }
            }
            emu.set("wPlayerGender", i as u8)?;
            emu.call(match request.room {
                LinkRoom::TradeCenter => "Special_SetBitsForLinkTradeRequest",
                LinkRoom::Colosseum => "Special_SetBitsForBattleRequest",
            })?;
        }
        if self.result.contains(&LinkStatus::Mail) {
            return Ok(());
        }
        let [a, b] = &mut self.consoles;
        let mut clock = Check::new(a, true)?;
        let mut peer = Check::new(b, false)?;
        let cable = Cable::connect(&mut clock.console.emu, &mut peer.console.emu);
        cable::run(
            cable,
            &mut clock,
            &mut peer,
            900,
            &mut self.bytes,
            "Cable Club",
        )?;
        ensure!(!self.bytes.is_empty(), "no compatibility data on the cable");
        self.result = [LinkStatus::read(&a.emu)?, LinkStatus::read(&b.emu)?];
        Ok(())
    }

    pub fn status(&self, console: Side) -> LinkStatus {
        self.result[console as usize]
    }

    pub fn emulator(&self, console: Side) -> &Emulator {
        &self.consoles[console as usize].emu
    }

    /// Test the version comparison on a copy after both games select the same room.
    /// The supplied values represent the versions advertised by a different partner.
    pub fn accepts_protocol(&self, console: Side, version: u16, minimum: u16) -> Result<bool> {
        ensure!(
            self.status(console) == LinkStatus::Ready,
            "select a compatible room first"
        );
        let mut emu = self.emulator(console).fork()?;
        emu.write("wLinkOtherPlayerVersion", &version.to_be_bytes())?;
        emu.write("wLinkOtherPlayerMinTradeVersion", &minimum.to_be_bytes())?;
        Ok(emu.call("CheckCorrectLinkVersion")?.a == 1)
    }
}

impl Drop for CableClub {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!(
                "{}",
                capture(&self.consoles, &self.root, &artifacts::panic_reason())
            );
        }
    }
}

struct Check<'a> {
    console: &'a mut Console,
    start: u64,
    points: [Breakpoint; 3],
    done: bool,
}

impl<'a> Check<'a> {
    fn new(console: &'a mut Console, clock: bool) -> Result<Self> {
        let emu = &mut console.emu;
        super::setup::serial(emu, clock)?;
        emu.begin("PerformLinkChecks")?;
        Ok(Self {
            start: emu.gb.elapsed_dots(),
            points: [
                RETURN,
                emu.breakpoint("Crash")?,
                emu.breakpoint("SerialDisconnected")?,
            ],
            console,
            done: false,
        })
    }
}

impl Endpoint for Check<'_> {
    fn console(&mut self) -> &mut Console {
        self.console
    }

    fn elapsed(&self) -> u64 {
        self.console.emu.gb.elapsed_dots() - self.start
    }

    fn done(&self) -> bool {
        self.done
    }

    fn advance(&mut self, budget: u64) -> Result<()> {
        if let Some(hit) = cable::next(self.console, &self.points, &mut None, budget)? {
            ensure!(
                hit == RETURN,
                "Cable Club stopped at {}",
                self.console.emu.location()
            );
            self.done = true;
        }
        Ok(())
    }
}
