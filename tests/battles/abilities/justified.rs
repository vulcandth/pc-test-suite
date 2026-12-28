use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(mon(ARCANINE, [SPLASH]).ability(ability), mon(EEVEE, [BITE]))
}

#[test]
fn dark_damage_raises_attack() -> Result<()> {
    let mut b = battle(ability::JUSTIFIED)?;
    b.turn(SPLASH, BITE)?;
    assert_eq!(b.player().stage(Attack), 1);
    Ok(())
}

#[test]
fn dark_damage_gives_no_boost_without_justified() -> Result<()> {
    let mut b = battle(ability::FLASH_FIRE)?;
    b.turn(SPLASH, BITE)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}
