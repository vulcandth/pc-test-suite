use super::Choices;
use crate::{
    Emulator, Outcome,
    emulator::{FRAME, RETURN},
};
use anyhow::{Context, Result, bail, ensure};

// A knockout stops in DoBattle. A capture or escape already returned from it.
// The map script decides whether post-battle abilities apply. Stop before the next map.
pub(crate) fn finish(
    emu: &mut Emulator,
    outcome: Outcome,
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
    let reload = emu.breakpoint("Script_reloadmap")?;
    let whiteout = emu.breakpoint("ScriptJump")?;
    let abilities = emu.breakpoint("RunPostBattleAbilities")?;
    let chance = emu.breakpoint("BattleRandomRange")?;
    let pickup = emu.breakpoint("GetRandomPickupItem")?;
    let offer = emu.breakpoint("RunPostBattleAbilities.GotItemAfterBattle")?;
    let learn = emu.breakpoint("ForgetMove")?;
    for phase in ["DoBattle", "ExitBattle", "Script_reloadmapafterbattle"] {
        if phase == "DoBattle" {
            if matches!(
                outcome,
                Outcome::Caught | Outcome::Escaped | Outcome::Fled | Outcome::OutOfBalls
            ) {
                continue;
            }
        } else {
            trace.log.push_str(&format!("Call {phase}\n"));
            emu.begin(phase)?;
        }
        let deadline = emu.gb.elapsed_dots() + FRAME * u64::from(frame_budget);
        loop {
            let hit = crate::messages::until(
                emu,
                &[
                    RETURN,
                    crash,
                    check,
                    evolve,
                    evolved,
                    random,
                    range_start,
                    reload,
                    whiteout,
                    abilities,
                    chance,
                    pickup,
                    offer,
                    learn,
                ],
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
            if hit == chance {
                super::rewards::chance(emu, choices, deadline, trace)?;
                continue;
            }
            if hit == pickup {
                super::rewards::pickup_item(emu, choices, deadline, trace)?;
                continue;
            }
            if hit == random {
                choices.handle_roll(emu, range.take(), trace)?;
                continue;
            }
            if hit == reload || hit == whiteout {
                ensure!(
                    phase == "Script_reloadmapafterbattle",
                    "unexpected map change"
                );
                ensure!(
                    (hit == whiteout) == (outcome == Outcome::Lost),
                    "unexpected blackout after {outcome:?}"
                );
                emu.ret(0, 0)?;
                continue;
            }
            if hit == learn {
                choices.learn(emu, deadline, trace)?;
                continue;
            }
            if hit == offer {
                super::rewards::offer(emu, trace)?;
            } else if hit == abilities {
                trace.log.push_str("Post-battle abilities\n");
            } else if hit == range_start {
                range = Some(emu.gb.inspect().cpu().b);
            } else if hit == check {
                checked = true;
                trace.log.push_str("Post-battle evolution check\n");
            } else if hit == evolved {
                trace.evolution_message("evolution.png");
            } else {
                trace.log.push_str("Evolution after battle\n");
                choices.evolution(emu, deadline, trace)?;
            }
            emu.gb.step();
        }
    }
    choices.check_used()?;
    ensure!(
        checked == matches!(outcome, Outcome::Won | Outcome::Caught),
        "unexpected evolution check state after {outcome:?}"
    );
    ensure!(
        emu.byte("wBattleMode")? == 0,
        "game did not exit battle mode"
    );
    Ok(())
}
