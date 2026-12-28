use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    let mut b = Battle::new(
        mon(CROBAT, [TACKLE, SPLASH]).ability(ability),
        mon(SNORLAX, [SUBSTITUTE, SPLASH]),
    )?;
    b.turn(SPLASH, SUBSTITUTE)?;
    assert!(b.opponent().substitute_hp > 0);
    Ok(b)
}

#[test]
fn tackle_hits_the_target_behind_a_substitute() -> Result<()> {
    let mut b = battle(ability::INFILTRATOR)?;
    let t = b.turn(TACKLE, SPLASH)?;
    assert!(b.opponent().hp < t.before.opponent.hp);
    Ok(())
}

#[test]
fn the_substitute_protects_the_target_without_infiltrator() -> Result<()> {
    let mut b = battle(ability::INNER_FOCUS)?;
    let t = b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.opponent().hp, t.before.opponent.hp);
    Ok(())
}
