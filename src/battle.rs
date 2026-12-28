use crate::{
    Action, Active, Emulator, Member, Rom, Side, State, Team, Turn, artifacts, setup, state, turn,
};
use anyhow::{Context, Result, ensure};
use std::{
    env,
    path::{Path, PathBuf},
    sync::Arc,
};

mod safari;
mod wild;
pub use safari::{SafariAction, SafariBattle, SafariState, SafariTurn};
pub use wild::Roamer;

/// Select the game option for evolution after a level increase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evolution {
    /// The game checks for evolution after a victory.
    AfterBattle,
    /// The game can also check for evolution before the next opponent enters the battle.
    DuringBattle,
}

/// Select the prompt when a trainer sends the next member into battle.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BattleStyle {
    /// The game does not offer a switch.
    #[default]
    Set = 0,
    /// The prompt gives the name of the next opponent.
    Switch = 1 << 6,
    /// The prompt does not give the name of the next opponent.
    Predict = 1 << 7,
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
    stages: Vec<(Side, crate::Stat, i8)>,
    opening: [std::collections::VecDeque<u8>; 2],
    bag: Vec<(crate::Item, u8)>,
    seed: u32,
    frame_budget: u32,
    rules: crate::rules::Rules,
    time: TimeOfDay,
    style: BattleStyle,
    encounter: setup::Encounter,
    collection: crate::capture::Collection,
    entry: Option<crate::Mon>,
    rom: Option<Arc<Rom>>,
    artifacts: PathBuf,
}

impl BattleBuilder {
    /// Select a replacement if an entry effect causes a switch before turn 1.
    /// The first slot is 1. The game must use each selection before the first turn.
    pub fn send_in(mut self, side: Side, slot: u8) -> Self {
        self.opening[side as usize].push_back(slot);
        self
    }

    /// Set a stat stage after entry effects and before the first turn.
    /// Specify each side and stat once. The range is −6 to +6.
    pub fn stage(mut self, side: Side, stat: crate::Stat, value: i8) -> Self {
        self.stages.push((side, stat, value));
        self
    }

    /// Select the rules for a standard battle, an inverse battle, or a Battle Tower battle.
    pub fn format(mut self, format: crate::BattleFormat) -> Self {
        self.rules.format = format;
        self
    }

    /// Use the map for the environment and the weather check at battle entry.
    pub fn map(mut self, map: crate::Map) -> Self {
        self.rules.map = Some(map);
        self
    }

    /// Set the weekday for the daily weather check.
    pub fn weekday(mut self, day: crate::Weekday) -> Self {
        self.rules.day = day;
        self
    }

    /// Put the selected map in the weather report for the day.
    pub fn forecast(mut self, forecast: crate::Forecast) -> Self {
        self.rules.forecast = Some(forecast);
        self
    }

    /// Enable experience points. Select when the game can check for evolution.
    pub fn evolution(mut self, timing: Evolution) -> Self {
        self.rules.evolution = timing;
        if self.rules.experience == crate::Experience::Off {
            self.rules.experience = crate::Experience::Fixed;
        }
        self
    }

    /// Select the formula for experience points or disable experience.
    pub fn experience(mut self, value: crate::Experience) -> Self {
        self.rules.experience = value;
        self
    }

    /// Select the effect and the limit of effort values.
    pub fn effort(mut self, value: crate::Effort) -> Self {
        self.rules.effort = value;
        self
    }

    /// Enable or disable abilities on both teams.
    pub fn abilities(mut self, enabled: bool) -> Self {
        self.rules.abilities = enabled;
        self
    }

    /// Enable or disable the stat changes from natures.
    pub fn natures(mut self, enabled: bool) -> Self {
        self.rules.natures = enabled;
        self
    }

    /// Use the maximum DV for each stat, without a change to the stored DVs.
    pub fn perfect_dvs(mut self, enabled: bool) -> Self {
        self.rules.perfect_dvs = enabled;
        self
    }

    /// Enable or disable the bonuses from high friendship.
    pub fn affection(mut self, enabled: bool) -> Self {
        self.rules.affection = enabled;
        self
    }

