use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(MILTANK, [SPLASH]).ability(ability),
        mon(EEVEE, [VINE_WHIP]),
    )
}

#[test]
fn raises_attack_after_vine_whip() -> Result<()> {
    let mut b = battle(ability::SAP_SIPPER)?;
    b.turn(SPLASH, VINE_WHIP)?;
    assert_eq!(b.player().stage(Attack), 1);
    Ok(())
}

#[test]
fn no_boost_without_the_ability() -> Result<()> {
    let mut b = battle(ability::THICK_FAT)?;
    b.turn(SPLASH, VINE_WHIP)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn prevents_damage_from_vine_whip() -> Result<()> {
    let mut b = battle(ability::SAP_SIPPER)?;
    b.turn(SPLASH, VINE_WHIP)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn vine_whip_hits_without_the_ability() -> Result<()> {
    let mut b = battle(ability::THICK_FAT)?;
    b.turn(SPLASH, VINE_WHIP)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}
