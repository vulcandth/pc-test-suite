//! Observe the results that the game selects. A full bag can prevent receipt.
use super::Choices;
use crate::{Ability, Emulator, Item, artifacts::Trace};
use anyhow::{Context, Result, ensure};

/// A Pickup or Honey Gather check after a battle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RewardCheck {
    /// The first party slot is 1.
    pub slot: u8,
    pub ability: Ability,
    /// The upper limit is exclusive.
    pub limit: u8,
    /// The result of the chance check.
    pub roll: u8,
    /// The Pickup table roll, if the game requested one.
    pub pickup_roll: Option<u8>,
    /// The additional byte for the rare table.
    pub rare_byte: Option<u8>,
    /// The item that the game selected before it checked for space.
    pub offered: Option<Item>,
}

pub(super) fn chance(
    emu: &mut Emulator,
    choices: &mut Choices,
    deadline: u64,
    trace: &mut Trace,
) -> Result<()> {
    let Some(done) = emu.caller_in(
        "RunPostBattleAbilities.HoneyOrPickup",
        "RunPostBattleAbilities.GotItemAfterBattle",
    )?
    else {
        emu.gb.step();
        return Ok(());
    };
    let crash = emu.breakpoint("Crash")?;
    let random = emu.breakpoint("BattleRandom")?;
    let slot = emu.byte("wCurPartyMon")? + 1;
    let cpu = emu.gb.inspect().cpu();
    let limit = cpu.a;
    let ability = Ability::from_id(cpu.b).context("unknown ability during a reward check")?;
    // A rejected byte causes another call to BattleRandom.
    loop {
        let hit = emu.until(&[done, crash, random], deadline)?;
        ensure!(hit != crash, "game crash during {ability:?}");
        if hit == done {
            break;
        }
        choices.handle_roll(emu, Some(limit), trace)?;
    }
    let roll = emu.gb.inspect().cpu().a;
    trace.log.push_str(&format!(
        "Reward: slot {slot}, {ability:?}, limit {limit}, roll {roll}\n"
    ));
    trace.rewards.push(RewardCheck {
        slot,
        ability,
        limit,
        roll,
        pickup_roll: None,
        rare_byte: None,
        offered: None,
    });
    Ok(())
}

pub(super) fn offer(emu: &Emulator, trace: &mut Trace) -> Result<()> {
    let id = emu.gb.inspect().cpu().c;
    let item = Item::from_id(id).with_context(|| format!("unknown reward item {id}"))?;
    let check = trace
        .rewards
        .last_mut()
        .context("reward without a chance check")?;
    check.offered = Some(item);
    trace
        .log
        .push_str(&format!("Reward: slot {}, offered {item:?}\n", check.slot));
    Ok(())
}

// Only the calls from the reward routine can use these values. Interrupts and
// other party members can call the same generators for unrelated reasons.
pub(super) fn pickup_item(
    emu: &mut Emulator,
    choices: &mut Choices,
    deadline: u64,
    trace: &mut Trace,
) -> Result<()> {
    let slot = emu.byte("wCurPartyMon")? + 1;
    let check = trace
        .rewards
        .last_mut()
        .context("Pickup without a chance check")?;
    let done = emu.caller()?;
    let crash = emu.breakpoint("Crash")?;
    let range = emu.breakpoint("RandomRange")?;
    let random = emu.breakpoint("Random")?;
    loop {
        let hit = emu.until(&[done, crash, range, random], deadline)?;
        ensure!(hit != crash, "game crash during Pickup");
        if hit == done {
            return Ok(());
        }
        let (start, end, kind, queue) = if hit == range {
            (
                "GetScaledItemReward.done",
                "GetScaledItemReward.rare",
                "roll",
                &mut choices.pickup,
            )
        } else {
            (
                "GetScaledItemReward.rare",
                "GetScaledItemReward.ok",
                "rare byte",
                &mut choices.rare_pickup,
            )
        };
        let Some(ret) = emu.caller_in(start, end)? else {
            emu.gb.step();
            continue;
        };
        if hit == range {
            ensure!(emu.gb.inspect().cpu().a == 100, "unexpected Pickup range");
        }
        let supplied = queue.pop_front();
        if let Some(value) = supplied {
            if hit == random {
                emu.set("hRandomSub", value)?;
            }
            emu.ret(value, if value == 0 { 0x80 } else { 0 })?;
        } else {
            emu.gb.step();
        }
        ensure!(
            emu.until(&[ret, crash], deadline)? == ret,
            "game crash during Pickup {kind}"
        );
        let value = emu.gb.inspect().cpu().a;
        if hit == range {
            check.pickup_roll = Some(value);
        } else {
            check.rare_byte = Some(value);
        }
        trace.log.push_str(&format!(
            "Pickup: slot {slot}, {kind} {value}, override {}\n",
            supplied.is_some()
        ));
    }
}
