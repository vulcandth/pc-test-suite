//! The test supplies both actions. The game calculates the results and the effects at the end of the turn.
use crate::{
    Emulator, Move, Outcome, Side, State,
    emulator::{FRAME, RETURN},
    state::party,
};
use anyhow::{Context, Result, bail, ensure};
use std::collections::VecDeque;
use vibe_emu_core::debug::Register;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Move(Move),
    /// Change the active member. The first slot is 1.
    Switch(u8),
    /// Use an item from the Bag.
    Item(crate::ItemUse),
    /// Try to escape from a wild battle.
    Run,
    /// Let the game continue a move or complete a recharge.
    Continue,
}

impl From<Move> for Action {
    fn from(movement: Move) -> Self {
        Self::Move(movement)
    }
}

pub fn switch(slot: u8) -> Action {
    Action::Switch(slot)
}

/// This record contains the results of one turn. Subsequent turns do not change these snapshots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turn {
    pub number: u32,
    /// The game calculates this value before the capture checks. A value of 255 guarantees success.
    pub catch_rate: Option<u8>,
    /// The game displays these messages in this turn.
    pub messages: crate::Messages,
    pub first: Side,
    pub before: State,
    /// This snapshot shows the state before the second action or at the end of the battle.
    pub after_first: State,
    /// This snapshot shows the state before the effects at the end of the turn.
    /// If a move ends the battle, this field contains the final state.
    pub before_residual: State,
    pub after: State,
}

#[derive(Default, Debug)]
pub(crate) struct Choices {
    pub rolls: VecDeque<u8>,
    pub ranges: VecDeque<(u8, u8)>,
    pub menu_moves: VecDeque<Move>,
    pub refusals: VecDeque<crate::ItemUse>,
    pub shakes: VecDeque<u8>,
    pub replacements: [VecDeque<u8>; 2],
}

impl Choices {
    fn check_ranges(&self) -> Result<()> {
        for &(limit, value) in &self.ranges {
            ensure!(value < limit, "roll {value} is outside 0..{limit}");
        }
        Ok(())
    }

    fn handle_roll(
        &mut self,
        emu: &mut Emulator,
        limit: Option<u8>,
        trace: &mut crate::artifacts::Trace,
    ) -> Result<()> {
        let selected = self
            .ranges
            .iter()
            .position(|&(bound, _)| Some(bound) == limit);
        let value = match selected {
            Some(index) => self.ranges.remove(index).map(|(_, value)| value),
            None => self.rolls.pop_front(),
        };
        if let Some(value) = value {
            trace
                .log
                .push_str(&format!("BattleRandom: {value}, limit {limit:?}\n"));
            emu.set("hRandomSub", value)?;
            emu.ret(value, if value == 0 { 0x80 } else { 0 })?;
        } else {
            emu.gb.step();
        }
        Ok(())
    }

    fn check_used(&self) -> Result<()> {
        ensure!(self.refusals.is_empty(), "unused Bag refusal");
        ensure!(
            self.shakes.is_empty(),
            "{} unused shake rolls",
            self.shakes.len()
        );
        ensure!(
            self.rolls.is_empty(),
            "{} unused BattleRandom overrides",
            self.rolls.len()
        );
        ensure!(
            self.ranges.is_empty(),
            "unused BattleRandomRange values (limit, value): {:?}",
            self.ranges
        );
        ensure!(
            self.menu_moves.is_empty(),
            "unused move menu choices: {:?}",
            self.menu_moves
        );
        ensure!(
            self.replacements.iter().all(VecDeque::is_empty),
            "unused replacement choice"
        );
        Ok(())
    }
}

fn check_switch(emu: &Emulator, side: Side, slot: u8) -> Result<()> {
    ensure!(
        slot != side.slot(emu)?,
        "{side:?} slot {slot} is already active"
    );
    ensure!(
        !party(emu, side, slot)?.fainted(),
        "{side:?} slot {slot} has fainted"
    );
    Ok(())
}

