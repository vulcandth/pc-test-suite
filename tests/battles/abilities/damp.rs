use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(GOLDUCK, [SPLASH]).ability(ability),
        mon(GEODUDE, [EXPLOSION]),
    )
}

#[test]
fn prevents_the_user_of_explosion_from_fainting() -> Result<()> {
    let mut b = battle(ability::DAMP)?;
    b.turn(SPLASH, EXPLOSION)?;
    assert!(!b.opponent().fainted());
    Ok(())
}

#[test]
fn explosion_knocks_out_its_user_without_damp() -> Result<()> {
    let mut b = battle(ability::SWIFT_SWIM)?;
    b.turn(SPLASH, EXPLOSION)?;
    assert!(b.opponent().fainted());
    Ok(())
}
