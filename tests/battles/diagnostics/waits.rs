use pc_test_suite::{Emulator, prelude::*};
use std::time::UNIX_EPOCH;
use vibe_emu_core::gameboy::{Button, Buttons, Player as Joypad, RunStop};

fn next_input(emu: &mut Emulator, frame: usize) {
    // Hold A for three frames. Release it for three frames.
    let buttons = Buttons::default().with(Button::A, frame % 6 < 3);
    emu.gb.set_buttons(Joypad::One, buttons);
}

#[test]
fn a_display_wait_preserves_each_frame_and_the_next_turn() -> Result<()> {
    let b = Battle::new(mon(EEVEE, [TACKLE]), mon(SNORLAX, [SPLASH]))?;
    let mut control = b.emulator().fork()?;
    let mut test = b.emulator().fork()?;
    let turn = test.rom.symbol("BattleTurn")?.breakpoint()?;
    for emu in [&mut test, &mut control] {
        emu.gb.step();
        next_input(emu, 0);
    }

    let mut frames = 0;
    test.run_to_with_frames("BattleTurn", 600, |emu| {
        // The control uses the core's instruction breakpoints for the complete turn.
        let result = control.gb.run_until(70_224 * 2, &[turn]);
        assert_eq!(result.stop, RunStop::Frame);
        frames += 1;
        assert_eq!(emu.gb.elapsed_dots(), control.gb.elapsed_dots());
        assert!(
            emu.gb.inspect().lcd_pixels() == control.gb.inspect().lcd_pixels(),
            "frame {frames}"
        );
        next_input(emu, frames);
        next_input(&mut control, frames);
    })?;
    assert!(frames > 0);
    assert_eq!(
        control.gb.run_until(70_224, &[turn]).stop,
        RunStop::Breakpoint(turn)
    );
    assert_eq!(test.gb.elapsed_dots(), control.gb.elapsed_dots());

    // Start the same audio batch on both consoles. The core retains the last
    // batch's clock values after it completes all its audio ticks.
    control.gb.run_for_dots(1);
    test.gb.run_for_dots(1);
    assert!(test.gb.save_state_at(UNIX_EPOCH)? == control.gb.save_state_at(UNIX_EPOCH)?);
    Ok(())
}

#[test]
fn a_breakpoint_on_halt_stops_before_the_wait() -> Result<()> {
    let b = Battle::new(mon(EEVEE, [TACKLE]), mon(SNORLAX, [SPLASH]))?;
    let mut emu = b.emulator().fork()?;
    emu.run_to("DelayFrameHalt", 120)?;
    let cpu = emu.gb.inspect().cpu();
    assert_eq!(cpu.pc, emu.rom.symbol("DelayFrameHalt")?.address);
    assert!(!cpu.halted);
    Ok(())
}