fn replace(emu: &mut Emulator, side: Side, choices: &mut Choices) -> Result<()> {
    let (_, prefix, team) = side.names();
    let slot = if let Some(next) = choices.replacements[side as usize].pop_front() {
        check_switch(emu, side, next)?;
        next
    } else {
        let active = side.slot(emu)?;
        let count = emu.byte(&format!("{team}Count"))?;
        let mut next = None;
        for n in 1..=count {
            if n != active && !party(emu, side, n)?.fainted() {
                next = Some(n);
                break;
            }
        }
        next.with_context(|| format!("no replacement on {side:?} team"))?
    };
    emu.set(&format!("{prefix}SwitchTarget"), slot)?;
    emu.ret(slot, 0)
}

// The validation routines are in the same bank as BattleTurn.
// CheckUsableMove gets the slot index in register A. Its first slot is 0.
pub(crate) fn validate(
    emu: &mut Emulator,
    state: &State,
    side: Side,
    action: Action,
) -> Result<Option<u8>> {
    emu.set("hBattleTurn", side as u8)?;
    let locked = emu.call("CheckLockedIn")?.a != 0;
    if locked {
        ensure!(
            action == Action::Continue,
            "{side:?} is locked into a move, use Continue"
        );
        return Ok(None);
    }
    match action {
        Action::Continue => bail!("{side:?} is not locked into a move"),
        Action::Item(selection) => {
            ensure!(side == Side::Player, "only the player can use the Bag");
            selection.validate(emu)?;
            Ok(None)
        }
        Action::Run => {
            ensure!(
                side == Side::Player && emu.byte("wBattleMode")? == 1,
                "Run requires a player in a wild battle"
            );
            Ok(None)
        }
        Action::Switch(slot) => {
            check_switch(emu, side, slot)?;
            ensure!(
                emu.call("UserCanSwitch")?.f & 0x80 != 0,
                "{side:?} is trapped"
            );
            Ok(None)
        }
        Action::Move(Move::STRUGGLE) => {
            ensure!(
                emu.call("CheckUsableMoves")?.a != 0,
                "{side:?} has usable moves, cannot use Struggle"
            );
            Ok(None)
        }
        Action::Move(movement) => {
            let active = state.active(side);
            let slot = active
                .moves
                .iter()
                .position(|&m| m == movement && m != Move::NO_MOVE)
                .with_context(|| {
                    format!("{side:?} {:?} does not know {movement:?}", active.species)
                })? as u8;
            emu.register(Register::AF, u16::from(slot) << 8);
            let reason = emu.call("CheckUsableMove")?.a;
            if reason != 0 {
                let description = match reason {
                    1 => "no PP left",
                    2 => "disabled",
                    3 => "Choice item lock",
                    4 => "Assault Vest",
                    5 => "Encore",
                    6 => "Gorilla Tactics",
                    _ => "unknown restriction",
                };
                bail!("{side:?} cannot use {movement:?}: {description} ({reason})");
            }
            Ok(Some(slot))
        }
    }
}

const BAG_HOOKS: &[&str] = &[
    "BattlePack",
    "PartyMenuSelect",
    "BattleMenu_SafariBall.UseItem",
    "BattleMenu_SafariBall.run",
    "GetPokeBallWobble.checkwobble",
    "CheckCriticalCapture",
];

const HOOKS: &[&str] = &[
    "BattleTurn",
    "Crash",
    "WinTrainerBattle",
    "ResolveFaints.won",
    "LostBattle",
    "AIChooseMove",
    "AI_MaybeSwitch",
    "AI_TryItem",
    "BattleMenu.loop",
    "DoMenuJoypadLoop",
    "MoveSelectionScreen.place_textbox_start_over",
    "GetPlayerSwitchTarget",
    "GetEnemySwitchTarget",
    "BattleTurn.do_move",
    "HandleBetweenTurnEffects",
    "TryToEvolve",
    "UpdateSpeciesNameIfNotNicknamed",
    "BattleRandomRange.loop2",
    "BattleRandom",
];

