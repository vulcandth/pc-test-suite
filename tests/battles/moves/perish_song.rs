use pc_test_suite::prelude::*;

fn sing(ability: Ability) -> Result<Battle> {
    let mut b = Battle::new(
        mon(LAPRAS, [PERISH_SONG, SPLASH]),
        mon(ELECTRODE, [SPLASH]).ability(ability),
    )?;
    b.turn(PERISH_SONG, SPLASH)?;
    Ok(b)
}

#[test]
fn the_first_turn_ends_at_three() -> Result<()> {
    let b = sing(ability::STATIC)?;
    assert_eq!(b.opponent().perish_count, 3);
    Ok(())
}

#[test]
fn soundproof_prevents_the_count() -> Result<()> {
    let b = sing(ability::SOUNDPROOF)?;
    assert_eq!(b.opponent().perish_count, 0);
    Ok(())
}

#[test]
fn count_decreases_after_the_next_turn() -> Result<()> {
    let mut b = sing(ability::STATIC)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.opponent().perish_count, 2);
    Ok(())
}

#[test]
fn a_switch_removes_the_count() -> Result<()> {
    let mut b = Battle::new(
        mon(LAPRAS, [PERISH_SONG, SPLASH]),
        [mon(EEVEE, [SPLASH]), mon(MAGIKARP, [SPLASH])],
    )?;
    b.turn(PERISH_SONG, SPLASH)?;
    b.turn(SPLASH, switch(2))?;
    assert_eq!(b.opponent().perish_count, 0);
    Ok(())
}
