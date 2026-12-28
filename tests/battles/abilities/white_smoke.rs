use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(WEEZING, [SPLASH]).form(form::GALARIAN).ability(ability),
        mon(EEVEE, [GROWL]),
    )
}

#[test]
fn blocks_growl() -> Result<()> {
    let mut b = battle(ability::WHITE_SMOKE)?;
    b.turn(SPLASH, GROWL)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn growl_works_without_the_ability() -> Result<()> {
    let mut b = battle(ability::LEVITATE)?;
    b.turn(SPLASH, GROWL)?;
    assert_eq!(b.player().stage(Attack), -1);
    Ok(())
}
