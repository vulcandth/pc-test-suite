use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(mon(PINSIR, [SPLASH]).ability(ability), mon(EEVEE, [GROWL]))
}

#[test]
fn blocks_growl() -> Result<()> {
    let mut b = battle(ability::HYPER_CUTTER)?;
    b.turn(SPLASH, GROWL)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn growl_works_without_the_ability() -> Result<()> {
    let mut b = battle(ability::MOXIE)?;
    b.turn(SPLASH, GROWL)?;
    assert_eq!(b.player().stage(Attack), -1);
    Ok(())
}