    /// Use the category of each move. If false, the type sets the damage category.
    pub fn move_split(mut self, enabled: bool) -> Self {
        self.rules.move_split = enabled;
        self
    }

    /// Set the battle style for trainer replacements.
    pub fn style(mut self, style: BattleStyle) -> Self {
        self.style = style;
        self
    }

    /// Select a trainer class for its decisions, items, and prize. The default is Youngster.
    pub fn trainer(mut self, class: crate::Trainer) -> Self {
        self.encounter = setup::Encounter::Trainer(class);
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

    /// Select a special wild battle instead of a regular encounter.
    pub fn wild_kind(mut self, kind: crate::WildKind) -> Self {
        self.encounter = setup::Encounter::Special(kind);
        self
    }

    /// Select a Bug-Catching Contest encounter. The player has one member.
    pub fn contest(mut self, park_balls: u8) -> Self {
        self.encounter = setup::Encounter::Contest(park_balls);
        self
    }

    /// Set the earlier contest entry and its Pokédex record.
    /// A new capture gives a choice of the two entries.
    pub fn previous_entry(mut self, entry: crate::Mon) -> Self {
        self.entry = Some(entry);
        self
    }

    /// Add the wild opponent to the list of species that the player caught before this battle.
    pub fn caught_before(mut self) -> Self {
        self.collection.target = true;
        self
    }

    /// Register the plain form of each species as seen and caught.
    pub fn caught_species(mut self, entries: impl IntoIterator<Item = crate::Species>) -> Self {
        self.collection.species.extend(entries);
        self
    }

    /// Give the player the Catch Charm before battle.
    pub fn catch_charm(mut self) -> Self {
        self.collection.charm = true;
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
        self.start_with(|emu| State::read(emu, crate::Outcome::InProgress))
    }

    fn start_with<S: std::fmt::Debug>(
        self,
        read: impl FnOnce(&Emulator) -> Result<S>,
    ) -> Result<Battle<S>> {
        self.teams[0]
            .validate(self.rules.effort)
            .context("invalid player team")?;
        self.teams[1]
            .validate(self.rules.effort)
            .context("invalid opponent team")?;
        ensure!(
            self.rules.forecast.is_none() || self.rules.map.is_some(),
            "a forecast requires a map"
        );
        if self.encounter.is_wild() {
            ensure!(
                self.rules.format != crate::BattleFormat::Tower,
                "the Battle Tower requires a trainer"
            );
            ensure!(
                self.rules.format != crate::BattleFormat::Inverse
                    || self.encounter.battle_type() == 0,
                "an inverse battle cannot use the fishing battle type or another special encounter"
            );
            ensure!(
                self.teams[1].0.len() == 1,
                "a wild battle requires one opponent"
            );
        }
        ensure!(
            !self.collection.target || self.encounter.is_wild(),
            "caught_before requires a wild battle"
        );
        if let setup::Encounter::Contest(balls) = self.encounter {
            ensure!(
                (1..=20).contains(&balls),
                "a contest requires 1 to 20 Park Balls"
            );
            ensure!(
                self.teams[0].0.len() == 1,
                "a contest requires one player member"
            );
            if let Some(entry) = &self.entry {
                Team::from(entry.clone())
                    .validate(self.rules.effort)
                    .context("invalid contest entry")?;
            }
        } else {
            ensure!(self.entry.is_none(), "a previous entry requires a contest");
        }
        ensure!(
            self.stages.is_empty() || !matches!(self.encounter, setup::Encounter::Safari(_)),
            "a Safari battle has no stat stages"
        );
        for (i, &(side, stat, value)) in self.stages.iter().enumerate() {
            ensure!(
                (-6..=6).contains(&value),
                "{side:?} {stat:?} stage {value} is outside -6..=6"
            );
            ensure!(
                !self.stages[..i]
                    .iter()
                    .any(|&(other, key, _)| side == other && stat == key),
                "duplicate {side:?} {stat:?} stage"
            );
        }
        ensure!(self.seed != 0, "use a nonzero game RNG seed");
        ensure!(self.frame_budget > 0, "frame budget must be positive");
        let configured_rom = self.rom.is_none();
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
            "Encounter: {:?}\nStyle: {:?}\nRules: {:?}\nTime: {:?}\n",
            self.encounter, self.style, self.rules, self.time
        ));
        trace.log.push_str(&format!(
            "Bag: {:?}\nCollection: {:?}\nContest entry: {:?}\n",
            self.bag, self.collection, self.entry
        ));
        let state = setup::start(
            &mut emu,
            setup::Settings {
                teams: self.teams,
                seed: self.seed,
                rules: self.rules,
                time: self.time,
                style: self.style,
                encounter: self.encounter,
                bag: self.bag,
                collection: self.collection,
                entry: self.entry,
                opening: self.opening,
            },
            &mut trace,
            configured_rom,
        )
        .and_then(|()| {
            for &(side, stat, value) in &self.stages {
                let name = format!("{}StatLevels", side.names().1);
                let mut levels = emu.read::<7>(&name)?;
                let slot = &mut levels[stat as usize];
                trace.log.push_str(&format!(
                    "Initial {side:?} {stat:?} stage: {} -> {value}\n",
                    i16::from(*slot) - 7
                ));
                *slot = (value + 7) as u8;
                emu.write(&name, &levels)?;
            }
            read(&emu)
        })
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
            encounter: self.encounter,
        })
    }
}

