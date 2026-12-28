use crate::{
    Action, Active, Emulator, Member, Rom, Side, State, Team, Turn, artifacts, setup, state, turn,
};
use anyhow::{Context, Result, ensure};
use std::{
    env,
    path::{Path, PathBuf},
    sync::Arc,
};

/// Select the game option for evolution after a level increase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evolution {
    /// The game checks for evolution after a victory.
    AfterBattle,
    /// The game can also check for evolution before the next opponent enters the battle.
    DuringBattle,
}

/// The game uses this value for time limits on evolution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TimeOfDay {
    Morning = 0,
    Day = 1,
    Night = 2,
    Evening = 3,
}

/// Each call to `start` makes a new emulator and cartridge.
#[derive(Clone)]
#[must_use]
pub struct BattleBuilder {
    teams: [Team; 2],
    bag: Vec<(crate::Item, u8)>,
    seed: u32,
    frame_budget: u32,
    evolution: Option<Evolution>,
    time: TimeOfDay,
    encounter: setup::Encounter,
    caught_before: bool,
    rom: Option<Arc<Rom>>,
    artifacts: PathBuf,
}

impl BattleBuilder {
    /// Enable experience points. Select when the game can check for evolution.
    pub fn evolution(mut self, timing: Evolution) -> Self {
        self.evolution = Some(timing);
        self
    }

    /// Start a wild battle. The opponent team must have one member.
    pub fn wild(self) -> Self {
        self.wild_at(crate::WildLocation::Land)
    }

    /// Select a wild battle and its location.
    pub fn wild_at(mut self, location: crate::WildLocation) -> Self {
        self.encounter = setup::Encounter::Wild(location);
        self
    }

    /// Add the wild opponent to the list of species that the player caught before this battle.
    pub fn caught_before(mut self) -> Self {
        self.caught_before = true;
        self
    }

    /// Add items to the Bag. Each pair gives the item and a quantity from 1 to 99.
    pub fn bag(mut self, items: impl IntoIterator<Item = (crate::Item, u8)>) -> Self {
        self.bag.extend(items);
        self
    }

    /// Set the time of day before the battle.
    pub fn time_of_day(mut self, time: TimeOfDay) -> Self {
        self.time = time;
        self
    }

    /// Set the four bytes of `wRNGState` before `DoBattle`. The game also reads `DIV`.
    pub fn seed(mut self, seed: u32) -> Self {
        self.seed = seed;
        self
    }

    /// Set the maximum number of emulator frames for one turn.
    pub fn frame_budget(mut self, frames: u32) -> Self {
        self.frame_budget = frames;
        self
    }

    /// Select a game build for this battle. This selection has priority over `PC_ROM`.
    pub fn rom(mut self, rom: Arc<Rom>) -> Self {
        self.rom = Some(rom);
        self
    }

    /// Select the directory for the failure files.
    pub fn artifacts(mut self, root: impl Into<PathBuf>) -> Self {
        self.artifacts = root.into();
        self
    }

    /// Start the emulator. Stop before the first turn.
    pub fn start(self) -> Result<Battle> {
        self.teams[0].validate().context("invalid player team")?;
        self.teams[1].validate().context("invalid opponent team")?;
        if matches!(self.encounter, setup::Encounter::Wild(_)) {
            ensure!(
                self.teams[1].0.len() == 1,
                "a wild battle requires one opponent"
            );
        }
        ensure!(
            !self.caught_before || matches!(self.encounter, setup::Encounter::Wild(_)),
            "caught_before requires a wild battle"
        );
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
        trace.log.push_str(&format!(
            "Encounter: {:?}\nEvolution: {:?}\nTime: {:?}\n",
            self.encounter, self.evolution, self.time
        ));
        trace.log.push_str(&format!(
            "Bag: {:?}\nCaught before: {}\n",
            self.bag, self.caught_before
        ));
        let state = setup::initialize(
            &mut emu,
            &self.teams,
            setup::Settings {
                seed: self.seed,
                evolution: self.evolution,
                time: self.time,
                encounter: self.encounter,
                bag: &self.bag,
                caught_before: self.caught_before,
            },
            &mut trace,
        )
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
            finished: false,
        })
    }
}

