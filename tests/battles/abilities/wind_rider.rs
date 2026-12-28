use pc_test_suite::prelude::*;

fn battle(ability: Ability) -> Result<Battle> {
    Battle::new(mon(HOPPIP, [SPLASH]).ability(ability), mon(EEVEE, [GUST]))
}

#[test]
fn raises_attack_after_gust() -> Result<()> {
    let mut b = battle(ability::WIND_RIDER)?;
    b.turn(SPLASH, GUST)?;
    assert_eq!(b.player().stage(Attack), 1);
    Ok(())
}

#[test]
fn no_boost_without_the_ability() -> Result<()> {
    let mut b = battle(ability::CHLOROPHYLL)?;
    b.turn(SPLASH, GUST)?;
    assert_eq!(b.player().stage(Attack), 0);
    Ok(())
}

#[test]
fn prevents_damage_from_gust() -> Result<()> {
    let mut b = battle(ability::WIND_RIDER)?;
    b.turn(SPLASH, GUST)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

#[test]
fn gust_hits_without_the_ability() -> Result<()> {
    let mut b = battle(ability::CHLOROPHYLL)?;
    b.turn(SPLASH, GUST)?;
    assert!(b.player().hp < b.player().max_hp);
    Ok(())
}