pub(crate) fn execute(
    emu: &mut Emulator,
    before: State,
    number: u32,
    [player, opponent]: [Action; 2],
    choices: &mut Choices,
    frame_budget: u32,
    trace: &mut crate::artifacts::Trace,
) -> Result<Turn> {
    ensure!(
        before.outcome == Outcome::InProgress,
        "battle already ended ({:?})",
        before.outcome
    );
    choices.check_ranges()?;
    let previous = emu.byte("hBattleTurn")?;
    let player_move = validate(emu, &before, Side::Player, player)?;
    let enemy_move = validate(emu, &before, Side::Opponent, opponent)?;
    emu.set("hBattleTurn", previous)?;
    emu.jump("BattleTurn")?;
    let item_turn = matches!(player, Action::Item(_)) || !choices.refusals.is_empty();
    let menu_hooks = if item_turn { BAG_HOOKS } else { &[] };
    let labels = HOOKS.iter().chain(menu_hooks).copied();
    let mut points = labels
        .clone()
        .map(|label| emu.breakpoint(label))
        .collect::<Result<Vec<_>>>()?;
    points.push(RETURN);
    let deadline = emu.gb.elapsed_dots() + FRAME * u64::from(frame_budget);
    let mut first = None;
    let mut after_first = None;
    let mut before_residual = None;
    let mut player_chosen = false;
    let mut bag = crate::bag::Menu::default();
    let mut caught = false;
    let mut catch_rate = None;
    let mut enemy_chosen = false;
    let mut range = None;
    let mut move_chosen = false;
    let mut last = "BattleTurn";
    emu.gb.step(); // move past the starting breakpoint
    let outcome = loop {
        let hit = crate::messages::until(emu, &points, deadline, trace)
            .with_context(|| format!("after {last}"))?;
        if hit == RETURN && caught {
            first.get_or_insert(Side::Player);
            break Outcome::Caught;
        }
        let escape = player == Action::Run
            || matches!(player, Action::Item(choice) if choice.item == crate::item::POKE_DOLL);
        if hit == RETURN && escape && emu.byte("wBattleResult")? & 3 == 2 {
            first.get_or_insert(Side::Player);
            break Outcome::Escaped;
        }
        ensure!(
            hit != RETURN,
            "DoBattle returned unexpectedly at {}",
            emu.location()
        );
        let label = labels
            .clone()
            .zip(&points)
            .find_map(|(label, &point)| (point == hit).then_some(label))
            .context("unexpected turn breakpoint")?;
        last = label;
        match label {
            "BattleTurn" => break Outcome::InProgress,
            // Stop before reward dialogue or overworld scripts can modify state.
            "WinTrainerBattle" | "ResolveFaints.won" => break Outcome::Won,
            "LostBattle" => break Outcome::Lost,
            "Crash" => bail!("game crash, code {}", emu.gb.inspect().cpu().a),
            "AIChooseMove" => {
                ensure!(
                    !enemy_chosen && opponent != Action::Continue,
                    "unexpected enemy selection"
                );
                enemy_chosen = true;
                match opponent {
                    Action::Move(m) => {
                        emu.set("wCurEnemyMove", m.id())?;
                        emu.set("wCurEnemyMoveNum", enemy_move.unwrap_or(0xff))?;
                    }
                    Action::Switch(n) => emu.set("wEnemySwitchTarget", n)?,
                    Action::Continue | Action::Run | Action::Item(_) => unreachable!(),
                }
                emu.ret(0, 0x80)?;
            }
            "AI_MaybeSwitch" | "AI_TryItem" => emu.ret(0, 0x80)?,
            "BattleMenu.loop" => {
                bag.returned(emu, trace)?;
                if let Some(choice) = choices.refusals.pop_front() {
                    bag.open(emu, choice, true)?;
                    continue;
                }
                ensure!(
                    !player_chosen && player != Action::Continue,
                    "unexpected player selection"
                );
                player_chosen = true;
                if let Action::Item(choice) = player {
                    bag.open(emu, choice, false)?;
                    continue;
                }
                if player == Action::Run {
                    emu.jump("BattleMenu_Run")?;
                    continue;
                }
                if let Action::Switch(n) = player {
                    emu.set("wPlayerSwitchTarget", n)?;
                    emu.set("wBattlePlayerAction", 1)?;
                }
                emu.jump("BattleMenu_Fight")?;
            }
            "CheckCriticalCapture" => {
                let value = emu.byte("wFinalCatchRate")?;
                trace.log.push_str(&format!(
                    "Catch rate: {value}, base {}, time {}, environment {}, battle type {}, turn {}\n",
                    emu.byte("wEnemyMonCatchRate")?, emu.byte("wTimeOfDay")?,
                    emu.byte("wEnvironment")?, emu.byte("wBattleType")?, emu.byte("wTotalBattleTurns")?,
                ));
                catch_rate = Some(value);
                emu.gb.step();
            }
            "GetPokeBallWobble.checkwobble" => {
                if let Some(roll) = choices.shakes.pop_front() {
                    let random = emu.breakpoint("Random")?;
                    let crash = emu.breakpoint("Crash")?;
                    ensure!(
                        emu.until(&[random, crash], deadline)? == random,
                        "game crash before a shake check"
                    );
                    trace.log.push_str(&format!(
                        "Shake: {roll}, limit {}\n",
                        emu.gb.inspect().cpu().b
                    ));
                    emu.ret(roll, 0)?;
                } else {
                    emu.gb.step();
                }
            }
            "BattlePack" => bag.select_item(emu)?,
            "PartyMenuSelect" => bag.open_party(emu)?,
            "BattleMenu_SafariBall.UseItem" => {
                bag.accepted()?;
                emu.gb.step();
            }
            "BattleMenu_SafariBall.run" => {
                caught = true;
                emu.gb.step();
            }
            "DoMenuJoypadLoop" => {
                if bag.choose_target(emu)? {
                    continue;
                }
                // Supply the cursor position and the A button to the move menu.
                // The game checks the move and the Choice item.
                let menu = emu.byte("wMoveSelectionMenuType")?;
                let slot = if matches!(menu, 1 | 2) {
                    let choice = choices
                        .menu_moves
                        .pop_front()
                        .context("the game opened another menu. Use choose_move before the turn")?;
                    let moves = if menu == 1 {
                        party(emu, Side::Player, emu.byte("wCurPartyMon")? + 1)?
                            .moves
                            .map(Move::id)
                    } else {
                        emu.read::<4>("wListMoves_MoveIndicesBuffer")?
                    };
                    moves
                        .iter()
                        .position(|&m| choice != Move::NO_MOVE && m == choice.id())
                        .with_context(|| format!("{choice:?} is not in the move menu"))?
                        as u8
                } else {
                    ensure!(!move_chosen, "game requested a second move selection");
                    move_chosen = true;
                    player_move.context("unexpected game menu during turn")?
                };
                emu.set("wMenuCursorY", slot + 1)?;
                emu.ret(1, 0)?;
            }
            "MoveSelectionScreen.place_textbox_start_over" => bail!("game rejected {player:?}"),
            "GetPlayerSwitchTarget" => replace(emu, Side::Player, choices)?,
            "GetEnemySwitchTarget" => replace(emu, Side::Opponent, choices)?,
            "BattleTurn.do_move" => {
                let side = if emu.byte("hBattleTurn")? == 0 {
                    Side::Player
                } else {
                    Side::Opponent
                };
                if let Some(first_side) = first {
                    ensure!(
                        after_first.is_none() && side != first_side,
                        "unexpected move order"
                    );
                    let state = State::read(emu, Outcome::InProgress)?;
                    trace
                        .log
                        .push_str(&format!("After {first_side:?}: {state:?}\n"));
                    trace.checkpoint(emu, "after-first.png");
                    after_first = Some(state);
                } else {
                    first = Some(side);
                }
                emu.gb.step();
            }
            "HandleBetweenTurnEffects" => {
                ensure!(
                    before_residual.is_none(),
                    "unexpected second residual phase"
                );
                let state = State::read(emu, Outcome::InProgress)?;
                trace.log.push_str(&format!("Before residual: {state:?}\n"));
                trace.checkpoint(emu, "before-residual.png");
                before_residual = Some(state);
                emu.gb.step();
            }
            "TryToEvolve" => {
                trace.log.push_str("Evolution during battle\n");
                trace.checkpoint(emu, "before-evolution.png");
                emu.gb.step();
            }
            "UpdateSpeciesNameIfNotNicknamed" => {
                trace.evolved();
                emu.gb.step();
            }
            "BattleRandomRange.loop2" => {
                // Register B contains the upper limit before the call.
                // The game rejects values and calculates the remainder.
                range = Some(emu.gb.inspect().cpu().b);
                emu.gb.step();
            }
            "BattleRandom" => {
                choices.handle_roll(emu, range.take(), trace)?;
            }
            _ => unreachable!(),
        }
    };
    choices.check_used()?;
    ensure!(
        player_chosen == (player != Action::Continue)
            && enemy_chosen == (opponent != Action::Continue),
        "game did not request both expected decisions"
    );
    ensure!(
        move_chosen == player_move.is_some(),
        "player move was not selected"
    );
    let after = State::read(emu, outcome)?;
    ensure!(
        outcome != Outcome::InProgress || (after_first.is_some() && before_residual.is_some()),
        "turn did not reach both actions and residual effects"
    );
    ensure!(
        after.turns == before.turns.saturating_add(1),
        "unexpected engine turn count {}",
        after.turns
    );
    Ok(Turn {
        before,
        catch_rate,
        messages: trace.messages.clone(),
        after_first: after_first.unwrap_or(after),
        before_residual: before_residual.unwrap_or(after),
        after,
        number,
        first: first.context("game skipped move order")?,
    })
}