/// Keep the battle in scope for each assertion.
/// If an assertion fails, the test software saves the display image and the trace.
pub struct Battle {
    emu: Emulator,
    state: State,
    trace: artifacts::Trace,
    root: PathBuf,
    frame_budget: u32,
    choices: turn::Choices,
    number: u32,
    failed: bool,
    finished: bool,
}

impl Battle {
    /// Prepare the two teams. Use `start` after you select the options.
    pub fn builder(player: impl Into<Team>, opponent: impl Into<Team>) -> BattleBuilder {
        BattleBuilder {
            teams: [player.into(), opponent.into()],
            bag: Vec::new(),
            seed: 0x5043_5453,
            frame_budget: 1800,
            evolution: None,
            time: TimeOfDay::Morning,
            encounter: setup::Encounter::Trainer,
            caught_before: false,
            rom: None,
            artifacts: env::var_os("PC_ARTIFACTS")
                .map_or_else(|| PathBuf::from("artifacts"), PathBuf::from),
        }
    }

    /// Start a battle with the default options. The game gives no experience points.
    pub fn new(player: impl Into<Team>, opponent: impl Into<Team>) -> Result<Self> {
        Self::builder(player, opponent).start()
    }

    /// Start a wild battle with the specified opponent.
    pub fn wild(player: impl Into<Team>, opponent: crate::Mon) -> Result<Self> {
        Self::builder(player, opponent).wild().start()
    }

    /// Get the last battle snapshot. The snapshot does not change when you call `finish`.
    pub fn state(&self) -> &State {
        &self.state
    }
    pub fn player(&self) -> &Active {
        &self.state.player
    }
    pub fn opponent(&self) -> &Active {
        &self.state.opponent
    }

    /// Get the messages from the last operation. Each turn and the battle exit start a new list.
    pub fn messages(&self) -> &crate::Messages {
        &self.trace.messages
    }

    /// Get the text from all phases of this battle, with the frame numbers.
    pub fn transcript(&self) -> &str {
        &self.trace.transcript
    }

    /// Get Speed after stat changes, status, abilities, and items.
    /// A copy of the emulator calls the game routine. This check does not advance the battle.
    pub fn effective_speed(&self, side: Side) -> Result<u16> {
        ensure!(
            !self.finished && !self.failed,
            "effective Speed requires an active battle"
        );
        let mut emu = self.emu.fork()?;
        emu.set("hBattleTurn", side as u8)?;
        let cpu = emu.call("GetSpeed")?;
        Ok(u16::from_be_bytes([cpu.b, cpu.c]))
    }

    /// Check a move or a switch without a turn. An invalid choice gives the cause.
    /// The check uses a copy of the emulator and does not use the next random values.
    pub fn check_action(&self, side: Side, action: impl Into<Action>) -> Result<()> {
        ensure!(
            !self.failed && self.state.outcome == crate::Outcome::InProgress,
            "action check requires an active battle"
        );
        let mut emu = self.emu.fork()?;
        turn::validate(&mut emu, &self.state, side, action.into())?;
        Ok(())
    }

    /// Count the specified item in all pockets of the Bag.
    pub fn quantity(&self, item: crate::Item) -> Result<u16> {
        crate::bag::quantity(&self.emu, item)
    }

    /// Read the party record for an active member or a member on the bench.
    /// The first slot is 1.
    pub fn party(&self, side: Side, slot: u8) -> Result<Member> {
        state::party(&self.emu, side, slot)
    }

    /// Get the experience points of a party member. The first slot is 1.
    pub fn experience(&self, side: Side, slot: u8) -> Result<u32> {
        self.party(side, slot)?;
        let prefix = side.names().2;
        let [hi, mid, lo] = self.emu.read(&format!("{prefix}Mon{slot}Exp"))?;
        Ok(u32::from_be_bytes([0, hi, mid, lo]))
    }

