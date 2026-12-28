use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(NIDORINO, [TACKLE]).ability(ability),
        mon(SNORLAX, [SPLASH]),
    )
}

#[test]
fn physical_move_misses_on_roll_80() -> Result<()> {
    let mut b = battle(ability::HUSTLE)?;
    b.roll_in(100, 80).turn(TACKLE, SPLASH)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}

#[test]
fn same_roll_hits_without_hustle() -> Result<()> {
    let mut b = battle(ability::RIVALRY)?;
    b.roll_in(100, 80).turn(TACKLE, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(())
}
