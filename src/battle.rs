use crate::{
    Action, Active, Emulator, Member, Rom, Side, State, Team, Turn, artifacts, setup, state, turn,
};
use anyhow::{Context, Result, ensure};
use std::{
    env,
    path::{Path, PathBuf},
    sync::Arc,
};

/// Reusable fixture. Each start creates a fresh cartridge and an independent CGB.
#[derive(Clone)]
#[must_use]
pub struct BattleBuilder {
    teams: [Team; 2],
    seed: u32,
    frame_budget: u32,
    rom: Option<Arc<Rom>>,
    artifacts: PathBuf,
}

impl BattleBuilder {
    /// Set the four bytes of wRNGState before DoBattle. The game also samples DIV.
    pub fn seed(mut self, seed: u32) -> Self {
        self.seed = seed;
        self
    }

    /// Per-turn timeout in emulated frames, independent of wall clock speed.
    pub fn frame_budget(mut self, frames: u32) -> Self {
        self.frame_budget = frames;
        self
    }

    /// Use a particular build instead of the process-wide PC_ROM setting.
    pub fn rom(mut self, rom: Arc<Rom>) -> Self {
        self.rom = Some(rom);
        self
    }

    pub fn artifacts(mut self, root: impl Into<PathBuf>) -> Self {
        self.artifacts = root.into();
        self
    }

    pub fn start(self) -> Result<Battle> {
        self.teams[0].validate().context("invalid player team")?;
        self.teams[1].validate().context("invalid opponent team")?;
        ensure!(self.seed != 0, "use a nonzero game RNG seed");
        ensure!(self.frame_budget > 0, "frame budget must be positive");
        let rom = match self.rom {
            Some(r) => r,
            None => Rom::configured()?,
        };
        let mut emu = Emulator::new(rom)?;
        let mut trace = artifacts::Trace::new(format!(
            "Seed: {:#010x}\nPlayer: {:?}\nOpponent: {:?}\n",
            self.seed, self.teams[0], self.teams[1]
        ));
        let state = setup::initialize(&mut emu, &self.teams, self.seed)
            .and_then(|()| State::read(&emu, crate::Outcome::InProgress))
            .map_err(|err| {
                let note = artifacts::capture(&emu, &self.artifacts, &trace, &format!("{err:#}"));
                err.context(format!("starting battle: {note}"))
            })?;
        trace.log.push_str(&format!("Start: {state:?}\n"));
        Ok(Battle {
            emu,
            state,
            trace,
            root: self.artifacts,
            frame_budget: self.frame_budget,
            choices: Default::default(),
            number: 0,
            failed: false,
        })
    }
}

/// Keep this handle alive while asserting. An ordinary Rust assertion panic
/// captures the CGB frame and a replay trace during unwinding.
pub struct Battle {
    emu: Emulator,
    state: State,
    trace: artifacts::Trace,
    root: PathBuf,
    frame_budget: u32,
    choices: turn::Choices,
    number: u32,
    failed: bool,
}

impl Battle {
    pub fn builder(player: impl Into<Team>, opponent: impl Into<Team>) -> BattleBuilder {
        BattleBuilder {
            teams: [player.into(), opponent.into()],
            seed: 0x5043_5453,
            frame_budget: 1800,
            rom: None,
            artifacts: env::var_os("PC_ARTIFACTS")
                .map_or_else(|| PathBuf::from("artifacts"), PathBuf::from),
        }
    }

    pub fn new(player: impl Into<Team>, opponent: impl Into<Team>) -> Result<Self> {
        Self::builder(player, opponent).start()
    }

    pub fn state(&self) -> &State {
        &self.state
    }
    pub fn player(&self) -> &Active {
        &self.state.player
    }
    pub fn opponent(&self) -> &Active {
        &self.state.opponent
    }

    /// Read a 1-based party slot, including benched Pokémon.
    pub fn party(&self, side: Side, slot: u8) -> Result<Member> {
        state::party(&self.emu, side, slot)
    }

    /// Override the next N calls to BattleRandom on this turn only. The normal
    /// game RNG handles subsequent calls. Unconsumed values fail the turn.
    pub fn rolls(&mut self, bytes: impl IntoIterator<Item = u8>) -> &mut Self {
        self.choices.rolls.extend(bytes);
        self
    }

    /// Queue a replacement for a faint or pivot on the upcoming turn. Without
    /// an explicit choice the first healthy bench member is sent in.
    pub fn send_in(&mut self, side: Side, slot: u8) -> &mut Self {
        self.choices.replacements[side as usize].push_back(slot);
        self
    }

    /// Resolve exactly one turn. Player action first in the arguments, actual
    /// order decided by the engine. On error this battle cannot be resumed.
    pub fn turn(&mut self, player: impl Into<Action>, opponent: impl Into<Action>) -> Result<Turn> {
        ensure!(!self.failed, "cannot continue a failed battle");
        self.number += 1;
        let (p, o) = (player.into(), opponent.into());
        self.trace.start_turn(&self.emu);
        self.trace.log.push_str(&format!(
            "Turn {}: {p:?} vs {o:?} {:?}\n",
            self.number, self.choices
        ));
        match turn::execute(
            &mut self.emu,
            self.state,
            self.number,
            [p, o],
            &mut self.choices,
            self.frame_budget,
            &mut self.trace,
        ) {
            Ok(t) => {
                self.state = t.after;
                self.trace
                    .log
                    .push_str(&format!("First: {:?}\nAfter: {:?}\n", t.first, t.after));
                Ok(t)
            }
            Err(err) => {
                self.failed = true;
                let note =
                    artifacts::capture(&self.emu, &self.root, &self.trace, &format!("{err:#}"));
                Err(err.context(format!("turn {} ({p:?} vs {o:?}): {note}", self.number)))
            }
        }
    }

    /// Read-only access for assertions on additional RGBDS symbols.
    pub fn emulator(&self) -> &Emulator {
        &self.emu
    }

    pub fn screenshot(&self, path: impl AsRef<Path>) -> Result<()> {
        self.emu.screenshot(path)
    }
}

impl Drop for Battle {
    fn drop(&mut self) {
        if std::thread::panicking() && !self.failed {
            let note = artifacts::capture(
                &self.emu,
                &self.root,
                &self.trace,
                "test panicked (see test output)",
            );
            eprintln!("{note}");
        }
    }
}
