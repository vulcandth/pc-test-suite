use pc_test_suite::{Item, prelude::*};
use vibe_emu_core::debug::Register;

fn encounter_rate(held: Item, expected: u8) -> Result<()> {
    let b = Battle::new(mon(EEVEE, [SPLASH]).item(held), mon(MAGIKARP, [SPLASH]))?;
    let mut emu = b.emulator().fork()?;
    emu.gb.edit().set_register(Register::BC, 80 << 8);
    let result = emu.call("ApplyCleanseTagEffectOnEncounterRate")?;
    assert_eq!(result.b, expected);
    Ok(())
}

#[test]
fn halves_the_encounter_rate() -> Result<()> {
    encounter_rate(item::CLEANSE_TAG, 40)
}

#[test]
fn the_rate_stays_the_same_without_the_tag() -> Result<()> {
    encounter_rate(item::NO_ITEM, 80)
}