/// Keep the battle in scope for each assertion.
/// If an assertion fails, the test software saves the display image and the trace.
pub struct Battle<S = State> {
    emu: Emulator,
    state: S,
    trace: artifacts::Trace,
    root: PathBuf,
    frame_budget: u32,
    choices: turn::Choices,
    number: u32,
    failed: bool,
    finished: bool,
    encounter: setup::Encounter,
}

impl Battle {
    /// Prepare the two teams. Use `start` after you select the options.
    pub fn builder(player: impl Into<Team>, opponent: impl Into<Team>) -> BattleBuilder {
        BattleBuilder {
            teams: [player.into(), opponent.into()],
            stages: Vec::new(),
            opening: Default::default(),
            bag: Vec::new(),
            seed: 0x5043_5453,
            frame_budget: 1800,
            rules: crate::rules::Rules::default(),
            time: TimeOfDay::Morning,
            style: BattleStyle::Set,
            encounter: setup::Encounter::Trainer(crate::trainer::YOUNGSTER),
            collection: crate::capture::Collection::default(),
            entry: None,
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

    pub fn player(&self) -> &Active {
        &self.state.player
    }
    pub fn opponent(&self) -> &Active {
        &self.state.opponent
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

    /// Get the Fight choices and the cause of each unavailable move.
    /// The checks use a copy of the emulator.
    pub fn fight_menu(&self, side: Side) -> Result<crate::FightMenu> {
        ensure!(
            !self.failed && self.state.outcome == crate::Outcome::InProgress,
            "a Fight menu requires an active battle"
        );
        crate::FightMenu::read(&mut self.emu.fork()?, &self.state, side)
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

    /// Supply random bytes for the opponent's move selection with `Auto`.
    /// The game can reject a roll if the move is unavailable.
    pub fn ai_move_rolls(&mut self, bytes: impl IntoIterator<Item = u8>) -> &mut Self {
        self.choices.ai_moves.extend(bytes);
        self
    }

    /// Supply a random byte for each optional trainer switch.
    pub fn ai_switch_rolls(&mut self, bytes: impl IntoIterator<Item = u8>) -> &mut Self {
        self.choices.ai_switches.extend(bytes);
        self
    }

    /// Read the two items available to the trainer.
    pub fn trainer_items(&self) -> Result<[crate::Item; 2]> {
        crate::ai::items(&self.emu)
    }

    /// Select Run in a wild battle. The game must permit another choice in the same turn.
    pub fn expect_run_refusal(&mut self) -> &mut Self {
        self.choices.retry_run = Some(Action::Run);
        self
    }

    /// Select Run in a trainer battle. Answer No before the next action.
    pub fn decline_forfeit(&mut self) -> &mut Self {
        self.choices.retry_run = Some(Action::Forfeit);
        self
    }

    /// Try an item before the turn. The game must refuse it and keep the quantity.
    pub fn expect_refusal(&mut self, selection: crate::ItemUse) -> &mut Self {
        self.choices.refusals.push_back(selection);
        self
    }

    /// Select a move in a second menu, for example the menu for Conversion.
    /// Each call supplies one choice. The game must use all choices in this turn.
    pub fn choose_move(&mut self, movement: crate::Move) -> &mut Self {
        self.choices.menu_moves.push_back(movement);
        self
    }

    /// Replace one move when the game offers a fifth move.
    pub fn replace_move(&mut self, old: crate::Move, new_move: crate::Move) -> &mut Self {
        self.choices.learning.push_back(crate::learn::Choice {
            new_move,
            replace: Some(old),
        });
        self
    }

    /// Decline a fifth move. The game must offer this move in the next turn or battle exit.
    pub fn decline_move(&mut self, new_move: crate::Move) -> &mut Self {
        self.choices.learning.push_back(crate::learn::Choice {
            new_move,
            replace: None,
        });
        self
    }

    /// Press B when the selected party slot starts to evolve.
    /// Give the choice before the turn or before finish. An unused choice is an error.
    pub fn cancel_evolution(&mut self, slot: u8) -> &mut Self {
        self.choices.cancel_evolutions.push_back(slot);
        self
    }

    /// Accept the next switch offer. Give the party slot to send into battle.
    pub fn switch_on_offer(&mut self, slot: u8) -> &mut Self {
        self.choices.offers.push_back(Some(slot));
        self
    }

    /// Require a switch offer. Keep the active member.
    pub fn decline_switch(&mut self) -> &mut Self {
        self.choices.offers.push_back(None);
        self
    }

    /// Select a replacement for the next turn.
    /// The default replacement is the first available member on the bench.
    pub fn send_in(&mut self, side: Side, slot: u8) -> &mut Self {
        self.choices.replacements[side as usize].push_back(slot);
        self
    }

    /// Supply bytes for direct BattleRandom calls that can be absent in this turn.
    /// Required bytes have priority. Range checks do not use these bytes.
    /// The turn reports the bytes that the game used. It discards the other bytes.
    pub fn optional_rolls(&mut self, bytes: impl IntoIterator<Item = u8>) -> &mut Self {
        self.choices.optional_rolls.bytes.extend(bytes);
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

    /// Complete the battle and let the game select the applicable post-battle effects.
    /// Use `party` to examine the result. The last turn keeps its original snapshots.
    pub fn finish(&mut self) -> Result<()> {
        self.finish_as(self.state.outcome)
    }
}

impl<S> Battle<S> {
    /// Get the last battle snapshot. The snapshot does not change when you call `finish`.
    pub fn state(&self) -> &S {
        &self.state
    }
    /// Get the messages from the last operation. Each turn and the battle exit start a new list.
    pub fn messages(&self) -> &crate::Messages {
        &self.trace.messages
    }

    /// Get each Pickup and Honey Gather check in game order after `finish`.
    pub fn reward_checks(&self) -> &[crate::RewardCheck] {
        &self.trace.rewards
    }

    /// Get the text from all phases of this battle, with the frame numbers.
    pub fn transcript(&self) -> &str {
        &self.trace.transcript
    }

    /// Read a PC box after a wild encounter. The first box and the first slot are 1.
    /// An empty slot gives `None`. The game checks the record in a copy of the emulator.
    pub fn boxed(&self, box_number: u8, slot: u8) -> Result<Option<Member>> {
        ensure!(
            self.encounter.is_wild(),
            "PC boxes require a wild encounter"
        );
        crate::capture::boxed(&self.emu, box_number, slot)
    }

    /// Check the plain form of one species in the Pokédex.
    pub fn pokedex(&self, species: crate::Species) -> Result<crate::Registration> {
        self.pokedex_form(species, crate::form::PLAIN)
    }

    /// Check one form without a change to the battle.
    pub fn pokedex_form(&self, species: crate::Species, form: u8) -> Result<crate::Registration> {
        crate::capture::registration(&self.emu, species, form)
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
        self.money_at("wMoney")
    }

    /// Get the coins from Pay Day. Read this amount before `finish` applies the Amulet Coin bonus.
    pub fn pay_day_money(&self) -> Result<u32> {
        self.money_at("wPayDayMoney")
    }

    fn money_at(&self, label: &str) -> Result<u32> {
        let [hi, mid, lo] = self.emu.read(label)?;
        Ok(u32::from_be_bytes([0, hi, mid, lo]))
    }

    /// Set the next accuracy roll for one side. Use a value from 0 to 99.
    /// If the move skips the accuracy check, the unused value causes an error.
    pub fn accuracy_roll(&mut self, side: Side, value: u8) -> &mut Self {
        self.choices.accuracy[side as usize].push_back(value);
        self
    }

    /// Set the random byte for the final Speed tie between two actions.
    /// With equal priority, an odd value selects the player. An even value selects the opponent.
    pub fn speed_tie_roll(&mut self, value: u8) -> &mut Self {
        self.choices.ties.push_back(value);
        self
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

    /// Set a value for a range check that can be absent in this turn.
    /// Required values and accuracy checks have priority.
    pub fn optional_roll_in(&mut self, limit: u8, value: u8) -> &mut Self {
        self.choices.optional_rolls.ranges.push_back((limit, value));
        self
    }

    /// Set the next item roll for Pickup after battle. Use a value from 0 to 99.
    /// Use `roll_in(10, 0)` before this call to make Pickup succeed.
    pub fn pickup_roll(&mut self, value: u8) -> &mut Self {
        self.choices.pickup.push_back(value);
        self
    }

    /// Set the next random byte for the rare Pickup table.
    /// The game uses this byte only for an item roll of 0 or 1.
    pub fn rare_pickup_byte(&mut self, value: u8) -> &mut Self {
        self.choices.rare_pickup.push_back(value);
        self
    }

    /// Set one random byte for the critical capture check.
    pub fn critical_capture_roll(&mut self, value: u8) -> &mut Self {
        self.choices.critical_capture.push_back(value);
        self
    }

    /// Set the random bytes for the shake checks after a ball throw.
    /// The game skips these checks for a guaranteed capture.
    pub fn shake_rolls(&mut self, bytes: impl IntoIterator<Item = u8>) -> &mut Self {
        self.choices.shakes.extend(bytes);
        self
    }

    fn finish_as(&mut self, outcome: crate::Outcome) -> Result<()> {
        ensure!(!self.failed, "cannot continue a failed battle");
        ensure!(!self.finished, "battle exit already complete");
        ensure!(
            outcome != crate::Outcome::InProgress,
            "the battle is still in progress"
        );
        self.trace.log.push_str(&format!("Finish: {outcome:?}\n"));
        self.trace.start_messages("Finish");
        let image = match outcome {
            crate::Outcome::Won => "victory.png",
            crate::Outcome::Caught => "capture.png",
            crate::Outcome::Escaped => "escape.png",
            crate::Outcome::Fled => "fled.png",
            crate::Outcome::OutOfBalls => "out-of-balls.png",
            crate::Outcome::Lost => "loss.png",
            crate::Outcome::Draw => "draw.png",
            crate::Outcome::InProgress => unreachable!(),
        };
        self.trace.checkpoint(&self.emu, image);
        let result = turn::finish(
            &mut self.emu,
            outcome,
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

impl<S> Drop for Battle<S> {
    fn drop(&mut self) {
        if std::thread::panicking() && !self.failed {
            let note = artifacts::capture(
                &self.emu,
                &self.root,
                &self.trace,
                &artifacts::panic_reason(),
            );
            eprintln!("{note}");
        }
    }
}