// The game stops at the trainer or wild victory routine. Continue to the return from DoBattle.
// StartBattle calls ExitBattle next. The map script then runs the post-battle abilities.
pub(crate) fn finish(
    emu: &mut Emulator,
    choices: &mut Choices,
    frame_budget: u32,
    trace: &mut crate::artifacts::Trace,
) -> Result<()> {
    let crash = emu.breakpoint("Crash")?;
    let check = emu.breakpoint("EvolveAfterBattle")?;
    let evolve = emu.breakpoint("TryToEvolve")?;
    let evolved = emu.breakpoint("UpdateSpeciesNameIfNotNicknamed")?;
    let random = emu.breakpoint("BattleRandom")?;
    let range_start = emu.breakpoint("BattleRandomRange.loop2")?;
    choices.check_ranges()?;
    let mut range = None;
    let mut checked = false;
    for phase in ["victory", "ExitBattle", "RunPostBattleAbilities"] {
        if phase != "victory" {
            trace.log.push_str(&format!("Call {phase}\n"));
            emu.begin(phase)?;
        }
        let deadline = emu.gb.elapsed_dots() + FRAME * u64::from(frame_budget);
        loop {
            let hit = crate::messages::until(
                emu,
                &[RETURN, crash, check, evolve, evolved, random, range_start],
                deadline,
                trace,
            )
            .with_context(|| format!("completing {phase}"))?;
            if hit == RETURN {
                break;
            }
            if hit == crash {
                bail!("game crash in {phase}, code {}", emu.gb.inspect().cpu().a);
            }
            if hit == random {
                choices.handle_roll(emu, range.take(), trace)?;
                continue;
            }
            if hit == range_start {
                range = Some(emu.gb.inspect().cpu().b);
            } else if hit == check {
                checked = true;
                trace.log.push_str("Post-battle evolution check\n");
            } else if hit == evolved {
                trace.evolved();
            } else {
                trace.log.push_str("Evolution after battle\n");
                trace.checkpoint(emu, "before-evolution.png");
            }
            emu.gb.step();
        }
    }
    choices.check_used()?;
    ensure!(checked, "game skipped the post-battle evolution check");
    ensure!(
        emu.byte("wBattleMode")? == 0,
        "game did not exit battle mode"
    );
    Ok(())
}
