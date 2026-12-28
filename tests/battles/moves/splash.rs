use pc_test_suite::prelude::*;

#[test]
fn shows_the_no_effect_message() -> Result<()> {
    let mut b = Battle::new(mon(MAGIKARP, [SPLASH]), mon(EEVEE, [SWORDS_DANCE]))?;
    b.turn(SPLASH, SWORDS_DANCE)?;
    b.messages().assert_has("But nothing happened.");
    Ok(())
}

#[test]
fn a_stat_move_has_no_splash_message() -> Result<()> {
    let mut b = Battle::new(mon(MAGIKARP, [SWORDS_DANCE]), mon(EEVEE, [SWORDS_DANCE]))?;
    b.turn(SWORDS_DANCE, SWORDS_DANCE)?;
    b.messages().assert_absent("But nothing happened.");
    Ok(())
}
