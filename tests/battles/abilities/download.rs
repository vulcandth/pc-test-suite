use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(PORYGON, [SPLASH]).ability(ability),
        mon(SNORLAX, [SPLASH]),
    )
}

#[test]
fn raises_attack_against_snorlax() -> Result<()> {
    let b = battle(ability::DOWNLOAD)?;
    assert_eq!(b.player().stage(Attack), 1);
    Ok(())
}

#[test]
fn no_boost_against_snorlax_without_download() -> Result<()> {
    let b = battle(ability::ANALYTIC)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn raises_special_attack_against_onix() -> Result<()> {
    let b = Battle::new(
        mon(PORYGON, [SPLASH]).ability(ability::DOWNLOAD),
        mon(ONIX, [SPLASH]),
    )?;
    assert_eq!(b.player().stage(SpAttack), 1);
    Ok(())
}

#[test]
fn no_boost_against_onix_without_download() -> Result<()> {
    let b = Battle::new(
        mon(PORYGON, [SPLASH]).ability(ability::ANALYTIC),
        mon(ONIX, [SPLASH]),
    )?;
    assert_eq!(b.player().stage(SpAttack), 0);
    Ok(())
}

#[test]
fn raises_special_attack_against_ditto() -> Result<()> {
    let b = Battle::new(
        mon(PORYGON, [SPLASH]).ability(ability::DOWNLOAD),
        mon(DITTO, [SPLASH]),
    )?;
    assert_eq!(b.player().stage(SpAttack), 1);
    Ok(())
}

#[test]
fn no_boost_against_ditto_without_download() -> Result<()> {
    let b = Battle::new(
        mon(PORYGON, [SPLASH]).ability(ability::ANALYTIC),
        mon(DITTO, [SPLASH]),
    )?;
    assert_eq!(b.player().stage(SpAttack), 0);
    Ok(())
}