    /// Read HP, Attack, Defense, Speed, Special Attack, and Special Defense effort values, in that order.
    pub fn evs(&self, side: Side, slot: u8) -> Result<[u8; 6]> {
        self.party(side, slot)?;
        let prefix = side.names().2;
        self.emu.read(&format!("{prefix}Mon{slot}EVs"))
    }

    /// Get the friendship value in a party record.
    pub fn happiness(&self, side: Side, slot: u8) -> Result<u8> {
        self.party(side, slot)?;
        let prefix = side.names().2;
        self.emu.byte(&format!("{prefix}Mon{slot}Happiness"))
    }

    /// Get the amount in the wallet. Use `finish` before you check a prize.
    pub fn money(&self) -> Result<u32> {
        let [hi, mid, lo] = self.emu.read("wMoney")?;
        Ok(u32::from_be_bytes([0, hi, mid, lo]))
    }

    /// Supply the next return bytes for `BattleRandom` for one turn or the battle exit.
    /// The game supplies subsequent values. Unused bytes cause an error.
    pub fn rolls(&mut self, bytes: impl IntoIterator<Item = u8>) -> &mut Self {
        self.choices.rolls.extend(bytes);
        self
    }

    /// Set the next result of `BattleRandomRange` for this limit. The upper limit is exclusive.
    /// The game can make other random choices first. This value has priority over `rolls`.
    pub fn roll_in(&mut self, limit: u8, value: u8) -> &mut Self {
        self.choices.ranges.push_back((limit, value));
        self
    }

    /// Try an item before the turn. The game must refuse it and keep the quantity.
    pub fn expect_refusal(&mut self, selection: crate::ItemUse) -> &mut Self {
        self.choices.refusals.push_back(selection);
        self
    }

    /// Set the random bytes for the shake checks after a ball throw.
    /// The game skips these checks for a guaranteed capture.
    pub fn shake_rolls(&mut self, bytes: impl IntoIterator<Item = u8>) -> &mut Self {
        self.choices.shakes.extend(bytes);
        self
    }

    /// Select a move in a second menu, for example the menu for Conversion.
    /// Each call supplies one choice. The game must use all choices in this turn.
    pub fn choose_move(&mut self, movement: crate::Move) -> &mut Self {
        self.choices.menu_moves.push_back(movement);
        self
    }

    /// Select a replacement for the next turn.
    /// The default replacement is the first available member on the bench.
    pub fn send_in(&mut self, side: Side, slot: u8) -> &mut Self {
        self.choices.replacements[side as usize].push_back(slot);
        self
    }

    /// Do one turn. Specify the player action first. The game sets the action order.
    /// If a turn fails, start a new battle.
    pub fn turn(&mut self, player: impl Into<Action>, opponent: impl Into<Action>) -> Result<Turn> {
        ensure!(!self.failed, "cannot continue a failed battle");
        self.number += 1;
        let (p, o) = (player.into(), opponent.into());
        self.trace.start_turn(&self.emu, self.number);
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

    /// Complete the victory sequence, evolution checks, and post-battle abilities after a win.
    /// Use `party` to examine the result. The last turn keeps its original snapshots.
    pub fn finish(&mut self) -> Result<()> {
        ensure!(!self.failed, "cannot continue a failed battle");
        ensure!(!self.finished, "battle exit already complete");
        ensure!(
            self.state.outcome == crate::Outcome::Won,
            "finish requires a victory"
        );
        self.trace.log.push_str("Finish: victory\n");
        self.trace.start_messages("Finish");
        self.trace.checkpoint(&self.emu, "victory.png");
        let result = turn::finish(
            &mut self.emu,
            &mut self.choices,
            self.frame_budget,
            &mut self.trace,
        );
        if let Err(err) = result {
            self.failed = true;
            let note = artifacts::capture(&self.emu, &self.root, &self.trace, &format!("{err:#}"));
            return Err(err.context(format!("battle exit: {note}")));
        }
        self.finished = true;
        for n in 1..=self.emu.byte("wPartyCount")? {
            let member = self.party(Side::Player, n)?;
            self.trace
                .log
                .push_str(&format!("Final player slot {n}: {member:?}\n"));
        }
        Ok(())
    }

    /// Use other RGBDS symbols in assertions.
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
