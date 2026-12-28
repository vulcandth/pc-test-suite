use pc_test_suite::prelude::*;

fn changes(action: Move, response: Move, held: pc_test_suite::Item) -> Result<Battle> {
    let mut b = Battle::new(mon(EEVEE, [action]).item(held), mon(SNORLAX, [response]))?;
    b.turn(action, response)?;
    Ok(b)
}
#[test]
fn restores_a_stat_after_growl() -> Result<()> {
    let b = changes(SPLASH, GROWL, item::WHITE_HERB)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn the_stat_stays_lower_without_the_herb() -> Result<()> {
    let b = changes(SPLASH, GROWL, item::NO_ITEM)?;
    assert_eq!(b.player().stage(Attack), -1);
    Ok(())
}

#[test]
fn restoration_consumes_the_herb() -> Result<()> {
    let b = changes(SPLASH, GROWL, item::WHITE_HERB)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(())
}

#[test]
fn no_use_after_a_stat_increase() -> Result<()> {
    let b = changes(SWORDS_DANCE, SPLASH, item::WHITE_HERB)?;
    assert_eq!(b.player().item, item::WHITE_HERB);
    Ok(())
}

#[test]
fn removes_the_defense_drop_from_shell_smash() -> Result<()> {
    let b = changes(SHELL_SMASH, SPLASH, item::WHITE_HERB)?;
    assert_eq!(b.player().stage(Defense), 0);
    Ok(())
}

#[test]
fn keeps_the_attack_boost_from_shell_smash() -> Result<()> {
    let b = changes(SHELL_SMASH, SPLASH, item::WHITE_HERB)?;
    assert_eq!(b.player().stage(Attack), 2);
    Ok(())
}
