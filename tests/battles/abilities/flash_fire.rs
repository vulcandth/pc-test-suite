use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(
        mon(FLAREON, [SPLASH]).ability(ability),
        mon(CHARMANDER, [EMBER]),
    )
}

#[test]
fn absorbs_fire_damage() -> Result<()> {
    let mut b = battle(ability::FLASH_FIRE)?;
    b.turn(SPLASH, EMBER)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn ember_damages_flareon_without_flash_fire() -> Result<()> {
    let mut b = battle(ability::GUTS)?;
    b.turn(SPLASH, EMBER)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}
