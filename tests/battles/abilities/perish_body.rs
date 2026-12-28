use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(mon(CURSOLA, [SPLASH]).ability(ability), mon(EEVEE, [BITE]))
}

#[test]
fn contact_starts_the_attackers_perish_count() -> Result<()> {
    let mut b = battle(ability::PERISH_BODY)?;
    b.turn(SPLASH, BITE)?;
    assert_eq!(b.opponent().perish_count, 3);
    Ok(())
}

#[test]
fn contact_has_no_count_without_perish_body() -> Result<()> {
    let mut b = battle(ability::WEAK_ARMOR)?;
    b.turn(SPLASH, BITE)?;
    assert_eq!(b.opponent().perish_count, 0);
    Ok(())
}
