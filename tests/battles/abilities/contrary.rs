use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(mon(EEVEE, [GROWL]), mon(SHUCKLE, [SPLASH]).ability(ability))
}

#[test]
fn reverses_a_stat_drop() -> Result<()> {
    let mut b = battle(ability::CONTRARY)?;
    b.turn(GROWL, SPLASH)?;
    assert_eq!(b.opponent().stage(Attack), 1);
    Ok(())
}

#[test]
fn growl_lowers_attack_without_contrary() -> Result<()> {
    let mut b = battle(ability::GLUTTONY)?;
    b.turn(GROWL, SPLASH)?;
    assert_eq!(b.opponent().stage(Attack), -1);
    Ok(())
}
