//! The game calculates turn order, action results, and effects at the end of the turn.
use crate::{
    Emulator, Move, Outcome, Side, State,
    emulator::{FRAME, RETURN},
    state::party,
};
use anyhow::{Context, Result, bail, ensure};
mod accuracy;
pub use accuracy::AccuracyCheck;
mod actions;
mod choices;
mod evolution;
mod exit;
mod hits;
pub(crate) use hits::Hits;
pub use hits::{Hit, Survival};
mod menu;
pub use menu::{FightMenu, MoveRestriction};
mod order;
pub use order::MoveOrder;
mod rewards;
pub use rewards::RewardCheck;

pub use actions::{Action, switch};
use actions::{confirm, offer};
pub(crate) use actions::{replace, replacement_slot, select_fight, select_move, validate};
pub(crate) use choices::Choices;
pub(crate) use exit::finish;

/// The game uses an inclusive limit for each random escape check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EscapeCheck {
    /// The first attempt is 1.
    pub attempt: u8,
    /// The highest roll that permits escape.
    pub limit: u8,
    pub roll: u8,
}

/// This record contains the results of one turn. Subsequent turns do not change these snapshots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turn {
    pub number: u32,
    /// The opponent decision at the start of combat. An early exit can prevent this decision.
    pub opponent_action: Option<Action>,
    /// The game calculates this value before the capture checks. A value of 255 guarantees success.
    pub catch_rate: Option<u8>,
    /// The critical capture and shake checks. No value if the game prevents the throw.
    pub capture: Option<crate::Capture>,
    /// A failed escape and a knockout can give two checks in one turn.
    /// A guaranteed escape has no check.
    pub escape_checks: Vec<EscapeCheck>,
    /// Each accuracy check in the order of execution.
    pub accuracy_checks: Vec<AccuracyCheck>,
    /// The bytes that the game used from `Battle::optional_rolls`, in order.
    pub optional_rolls: Vec<u8>,
    /// Each pair contains the limit and value from a call to `Battle::optional_roll_in`.
    pub optional_ranges: Vec<(u8, u8)>,
    /// Each strike that reached the direct damage routine.
    pub hits: Vec<Hit>,
    /// The game displays these messages in this turn.
    pub messages: crate::Messages,
    /// A successful escape or a capture can skip the priority comparison.
    pub order: Option<MoveOrder>,
    pub first: Side,
    pub before: State,
    /// This snapshot shows the state before the second action or at the end of the battle.
    pub after_first: State,
    /// This snapshot shows the state before the effects at the end of the turn.
    /// If a move ends the battle, this field contains the final state.
    pub before_residual: State,
    pub after: State,
}

impl Turn {
    /// Read only the strikes from one side.
    pub fn hits_by(&self, side: Side) -> impl Iterator<Item = &Hit> {
        self.hits.iter().filter(move |hit| hit.user == side)
    }
}

fn current_move(emu: &Emulator) -> Result<(Side, Move)> {
    let user = if emu.byte("hBattleTurn")? == 0 {
        Side::Player
    } else {
        Side::Opponent
    };
    let (_, prefix, _) = user.names();
    let movement = Move::from_id(emu.byte(&format!("{prefix}MoveStructAnimation"))?)
        .context("invalid active move")?;
    Ok((user, movement))
}

const BAG_HOOKS: &[&str] = &[
    "BattlePack",
    "PartyMenuSelect",
    "BattleMenu_SafariBall.UseItem",
    "BattleMenu_SafariBall.run",
    "BugContest_SetCaughtContestMon",
];

