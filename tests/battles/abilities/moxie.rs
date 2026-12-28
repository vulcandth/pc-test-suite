use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(GYARADOS, [TACKLE]).ability(ability),
        [mon(EEVEE, [SPLASH]).hp(1), mon(SNORLAX, [SPLASH])],
    )
}

#[test]
fn knockout_raises_attack() -> Result<()> {
    let mut b = battle(ability::MOXIE)?;
    b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 1);
    Ok(())
}

#[test]
fn knockout_gives_no_boost_without_moxie() -> Result<()> {
    let mut b = battle(ability::MOLD_BREAKER)?;
    b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}
