//! Validate the selected action and supply the party menu choices.
use super::{Choices, menu};
use crate::{Emulator, Move, Side, State, state::party};
use anyhow::{Context, Result, bail, ensure};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Move(Move),
    /// Let the game select the opponent action.
    Auto,
    /// Change the active member. The first slot is 1.
    Switch(u8),
    /// Use an item from the Bag.
    Item(crate::ItemUse),
    /// Select Fight when an unidentified ghost prevents move selection.
    Fight,
    /// Throw one Park Ball in a Bug-Catching Contest.
    ParkBall,
    /// Try to escape from a wild battle.
    Run,
    /// Confirm a trainer battle forfeit.
    Forfeit,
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

fn check_switch(emu: &Emulator, side: Side, slot: u8) -> Result<()> {
    ensure!(
        slot != side.slot(emu)?,
        "{side:?} slot {slot} is already active"
    );
    let member = party(emu, side, slot)?;
    ensure!(!member.is_egg, "{side:?} slot {slot} is an Egg");
    ensure!(!member.fainted(), "{side:?} slot {slot} has fainted");
    Ok(())
}

pub(crate) fn replacement_slot(emu: &Emulator, side: Side, choice: Option<u8>) -> Result<u8> {
    let (_, _, team) = side.names();
    let slot = if let Some(next) = choice {
        check_switch(emu, side, next)?;
        next
    } else {
        let active = side.slot(emu)?;
        let count = emu.byte(&format!("{team}Count"))?;
        let mut next = None;
        for n in 1..=count {
            if n != active && party(emu, side, n)?.can_battle() {
                next = Some(n);
                break;
            }
        }
        next.with_context(|| format!("no replacement on {side:?} team"))?
    };
    Ok(slot)
}

pub(crate) fn replace(emu: &mut Emulator, side: Side, choices: &mut Choices) -> Result<()> {
    let (_, prefix, _) = side.names();
    let slot = replacement_slot(emu, side, choices.replacements[side as usize].pop_front())?;
    emu.set(&format!("{prefix}SwitchTarget"), slot)?;
    emu.ret(slot, 0)
}

// The game reads the local move from its menu and the remote move from the cable.
pub(crate) fn select_fight(emu: &mut Emulator, action: Action) -> Result<()> {
    if let Action::Switch(n) = action {
        emu.set("wPlayerSwitchTarget", n)?;
        emu.set("wBattlePlayerAction", 1)?;
    }
    emu.jump("BattleMenu_Fight")
}

pub(crate) fn select_move(emu: &mut Emulator, slot: u8) -> Result<()> {
    emu.set("wMenuCursorY", slot + 1)?;
    emu.ret(1, 0)
}

// The validation routines are in the same bank as BattleTurn.
pub(crate) fn validate(
    emu: &mut Emulator,
    state: &State,
    side: Side,
    action: Action,
) -> Result<Option<u8>> {
    emu.set("hBattleTurn", side as u8)?;
    let locked = emu.call("CheckLockedIn")?.a != 0;
    if locked && action != Action::Auto {
        ensure!(
            action == Action::Continue,
            "{side:?} is locked into a move, use Continue"
        );
        return Ok(None);
    }
    let ghost = menu::ghost(emu, side)?;
    ensure!(
        !ghost || !matches!(action, Action::Move(_)),
        "use Fight against an unidentified ghost"
    );
    match action {
        Action::Fight => {
            ensure!(ghost, "Fight requires an unidentified ghost");
            Ok(None)
        }
        Action::Auto => {
            ensure!(side == Side::Opponent, "Auto is only for the opponent");
            Ok(None)
        }
        Action::Continue => bail!("{side:?} is not locked into a move"),
        Action::ParkBall => {
            ensure!(
                side == Side::Player && emu.byte("wBattleType")? == 6,
                "only the contest player can use a Park Ball"
            );
            ensure!(emu.byte("wParkBallsRemaining")? > 0, "no Park Balls remain");
            Ok(None)
        }
        Action::Item(selection) => {
            ensure!(side == Side::Player, "only the player can use the Bag");
            ensure!(emu.byte("wBattleType")? != 6, "use ParkBall in a contest");
            selection.validate(emu)?;
            Ok(None)
        }
        Action::Forfeit => {
            ensure!(
                side == Side::Player && emu.byte("wBattleMode")? == 2,
                "Forfeit requires a player in a trainer battle"
            );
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
            if let Some(reason) = menu::restriction(emu, slot)? {
                bail!(
                    "{side:?} cannot use {movement:?}: {} ({})",
                    reason.description(),
                    reason as u8
                );
            }
            Ok(Some(slot))
        }
    }
}

pub(super) fn confirm(
    emu: &mut Emulator,
    deadline: u64,
    trace: &mut crate::artifacts::Trace,
    image: &'static str,
    yes: bool,
) -> Result<()> {
    let prompt = emu.breakpoint("YesNoBox")?;
    let crash = emu.breakpoint("Crash")?;
    ensure!(
        crate::messages::until(emu, &[prompt, crash], deadline, trace)? == prompt,
        "game crash before Yes/No choice"
    );
    crate::messages::select_row(emu, if yes { 1 } else { 2 }, deadline, trace, image)
}

pub(super) fn offer(
    emu: &mut Emulator,
    choices: &mut Choices,
    deadline: u64,
    trace: &mut crate::artifacts::Trace,
) -> Result<()> {
    let selection = choices.offers.pop_front().flatten();
    trace
        .log
        .push_str(&format!("Switch offer: {selection:?}\n"));
    confirm(
        emu,
        deadline,
        trace,
        "switch-offer.png",
        selection.is_some(),
    )?;
    let Some(slot) = selection else {
        return Ok(());
    };
    check_switch(emu, Side::Player, slot)?;
    let crash = emu.breakpoint("Crash")?;
    let menu = emu.breakpoint("DoMenuJoypadLoop")?;
    ensure!(
        crate::messages::until(emu, &[menu, crash], deadline, trace)? == menu,
        "game crash before party choice"
    );
    emu.set("wMenuCursorY", slot)?;
    emu.set("hJoyLast", 1)?;
    emu.ret(1, 0)
}