const HOOKS: &[&str] = &[
    "BattleTurn",
    "Crash",
    "WinTrainerBattle",
    "ResolveFaints.won",
    "LostBattle",
    "CheckOpponentForfeit",
    "WildFled_EnemyFled_LinkBattleCanceled",
    "SetBattleDraw",
    "AIChooseMove",
    "_AIChooseMove.ChooseMove",
    "AI_MaybeSwitch",
    "SwitchOften",
    "SwitchSometimes",
    "SwitchRarely",
    "AI_TryItem",
    "BattleMenu.loop",
    "VerticalMenu",
    "DoMenuJoypadLoop",
    "MoveSelectionScreen.place_textbox_start_over",
    "AskUseNextPokemon",
    "OfferSwitch",
    "GetPlayerSwitchTarget",
    "GetEnemySwitchTarget",
    "TakeDamage",
    "UpdateHPBarBattleHuds",
    "RestoreHP",
    "BattleCommand_applydamage.damage_taken",
    "CompareMovePriority",
    "CheckSpeed",
    "BattleTurn.do_move",
    "HandleBetweenTurnEffects",
    "ForgetMove",
    "TryToEvolve",
    "UpdateSpeciesNameIfNotNicknamed",
    "BattleRandomRange",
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
    if !choices.optional_rolls.bytes.is_empty() || !choices.optional_rolls.ranges.is_empty() {
        trace.log.push_str(&format!(
            "Optional values: bytes {:?}, ranges {:?}\n",
            choices.optional_rolls.bytes, choices.optional_rolls.ranges
        ));
    }
    choices.check_ranges()?;
    let mut optional_rolls = std::mem::take(&mut choices.optional_rolls);
    ensure!(
        choices.refusals.is_empty() || emu.byte("wBattleType")? != 6,
        "a contest has no Bag menu"
    );
    let previous = emu.byte("hBattleTurn")?;
    let player_move = validate(emu, &before, Side::Player, player)?;
    if let Some(action) = choices.retry_run {
        validate(emu, &before, Side::Player, action)?;
    }
    let enemy_move = validate(emu, &before, Side::Opponent, opponent)?;
    let auto = opponent == Action::Auto;
    let expects_choice = if auto {
        emu.call("CheckLockedIn")?.a == 0
    } else {
        opponent != Action::Continue
    };
    let trainer_items = crate::ai::items(emu)?;
    let mut opponent_action = None;
    emu.set("hBattleTurn", previous)?;
    emu.jump("BattleTurn")?;
    let item_turn =
        matches!(player, Action::Item(_) | Action::ParkBall) || !choices.refusals.is_empty();
    let menu_hooks = if item_turn { BAG_HOOKS } else { &[] };
    let ball_hooks = if item_turn {
        crate::capture::HOOKS
    } else {
        &[]
    };
    let labels = HOOKS.iter().chain(menu_hooks).chain(ball_hooks).copied();
    let mut points = labels
        .clone()
        .map(|label| emu.breakpoint(label))
        .collect::<Result<Vec<_>>>()?;
    points.push(RETURN);
    let deadline = emu.gb.elapsed_dots() + FRAME * u64::from(frame_budget);
    let mut order = None;
    let mut tie_roll = None;
    let mut first = None;
    let mut after_first = None;
    let mut before_residual = None;
    let mut player_chosen = false;
    let mut forfeit_prompt = None;
    let mut bag = crate::bag::Menu::default();
    let mut caught = false;
    let wild = emu.byte("wBattleMode")? == 1;
    let mut escape_checks = Vec::new();
    let mut accuracy_checks = Vec::new();
    let mut strikes = hits::Hits::default();
    let mut escape = Outcome::Escaped;
    let mut ball = crate::capture::Throw::default();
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
        if hit == RETURN && emu.byte("wBattleMode")? == 1 && emu.byte("wBattleResult")? & 0xf == 2 {
            first.get_or_insert(Side::Player);
            break escape;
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
            "BattleTurn" if player == Action::ParkBall && emu.byte("wParkBallsRemaining")? == 0 => {
                // The next turn checks the number of balls before the first decision.
                ensure!(
                    escape != Outcome::OutOfBalls,
                    "the game continued without Park Balls"
                );
                escape = Outcome::OutOfBalls;
                emu.gb.step();
            }
            "BattleTurn" => break Outcome::InProgress,
            "WildFled_EnemyFled_LinkBattleCanceled" => {
                escape = Outcome::Fled;
                emu.gb.step();
            }
            "SetBattleDraw" => {
                let player_turn = emu.byte("hBattleTurn")? == 0;
                let movement = emu.byte(if player_turn {
                    "wCurPlayerMove"
                } else {
                    "wCurEnemyMove"
                })?;
                // Roar sends the target away. Teleport removes the user.
                if player_turn == (movement == Move::ROAR.id()) {
                    escape = Outcome::Fled;
                }
                emu.gb.step();
            }
            // Stop before reward dialogue or overworld scripts can modify state.
            "WinTrainerBattle" | "ResolveFaints.won" => break Outcome::Won,
            "LostBattle" => {
                if player == Action::Forfeit {
                    first.get_or_insert(Side::Player);
                }
                break Outcome::Lost;
            }
            "Crash" => bail!("game crash, code {}", emu.gb.inspect().cpu().a),
            "AIChooseMove" => {
                ensure!(
                    !enemy_chosen && opponent != Action::Continue,
                    "unexpected enemy selection"
                );
                enemy_chosen = true;
                match opponent {
                    Action::Auto => {
                        emu.gb.step();
                        continue;
                    }
                    Action::Move(m) => {
                        emu.set("wCurEnemyMove", m.id())?;
                        emu.set("wCurEnemyMoveNum", enemy_move.unwrap_or(0xff))?;
                    }
                    Action::Switch(n) => emu.set("wEnemySwitchTarget", n)?,
                    Action::Continue
                    | Action::Run
                    | Action::Forfeit
                    | Action::Fight
                    | Action::ParkBall
                    | Action::Item(_) => {
                        unreachable!()
                    }
                }
                emu.ret(0, 0x80)?;
            }
            "_AIChooseMove.ChooseMove" => {
                if let Some(value) = choices.ai_moves.pop_front() {
                    crate::ai::roll(crate::ai::Roll::Move, emu, value, deadline, trace)?;
                } else {
                    emu.gb.step();
                }
            }
            "SwitchOften" | "SwitchSometimes" | "SwitchRarely" => {
                if let Some(value) = choices.ai_switches.pop_front() {
                    crate::ai::roll(crate::ai::Roll::Switch, emu, value, deadline, trace)?;
                } else {
                    emu.gb.step();
                }
            }
            "CheckOpponentForfeit" => {
                let selected = crate::ai::selected(emu, trainer_items, enemy_chosen)?;
                trace
                    .log
                    .push_str(&format!("Opponent decision: {selected:?}\n"));
                opponent_action = Some(selected);
                emu.gb.step();
            }
            "AI_MaybeSwitch" | "AI_TryItem" if auto => {
                emu.gb.step();
            }
            "AI_MaybeSwitch" | "AI_TryItem" => emu.ret(0, 0x80)?,
            "VerticalMenu" => {
                if let Some(accept) = forfeit_prompt.take() {
                    trace.log.push_str(&format!("Confirm forfeit: {accept}\n"));
                    crate::messages::select_row(
                        emu,
                        if accept { 2 } else { 1 },
                        deadline,
                        trace,
                        "forfeit.png",
                    )?;
                } else {
                    emu.gb.step();
                }
            }
            "BattleMenu.loop" => {
                bag.returned(emu, trace)?;
                if let Some(action) = choices.retry_run.take() {
                    trace
                        .log
                        .push_str(&format!("Expect another choice after {action:?}\n"));
                    if action == Action::Forfeit {
                        forfeit_prompt = Some(false);
                    }
                    emu.jump("BattleMenu_Run")?;
                    continue;
                }
                if let Some(choice) = choices.refusals.pop_front() {
                    bag.open(emu, choice, true)?;
                    continue;
                }
                ensure!(
                    !player_chosen && player != Action::Continue,
                    "unexpected player selection"
                );
                player_chosen = true;
                if player == Action::ParkBall {
                    emu.jump("BattleMenu_Pack")?;
                    continue;
                }
                if let Action::Item(choice) = player {
                    bag.open(emu, choice, false)?;
                    continue;
                }
                if matches!(player, Action::Run | Action::Forfeit) {
                    if player == Action::Forfeit {
                        forfeit_prompt = Some(true);
                    }
                    emu.jump("BattleMenu_Run")?;
                    continue;
                }
                select_fight(emu, player)?;
            }
            name if crate::capture::HOOKS.contains(&name) => {
                ball.handle(name, emu, choices, deadline, trace)?;
            }
            "BugContest_SetCaughtContestMon" => {
                if emu.byte("wContestMonSpecies")? != 0 {
                    let replace = choices.contest.pop_front().context(
                        "choose keep_entry or replace_entry for a second contest capture",
                    )?;
                    trace
                        .log
                        .push_str(&format!("Replace contest entry: {replace}\n"));
                    confirm(emu, deadline, trace, "contest-offer.png", replace)?;
                } else {
                    emu.gb.step();
                }
            }
            "BattlePack" => bag.select_item(emu)?,
            "PartyMenuSelect" => bag.open_party(emu)?,
            "BattleMenu_SafariBall.UseItem" => {
                if player != Action::ParkBall {
                    bag.accepted()?;
                }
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
                select_move(emu, slot)?;
            }
            "MoveSelectionScreen.place_textbox_start_over" => bail!("game rejected {player:?}"),
            "AskUseNextPokemon" if wild => {
                let answer = choices.after_faint.pop_front();
                if let Some(Some(slot)) = answer {
                    choices.replacements[Side::Player as usize].push_front(slot);
                }
                let stay = answer != Some(None);
                trace.log.push_str(&format!("Use next member: {stay}\n"));
                confirm(emu, deadline, trace, "next-member.png", stay)?;
            }
            "AskUseNextPokemon" => {
                emu.gb.step();
            }
            "OfferSwitch" => offer(emu, choices, deadline, trace)?,
            "GetPlayerSwitchTarget" => replace(emu, Side::Player, choices)?,
            "GetEnemySwitchTarget"
                if auto && choices.replacements[Side::Opponent as usize].is_empty() =>
            {
                emu.gb.step();
            }
            "GetEnemySwitchTarget" => replace(emu, Side::Opponent, choices)?,
            "TakeDamage" => {
                strikes.begin(emu)?;
                emu.gb.step();
            }
            "UpdateHPBarBattleHuds" => {
                strikes.hp_bar(emu)?;
                emu.gb.step();
            }
            "RestoreHP" => {
                strikes.before_recovery(emu, trace)?;
                emu.gb.step();
            }
            "BattleCommand_applydamage.damage_taken" => {
                strikes.end(emu, trace)?;
                emu.gb.step();
            }
            "CompareMovePriority" => {
                if let Some(decision) = MoveOrder::compare(emu, deadline, trace)? {
                    ensure!(
                        order.is_none(),
                        "a second final priority comparison occurred"
                    );
                    order = Some(decision);
                }
            }
            "CheckSpeed" => {
                if first.is_none() {
                    if let Some(roll) = MoveOrder::speed(emu, choices, deadline, trace)? {
                        ensure!(
                            tie_roll.replace(roll).is_none(),
                            "a second move order tie occurred"
                        );
                    }
                } else {
                    emu.gb.step();
                }
            }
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
            "ForgetMove" => choices.learn(emu, deadline, trace)?,
            "TryToEvolve" => {
                trace.log.push_str("Evolution during battle\n");
                choices.evolution(emu, deadline, trace)?;
                emu.gb.step();
            }
            "UpdateSpeciesNameIfNotNicknamed" => {
                trace.evolution_message("evolution.png");
                emu.gb.step();
            }
            "BattleRandomRange" => {
                if let Some(check) = AccuracyCheck::read(emu, choices, deadline, trace)? {
                    accuracy_checks.push(check);
                } else {
                    emu.gb.step();
                }
            }
            "BattleRandomRange.loop2" => {
                // Register B contains the upper limit before the call.
                // The game rejects values and calculates the remainder.
                range = Some(emu.gb.inspect().cpu().b);
                emu.gb.step();
            }
            "BattleRandom" => {
                if wild
                    && range.is_none()
                    && let Some(check) = choices.escape_check(emu, deadline, trace)?
                {
                    escape_checks.push(check);
                    continue;
                }
                optional_rolls.apply(choices, emu, range.take(), trace)?;
            }
            _ => unreachable!(),
        }
    };
    choices.check_used()?;
    if let Some(comparison) = &mut order {
        comparison.tie_roll = tie_roll;
    }
    ensure!(
        forfeit_prompt.is_none(),
        "the game skipped the forfeit prompt"
    );
    ensure!(
        player_chosen == (player != Action::Continue) && enemy_chosen == expects_choice,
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
        after.turns
            == before
                .turns
                .saturating_add(if outcome == Outcome::OutOfBalls { 2 } else { 1 }),
        "unexpected engine turn count {}",
        after.turns
    );
    Ok(Turn {
        opponent_action,
        before,
        catch_rate: ball.rate,
        capture: ball.capture,
        escape_checks,
        accuracy_checks,
        optional_rolls: optional_rolls.used_bytes,
        optional_ranges: optional_rolls.used_ranges,
        hits: strikes.finish()?,
        messages: trace.messages.clone(),
        after_first: after_first.unwrap_or(after),
        before_residual: before_residual.unwrap_or(after),
        after,
        number,
        order,
        first: first.context("game skipped move order")?,
    })
}
