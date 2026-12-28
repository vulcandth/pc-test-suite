//! Inspect the decisions that the game makes for the opponent.
use crate::{Action, Emulator, Item, Move, artifacts::Trace, item, use_item};
use anyhow::{Context, Result, ensure};

pub(crate) fn items(emu: &Emulator) -> Result<[Item; 2]> {
    let read = |name| Item::from_id(emu.byte(name)?).context("invalid trainer item");
    Ok([read("wEnemyTrainerItem1")?, read("wEnemyTrainerItem2")?])
}

// Read the choice after ParsePlayerAction. An item or a switch can supersede a move.
pub(crate) fn selected(emu: &Emulator, previous: [Item; 2], chose: bool) -> Result<Action> {
    if emu.byte("wEnemyUsingItem")? != 0 {
        let spent = previous
            .into_iter()
            .zip(items(emu)?)
            .find_map(|(old, new)| (old != item::NO_ITEM && new == item::NO_ITEM).then_some(old))
            .context("the trainer used an item without a change in stock")?;
        return Ok(Action::Item(use_item(spent)));
    }
    let slot = emu.byte("wEnemySwitchTarget")?;
    if slot != 0 {
        return Ok(Action::Switch(slot));
    }
    if emu.byte("wEnemyFleeing")? != 0 {
        return Ok(Action::Run);
    }
    if !chose {
        return Ok(Action::Continue);
    }
    let movement = Move::from_id(emu.byte("wCurEnemyMove")?).context("invalid opponent move")?;
    ensure!(movement != Move::NO_MOVE, "no opponent decision");
    Ok(Action::Move(movement))
}

pub(crate) enum Roll {
    Move,
    Switch,
}

pub(crate) fn roll(
    kind: Roll,
    emu: &mut Emulator,
    value: u8,
    deadline: u64,
    trace: &mut Trace,
) -> Result<()> {
    let random = emu.breakpoint("Random")?;
    let crash = emu.breakpoint("Crash")?;
    let menu = emu.breakpoint("BattleMenu.loop")?;
    let order = emu.breakpoint("CheckOpponentForfeit")?;
    ensure!(
        emu.until(&[random, crash, menu, order], deadline)? == random,
        "the game did not request the AI roll"
    );
    match kind {
        Roll::Move => trace.log.push_str(&format!(
            "AI move roll: {value}, candidates: {:?}\n",
            emu.read::<4>("wAIMoveScore")?
        )),
        Roll::Switch => trace.log.push_str(&format!(
            "AI switch roll: {value}, score and target: {:#04x}\n",
            emu.byte("wEnemySwitchMonParam")?
        )),
    }
    emu.ret(value, 0)
}
