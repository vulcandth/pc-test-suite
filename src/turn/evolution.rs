//! Supply B during the evolution animation. The game decides if the attempt stops.
use super::Choices;
use crate::{Emulator, artifacts::Trace, messages};
use anyhow::{Result, ensure};
use vibe_emu_core::gameboy::{Button, Buttons, Player};

impl Choices {
    pub(super) fn evolution(
        &mut self,
        emu: &mut Emulator,
        deadline: u64,
        trace: &mut Trace,
    ) -> Result<()> {
        trace.evolution_step(emu, "before-evolution.png");
        let slot = emu.byte("wCurPartyMon")?.checked_add(1).filter(|&n| n <= 6);
        let Some(&next) = self.cancel_evolutions.front() else {
            return Ok(());
        };
        if slot != Some(next) {
            return Ok(());
        }
        self.cancel_evolutions.pop_front();
        trace
            .log
            .push_str(&format!("Evolution: press B for player slot {next}\n"));
        let check = emu.breakpoint("EvolutionAnimation.WaitFrames_CheckPressedB")?;
        let cancel = emu.breakpoint("EvolutionAnimation.cancel_evo")?;
        let complete = emu.breakpoint("UpdateSpeciesNameIfNotNicknamed")?;
        let crash = emu.breakpoint("Crash")?;
        let hit = messages::until(emu, &[check, complete, crash], deadline, trace)?;
        ensure!(
            hit == check,
            "no evolution input for player slot {next} at {}",
            emu.location()
        );
        trace.evolution_step(emu, "evolution-choice.png");
        emu.gb
            .set_buttons(Player::One, Buttons::default().with(Button::B, true));
        let result = messages::until(emu, &[cancel, complete, crash], deadline, trace);
        emu.gb
            .set_buttons(Player::One, Buttons::default().with(Button::A, true));
        ensure!(
            result? == cancel,
            "the game did not cancel evolution for player slot {next} at {}",
            emu.location()
        );
        // Capture the confirmation after PrintText returns. The earlier
        // animation frame shows the input, before the game reports the result.
        for name in ["CancelEvolution", "ClearTileMap"] {
            let point = emu.breakpoint(name)?;
            ensure!(
                messages::until(emu, &[point, crash], deadline, trace)? == point,
                "game stopped before {name} for player slot {next} at {}",
                emu.location()
            );
        }
        trace.evolution_cancelled(emu);
        Ok(())
    }
}
